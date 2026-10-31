use crate::{model::MAX_DURATION_MS, Action, Plan};
use anyhow::{bail, ensure, Result};
use crossbeam::channel::{bounded, Receiver, Sender};
use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    thread::JoinHandle,
    time::{Duration, Instant},
};

#[derive(Clone)]
pub struct Cancellation {
    flag: Arc<AtomicBool>,
    tx: Sender<()>,
    rx: Receiver<()>,
    async_tx: async_channel::Sender<()>,
    async_rx: async_channel::Receiver<()>,
}
impl Default for Cancellation {
    fn default() -> Self {
        let (tx, rx) = bounded(1);
        let (async_tx, async_rx) = async_channel::bounded(1);
        Self {
            flag: Arc::new(AtomicBool::new(false)),
            tx,
            rx,
            async_tx,
            async_rx,
        }
    }
}
impl Cancellation {
    pub fn cancel(&self) {
        self.flag.store(true, Ordering::Release);
        let _ = self.tx.try_send(());
        self.async_tx.close();
    }
    pub fn check(&self) -> Result<()> {
        ensure!(!self.flag.load(Ordering::Acquire), "automation cancelled");
        Ok(())
    }
    pub async fn cancelled(&self) {
        if self.check().is_ok() {
            let _ = self.async_rx.recv().await;
        }
    }
    pub fn wait(&self, duration: Duration) -> Result<()> {
        self.check()?;
        crossbeam::select! { recv(self.rx) -> _ => bail!("automation cancelled"), default(duration) => self.check() }
    }
}

/// Backends own a single input connection. No backend captures trigger text.
pub trait Backend {
    fn prepare(&mut self, plan: &Plan) -> Result<()>;
    fn check_context(&mut self) -> Result<()>;
    fn press(&mut self, keysym: u32) -> Result<()>;
    fn release(&mut self, keysym: u32) -> Result<()>;
}

#[derive(Debug, Default)]
pub struct Metrics {
    pub completed_actions: usize,
    pub elapsed_us: u128,
    pub injection_us: u128,
}

struct Held<'a> {
    backend: &'a mut dyn Backend,
    symbols: Vec<u32>,
}
impl Held<'_> {
    fn press(&mut self, symbol: u32) -> Result<()> {
        ensure!(
            !self.symbols.contains(&symbol),
            "key already owned by automation"
        );
        // The transport may fail after accepting a press: always attempt its release.
        self.symbols.push(symbol);
        self.backend.press(symbol)
    }
    fn release(&mut self, symbol: u32) -> Result<()> {
        self.backend.release(symbol)?;
        self.symbols.retain(|held| *held != symbol);
        Ok(())
    }
}
impl Drop for Held<'_> {
    fn drop(&mut self) {
        for symbol in self.symbols.drain(..).rev() {
            let _ = self.backend.release(symbol);
        }
    }
}

pub fn execute(
    backend: &mut dyn Backend,
    plan: &Plan,
    cancel: &Cancellation,
    timeout: Duration,
) -> Result<Metrics> {
    ensure!(
        !timeout.is_zero() && timeout <= Duration::from_millis(MAX_DURATION_MS),
        "execution timeout must be 1–10000 ms"
    );
    cancel.check()?;
    backend.prepare(plan)?;
    let start = Instant::now();
    let deadline = start + timeout;
    let mut metrics = Metrics::default();
    let mut held = Held {
        backend,
        symbols: Vec::with_capacity(8),
    };
    fn check(held: &mut Held<'_>, cancel: &Cancellation, deadline: Instant) -> Result<()> {
        cancel.check()?;
        ensure!(Instant::now() < deadline, "automation execution timed out");
        held.backend.check_context()
    }
    for action in plan.steps() {
        check(&mut held, cancel, deadline)?;
        let injection = Instant::now();
        match action {
            Action::Text { value } => {
                for character in value.chars() {
                    check(&mut held, cancel, deadline)?;
                    let symbol = crate::Key::text_symbol(character);
                    held.press(symbol)?;
                    held.release(symbol)?;
                }
            }
            Action::Key { key } => {
                held.press(key.keysym())?;
                held.release(key.keysym())?;
            }
            Action::KeyDown { key } => held.press(key.keysym())?,
            Action::KeyUp { key } => held.release(key.keysym())?,
            Action::Shortcut { keys } => {
                for key in keys {
                    check(&mut held, cancel, deadline)?;
                    held.press(key.keysym())?;
                }
                for key in keys.iter().rev() {
                    held.release(key.keysym())?;
                }
            }
            Action::Delay { milliseconds } => {
                let end = Instant::now() + Duration::from_millis(*milliseconds);
                while Instant::now() < end {
                    check(&mut held, cancel, deadline)?;
                    // Sleep on cancellation, checking context at most every 20 ms during a delay.
                    cancel.wait(
                        end.saturating_duration_since(Instant::now())
                            .min(Duration::from_millis(20))
                            .min(deadline.saturating_duration_since(Instant::now())),
                    )?;
                }
            }
            Action::Repeat { .. } => unreachable!(),
        }
        if !matches!(action, Action::Delay { .. }) {
            metrics.injection_us += injection.elapsed().as_micros();
        }
        metrics.completed_actions += 1;
    }
    check(&mut held, cancel, deadline)?;
    metrics.elapsed_us = start.elapsed().as_micros();
    Ok(metrics)
}

