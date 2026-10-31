//! Runner dispatch to a no-op backend, NOT compositor or expansion-engine latency.
use anyhow::Result;
use crossbeam::channel::{bounded, Sender};
use espanso_automation::{Action, Backend, Plan, Runner};
use std::time::{Duration, Instant};

struct Observer(Sender<Instant>);
impl Backend for Observer {
    fn prepare(&mut self, _: &Plan) -> Result<()> {
        Ok(())
    }
    fn check_context(&mut self) -> Result<()> {
        Ok(())
    }
    fn press(&mut self, _: u32) -> Result<()> {
        self.0.send(Instant::now())?;
        Ok(())
    }
    fn release(&mut self, _: u32) -> Result<()> {
        Ok(())
    }
}
fn main() -> Result<()> {
    let (tx, rx) = bounded(1);
    let runner = Runner::start(move |_| Ok(Box::new(Observer(tx.clone()))))?;
    let plan = Plan::validate(&[Action::Key {
        key: "Tab".parse()?,
    }])?;
    let mut samples = Vec::with_capacity(10_000);
    for index in 0..10_100 {
        let start = Instant::now();
        let job = runner.submit(plan.clone(), Duration::from_secs(1))?;
        let first_press = rx.recv_timeout(Duration::from_secs(1))?;
        job.wait(Duration::from_secs(1))??;
        if index >= 100 {
            samples.push(first_press.duration_since(start).as_nanos());
        }
    }
    println!("{{\"backend\":\"no-op observer\",\"warmup\":100,\"samples_ns\":{samples:?}}}");
    Ok(())
}