struct Job {
    plan: Plan,
    cancel: Cancellation,
    timeout: Duration,
    reply: Sender<Result<Metrics>>,
}
pub struct Ticket {
    pub cancellation: Cancellation,
    reply: Receiver<Result<Metrics>>,
}
impl Ticket {
    pub fn wait(
        &self,
        timeout: Duration,
    ) -> std::result::Result<Result<Metrics>, crossbeam::channel::RecvTimeoutError> {
        self.reply.recv_timeout(timeout)
    }
}
impl Drop for Ticket {
    fn drop(&mut self) {
        self.cancellation.cancel();
    }
}

pub struct Runner {
    tx: Option<Sender<Job>>,
    active: Arc<Mutex<Option<Cancellation>>>,
    stopping: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}
impl Runner {
    pub fn start(
        factory: impl Fn(&Cancellation) -> Result<Box<dyn Backend>> + Send + 'static,
    ) -> Result<Self> {
        let (tx, rx) = bounded::<Job>(1);
        let active = Arc::new(Mutex::new(None));
        let stopping = Arc::new(AtomicBool::new(false));
        let stopping_worker = stopping.clone();
        let active_worker = active.clone();
        let thread = std::thread::Builder::new()
            .name("automation".into())
            .spawn(move || {
                // No input connection or consent request until an actual job is received.
                while let Ok(job) = rx.recv() {
                    {
                        let mut active = active_worker.lock().expect("automation state poisoned");
                        if stopping_worker.load(Ordering::Acquire) {
                            job.cancel.cancel();
                        }
                        *active = Some(job.cancel.clone());
                    }
                    let result = (|| {
                        job.cancel.check()?;
                        let mut backend = factory(&job.cancel)?;
                        execute(&mut *backend, &job.plan, &job.cancel, job.timeout)
                    })();
                    let _ = job.reply.send(result);
                    *active_worker.lock().expect("automation state poisoned") = None;
                }
            })?;
        Ok(Self {
            tx: Some(tx),
            active,
            stopping,
            thread: Some(thread),
        })
    }
    pub fn submit(&self, plan: Plan, timeout: Duration) -> Result<Ticket> {
        ensure!(
            !timeout.is_zero() && timeout <= Duration::from_millis(MAX_DURATION_MS),
            "execution timeout must be 1–10000 ms"
        );
        let cancel = Cancellation::default();
        let (tx, rx) = bounded(1);
        self.tx
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("automation runner stopped"))?
            .try_send(Job {
                plan,
                cancel: cancel.clone(),
                timeout,
                reply: tx,
            })
            .map_err(|_| anyhow::anyhow!("automation queue is full or stopped"))?;
        Ok(Ticket {
            cancellation: cancel,
            reply: rx,
        })
    }
}
impl Drop for Runner {
    fn drop(&mut self) {
        self.stopping.store(true, Ordering::Release);
        if let Some(cancel) = self
            .active
            .lock()
            .expect("automation state poisoned")
            .as_ref()
        {
            cancel.cancel();
        }
        self.tx.take();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Key;
    struct Fake {
        events: Vec<(bool, u32)>,
        fail: bool,
        cancel: Option<Cancellation>,
    }
    impl Backend for Fake {
        fn prepare(&mut self, _: &Plan) -> Result<()> {
            Ok(())
        }
        fn check_context(&mut self) -> Result<()> {
            Ok(())
        }
        fn press(&mut self, k: u32) -> Result<()> {
            self.events.push((true, k));
            if let Some(c) = &self.cancel {
                c.cancel();
            }
            ensure!(!self.fail, "transport rejected input");
            Ok(())
        }
        fn release(&mut self, k: u32) -> Result<()> {
            self.events.push((false, k));
            Ok(())
        }
    }
    fn fake() -> Fake {
        Fake {
            events: vec![],
            fail: false,
            cancel: None,
        }
    }
    #[test]
    fn deterministic_shortcut_and_unicode() {
        let ctrl: Key = "Ctrl".parse().unwrap();
        let a = "A".parse().unwrap();
        let p = Plan::validate(&[
            Action::Shortcut {
                keys: vec![ctrl, a],
            },
            Action::Text {
                value: "🙂".into()
            },
        ])
        .unwrap();
        let mut f = fake();
        execute(&mut f, &p, &Cancellation::default(), Duration::from_secs(1)).unwrap();
        assert_eq!(
            f.events,
            vec![
                (true, ctrl.keysym()),
                (true, a.keysym()),
                (false, a.keysym()),
                (false, ctrl.keysym()),
                (true, Key::text_symbol('🙂')),
                (false, Key::text_symbol('🙂'))
            ]
        );
    }

    #[test]
    fn bounded_queue_rejects_overlap_and_cancels_pending_work() {
        let (entered_tx, entered_rx) = bounded(1);
        let (release_tx, release_rx) = bounded(1);
        let runner = Runner::start(move |_| {
            entered_tx.send(()).unwrap();
            release_rx.recv().unwrap();
            Ok(Box::new(fake()))
        })
        .unwrap();
        let plan = Plan::validate(&[Action::Key {
            key: "Tab".parse().unwrap(),
        }])
        .unwrap();
        let first = runner.submit(plan.clone(), Duration::from_secs(1)).unwrap();
        entered_rx.recv_timeout(Duration::from_secs(2)).unwrap();
        let pending = runner.submit(plan.clone(), Duration::from_secs(1)).unwrap();
        assert!(runner.submit(plan, Duration::from_secs(1)).is_err());
        first.cancellation.cancel();
        pending.cancellation.cancel();
        release_tx.send(()).unwrap();
        assert!(first.wait(Duration::from_secs(2)).unwrap().is_err());
        assert!(pending.wait(Duration::from_secs(2)).unwrap().is_err());
    }
    #[test]
    fn failed_press_is_released() {
        let mut f = fake();
        f.fail = true;
        let p = Plan::validate(&[Action::Key {
            key: "Ctrl".parse().unwrap(),
        }])
        .unwrap();
        assert!(execute(&mut f, &p, &Cancellation::default(), Duration::from_secs(1)).is_err());
        assert_eq!(f.events.len(), 2);
        assert!(!f.events[1].0);
    }
    #[test]
    fn cancellation_releases_owned_modifiers() {
        let cancel = Cancellation::default();
        let mut f = fake();
        f.cancel = Some(cancel.clone());
        let key = "Ctrl".parse().unwrap();
        let p = Plan::validate(&[
            Action::KeyDown { key },
            Action::Delay { milliseconds: 100 },
            Action::KeyUp { key },
        ])
        .unwrap();
        assert!(execute(&mut f, &p, &cancel, Duration::from_secs(1)).is_err());
        assert_eq!(f.events, vec![(true, key.keysym()), (false, key.keysym())]);
    }
    #[test]
    fn timeout_releases_owned_modifiers() {
        let key = "Shift".parse().unwrap();
        let mut f = fake();
        let p = Plan::validate(&[
            Action::KeyDown { key },
            Action::Delay { milliseconds: 100 },
            Action::KeyUp { key },
        ])
        .unwrap();
        assert!(execute(
            &mut f,
            &p,
            &Cancellation::default(),
            Duration::from_millis(10)
        )
        .is_err());
        assert_eq!(f.events, vec![(true, key.keysym()), (false, key.keysym())]);
    }
    #[test]
    fn focus_or_input_loss_stops_before_injection() {
        struct Lost;
        impl Backend for Lost {
            fn prepare(&mut self, _: &Plan) -> Result<()> {
                Ok(())
            }
            fn check_context(&mut self) -> Result<()> {
                bail!("target lost")
            }
            fn press(&mut self, _: u32) -> Result<()> {
                panic!("must not inject")
            }
            fn release(&mut self, _: u32) -> Result<()> {
                panic!("must not release unowned input")
            }
        }
        let p = Plan::validate(&[Action::Key {
            key: "Tab".parse().unwrap(),
        }])
        .unwrap();
        assert!(execute(
            &mut Lost,
            &p,
            &Cancellation::default(),
            Duration::from_secs(1)
        )
        .is_err());
    }
}
