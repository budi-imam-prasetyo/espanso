//! XDG `RemoteDesktop`'s documented D-Bus transport. No EIS connection is opened:
//! the two transports must never be mixed within a session.
use crate::{Backend, Cancellation, Plan};
use anyhow::{anyhow, bail, ensure, Result};
use futures_lite::{future, StreamExt};
use serde::Serialize;
use std::{
    collections::HashMap,
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};
use zbus::{
    zvariant::{OwnedObjectPath, OwnedValue},
    Connection, Proxy,
};

const DEST: &str = "org.freedesktop.portal.Desktop";
const ROOT: &str = "/org/freedesktop/portal/desktop";
const REMOTE: &str = "org.freedesktop.portal.RemoteDesktop";
static TOKEN: AtomicU64 = AtomicU64::new(1);
type Options = HashMap<String, OwnedValue>;
async fn bounded<T>(
    operation: impl std::future::Future<Output = Result<T>>,
    duration: Duration,
) -> Result<T> {
    future::or(operation, async {
        async_io::Timer::after(duration).await;
        Err(anyhow!("portal operation timed out"))
    })
    .await
}

fn token() -> String {
    format!(
        "espanso_{}_{}",
        std::process::id(),
        TOKEN.fetch_add(1, Ordering::Relaxed)
    )
}
fn sender(connection: &Connection) -> Result<String> {
    Ok(connection
        .unique_name()
        .ok_or_else(|| anyhow!("session bus has no unique name"))?
        .as_str()
        .trim_start_matches(':')
        .replace('.', "_"))
}
fn decode_response(code: u32, values: Options) -> Result<Options> {
    match code {
        0 => Ok(values),
        1 => bail!("portal request cancelled by user"),
        _ => bail!("portal permission denied or request failed"),
    }
}

async fn request<B>(
    conn: &Connection,
    method: &str,
    request_token: &str,
    body: &B,
    cancel: &Cancellation,
) -> Result<Options>
where
    B: serde::Serialize + zbus::zvariant::DynamicType,
{
    cancel.check()?;
    let path = format!(
        "/org/freedesktop/portal/desktop/request/{}/{}",
        sender(conn)?,
        request_token
    );
    let request_proxy =
        Proxy::new(conn, DEST, path.as_str(), "org.freedesktop.portal.Request").await?;
    // Subscribe before calling: the portal may respond before the method reply.
    let mut responses = request_proxy.receive_signal("Response").await?;
    let response = async {
        let portal = Proxy::new(conn, DEST, ROOT, REMOTE).await?;
        let returned: OwnedObjectPath = portal.call(method, body).await?;
        ensure!(
            returned.as_str() == path,
            "portal returned an unexpected request path"
        );
        let message = responses
            .next()
            .await
            .ok_or_else(|| anyhow!("portal disconnected before replying"))?;
        let (code, values): (u32, Options) = message.body().deserialize()?;
        decode_response(code, values)
    };
    let cancelled = async {
        future::or(
            async {
                cancel.cancelled().await;
            },
            async {
                async_io::Timer::after(Duration::from_secs(30)).await;
            },
        )
        .await;
        Err(anyhow!(
            "portal authorization cancelled or exceeded 30 seconds"
        ))
    };
    let result = future::or(response, cancelled).await;
    if result.is_err() {
        let _ = bounded(
            async { Ok(request_proxy.call::<_, _, ()>("Close", &()).await?) },
            Duration::from_millis(250),
        )
        .await;
    }
    result
}

#[derive(Debug, Serialize)]
pub struct Capabilities {
    pub remote_desktop_version: Option<u32>,
    pub keyboard_advertised: bool,
    pub global_shortcuts_version: Option<u32>,
    pub input_capture_version: Option<u32>,
    pub passive_global_text_capture: bool,
    pub portal_focus_tracking: bool,
    pub consent_required: bool,
}

pub fn connection() -> Result<Connection> {
    future::block_on(future::or(
        async { Ok(zbus::connection::Builder::session()?.build().await?) },
        async {
            async_io::Timer::after(Duration::from_secs(3)).await;
            Err(anyhow!("session bus connection timed out"))
        },
    ))
}
pub fn probe() -> Result<Capabilities> {
    future::block_on(bounded(probe_on(&connection()?), Duration::from_secs(3)))
}
async fn probe_on(conn: &Connection) -> Result<Capabilities> {
    async fn version(conn: &Connection, interface: &str) -> Option<u32> {
        let proxy = Proxy::new(conn, DEST, ROOT, interface).await.ok()?;
        proxy.get_property("version").await.ok()
    }
    let remote_desktop_version = version(conn, REMOTE).await;
    let keyboard_advertised = if remote_desktop_version.is_some() {
        let proxy = Proxy::new(conn, DEST, ROOT, REMOTE).await?;
        proxy
            .get_property::<u32>("AvailableDeviceTypes")
            .await
            .unwrap_or(0)
            & 1
            != 0
    } else {
        false
    };
    Ok(Capabilities {
        remote_desktop_version,
        keyboard_advertised,
        global_shortcuts_version: version(conn, "org.freedesktop.portal.GlobalShortcuts").await,
        input_capture_version: version(conn, "org.freedesktop.portal.InputCapture").await,
        passive_global_text_capture: false,
        portal_focus_tracking: false,
        consent_required: true,
    })
}

pub struct Portal {
    conn: Connection,
    session: OwnedObjectPath,
    remote: Proxy<'static>,
    closed: zbus::proxy::SignalStream<'static>,
}
impl Portal {
    pub fn authorize(cancel: &Cancellation, follow_focus: bool) -> Result<Self> {
        ensure!(follow_focus,"portal cannot attest focused window or physical key state; explicit --follow-focus is required");
        future::block_on(future::or(
            bounded(
                Self::authorize_on(connection()?, cancel),
                Duration::from_secs(90),
            ),
            async {
                cancel.cancelled().await;
                Err(anyhow!("portal authorization cancelled"))
            },
        ))
    }
    async fn authorize_on(conn: Connection, cancel: &Cancellation) -> Result<Self> {
        let capabilities = probe_on(&conn).await?;
        ensure!(capabilities.keyboard_advertised,"RemoteDesktop keyboard injection is unavailable; no evdev or fake-input fallback was attempted");
        let request_token = token();
        let session_token = token();
        let mut options = Options::new();
        options.insert(
            "handle_token".into(),
            zbus::zvariant::Str::from(request_token.as_str()).into(),
        );
        options.insert(
            "session_handle_token".into(),
            zbus::zvariant::Str::from(session_token.as_str()).into(),
        );
        let mut values =
            request(&conn, "CreateSession", &request_token, &(options,), cancel).await?;
        // The portal's session_handle result is a string (not an object-path variant).
        let handle = String::try_from(
            values
                .remove("session_handle")
                .ok_or_else(|| anyhow!("portal omitted session handle"))?,
        )?;
        let expected = format!(
            "/org/freedesktop/portal/desktop/session/{}/{}",
            sender(&conn)?,
            session_token
        );
        ensure!(
            handle == expected,
            "portal returned an unexpected session path"
        );
        let session = OwnedObjectPath::try_from(handle)?;
        let proxy = Proxy::new(
            &conn,
            DEST,
            session.clone(),
            "org.freedesktop.portal.Session",
        )
        .await?;
        let closed = proxy.receive_signal("Closed").await?;
        let remote = Proxy::new(&conn, DEST, ROOT, REMOTE).await?;
        let result = Self {
            conn,
            session,
            remote,
            closed,
        };
        // From here on, every error drops result and closes the session.
        let request_token = token();
        let mut options = Options::new();
        options.insert(
            "handle_token".into(),
            zbus::zvariant::Str::from(request_token.as_str()).into(),
        );
        options.insert("types".into(), 1_u32.into()); // Keyboard only. No screen/pointer/clipboard permission.
        request(
            &result.conn,
            "SelectDevices",
            &request_token,
            &(&result.session, options),
            cancel,
        )
        .await?;
        let request_token = token();
        let mut options = Options::new();
        options.insert(
            "handle_token".into(),
            zbus::zvariant::Str::from(request_token.as_str()).into(),
        );
        let mut granted = request(
            &result.conn,
            "Start",
            &request_token,
            &(&result.session, "", options),
            cancel,
        )
        .await?;
        let devices = u32::try_from(
            granted
                .remove("devices")
                .ok_or_else(|| anyhow!("portal omitted granted devices"))?,
        )?;
        ensure!(devices & 1 != 0, "portal did not grant keyboard access");
        Ok(result)
    }
    fn notify(&self, symbol: u32, pressed: bool) -> Result<()> {
        future::block_on(async {
            let call = async {
                Ok(self
                    .remote
                    .call::<_, _, ()>(
                        "NotifyKeyboardKeysym",
                        &(
                            &self.session,
                            Options::new(),
                            i32::try_from(symbol)?,
                            u32::from(pressed),
                        ),
                    )
                    .await?)
            };
            bounded(call,Duration::from_millis(250)).await.map_err(|_|anyhow!("portal rejected keyboard input or timed out; permission may have been revoked"))
        })
    }
}
impl Backend for Portal {
    fn prepare(&mut self, _: &Plan) -> Result<()> {
        self.check_context()
    }
    fn check_context(&mut self) -> Result<()> {
        let state = future::block_on(future::poll_once(self.closed.next()));
        ensure!(
            state.is_none(),
            "portal session closed or permission revoked"
        );
        Ok(())
    }
    fn press(&mut self, symbol: u32) -> Result<()> {
        self.notify(symbol, true)
    }
    fn release(&mut self, symbol: u32) -> Result<()> {
        self.notify(symbol, false)
    }
}
impl Drop for Portal {
    fn drop(&mut self) {
        // Close is best-effort and bounded, including on failed authorization.
        let conn = self.conn.clone();
        let session = self.session.clone();
        let _ = future::block_on(bounded(
            async {
                let proxy =
                    Proxy::new(&conn, DEST, session, "org.freedesktop.portal.Session").await?;
                Ok(proxy.call::<_, _, ()>("Close", &()).await?)
            },
            Duration::from_millis(250),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn denied_and_cancelled_are_errors() {
        assert!(decode_response(1, Options::new()).is_err());
        assert!(decode_response(2, Options::new()).is_err());
        assert!(decode_response(0, Options::new()).is_ok());
    }
    #[test]
    fn focus_consent_is_required_before_connection() {
        assert!(Portal::authorize(&Cancellation::default(), false).is_err());
    }

    use std::{
        io::{BufRead, BufReader},
        process::{Child, Command, Stdio},
        sync::{atomic::AtomicUsize, Arc, Mutex},
    };
    use zbus::message::Header;
    #[derive(Clone, Default)]
    struct Observations {
        events: Arc<Mutex<Vec<(i32, u32)>>>,
        sessions_closed: Arc<AtomicUsize>,
        requests_closed: Arc<AtomicUsize>,
    }
    struct Bus {
        child: Child,
        address: String,
    }
    impl Bus {
        fn new() -> Self {
            let mut child = Command::new("dbus-daemon")
                .args(["--session", "--nofork", "--print-address=1"])
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .expect("D-Bus contract tests require dbus-daemon");
            let mut address = String::new();
            BufReader::new(child.stdout.take().unwrap())
                .read_line(&mut address)
                .unwrap();
            Self {
                child,
                address: address.trim().to_owned(),
            }
        }
        async fn client(&self) -> Connection {
            zbus::connection::Builder::address(self.address.as_str())
                .unwrap()
                .build()
                .await
                .unwrap()
        }
    }
    impl Drop for Bus {
        fn drop(&mut self) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
    struct Request(Observations);
    #[zbus::interface(name = "org.freedesktop.portal.Request")]
    impl Request {
        fn close(&self) {
            self.0.requests_closed.fetch_add(1, Ordering::SeqCst);
        }
    }
    struct Session(Observations);
    #[zbus::interface(name = "org.freedesktop.portal.Session")]
    impl Session {
        fn close(&self) {
            self.0.sessions_closed.fetch_add(1, Ordering::SeqCst);
        }
    }
    struct Mock {
        mode: u32,
        observed: Observations,
    }
    async fn reply(
        conn: &Connection,
        header: &Header<'_>,
        options: &Options,
        values: Options,
        code: u32,
        observed: &Observations,
        emit: bool,
    ) -> zbus::fdo::Result<OwnedObjectPath> {
        let from = header.sender().unwrap();
        let name = from.as_str().trim_start_matches(':').replace('.', "_");
        let token = <&str>::try_from(options.get("handle_token").unwrap()).unwrap();
        let path = OwnedObjectPath::try_from(format!(
            "/org/freedesktop/portal/desktop/request/{name}/{token}"
        ))
        .unwrap();
        conn.object_server()
            .at(path.clone(), Request(observed.clone()))
            .await
            .unwrap();
        if emit {
            conn.emit_signal(
                Some(from.as_str()),
                path.clone(),
                "org.freedesktop.portal.Request",
                "Response",
                &(code, values),
            )
            .await
            .unwrap();
        }
        Ok(path)
    }
    #[zbus::interface(name = "org.freedesktop.portal.RemoteDesktop")]
    impl Mock {
        #[zbus(property, name = "version")]
        fn version(&self) -> u32 {
            2
        }
        #[zbus(property)]
        fn available_device_types(&self) -> u32 {
            1
        }
        async fn create_session(
            &self,
            options: Options,
            #[zbus(header)] header: Header<'_>,
            #[zbus(connection)] conn: &Connection,
        ) -> zbus::fdo::Result<OwnedObjectPath> {
            let name = header
                .sender()
                .unwrap()
                .as_str()
                .trim_start_matches(':')
                .replace('.', "_");
            let token = <&str>::try_from(options.get("session_handle_token").unwrap()).unwrap();
            let session = format!("/org/freedesktop/portal/desktop/session/{name}/{token}");
            conn.object_server()
                .at(session.clone(), Session(self.observed.clone()))
                .await
                .unwrap();
            let mut values = Options::new();
            values.insert(
                "session_handle".into(),
                zbus::zvariant::Str::from(session).into(),
            );
            // Intentionally emit before the method reply to exercise subscription ordering.
            reply(
                conn,
                &header,
                &options,
                values,
                0,
                &self.observed,
                self.mode != 2,
            )
            .await
        }
        async fn select_devices(
            &self,
            _session: OwnedObjectPath,
            options: Options,
            #[zbus(header)] header: Header<'_>,
            #[zbus(connection)] conn: &Connection,
        ) -> zbus::fdo::Result<OwnedObjectPath> {
            assert_eq!(u32::try_from(options.get("types").unwrap()).unwrap(), 1);
            reply(
                conn,
                &header,
                &options,
                Options::new(),
                0,
                &self.observed,
                true,
            )
            .await
        }
        async fn start(
            &self,
            session: OwnedObjectPath,
            _parent: String,
            options: Options,
            #[zbus(header)] header: Header<'_>,
            #[zbus(connection)] conn: &Connection,
        ) -> zbus::fdo::Result<OwnedObjectPath> {
            let mut values = Options::new();
            values.insert("devices".into(), 1_u32.into());
            if self.mode == 4 {
                conn.emit_signal(
                    header.sender().map(zbus::names::UniqueName::as_str),
                    session,
                    "org.freedesktop.portal.Session",
                    "Closed",
                    &Options::new(),
                )
                .await
                .unwrap();
            }
            reply(
                conn,
                &header,
                &options,
                values,
                u32::from(self.mode == 1),
                &self.observed,
                true,
            )
            .await
        }
        fn notify_keyboard_keysym(
            &self,
            _session: OwnedObjectPath,
            _options: Options,
            symbol: i32,
            state: u32,
        ) -> zbus::fdo::Result<()> {
            self.observed.events.lock().unwrap().push((symbol, state));
            if self.mode == 3 {
                Err(zbus::fdo::Error::AccessDenied("revoked".into()))
            } else {
                Ok(())
            }
        }
    }
    async fn service(bus: &Bus, mode: u32, observed: Observations) -> Connection {
        zbus::connection::Builder::address(bus.address.as_str())
            .unwrap()
            .name(DEST)
            .unwrap()
            .serve_at(ROOT, Mock { mode, observed })
            .unwrap()
            .build()
            .await
            .unwrap()
    }
    #[test]
    fn authorized_dbus_contract_unicode_and_cleanup() {
        future::block_on(async {
            let bus = Bus::new();
            let observed = Observations::default();
            let _service = service(&bus, 0, observed.clone()).await;
            let mut portal = Portal::authorize_on(bus.client().await, &Cancellation::default())
                .await
                .unwrap();
            let plan = Plan::validate(&[crate::Action::Text {
                value: "é🙂".into(),
            }])
            .unwrap();
            crate::runtime::execute(
                &mut portal,
                &plan,
                &Cancellation::default(),
                Duration::from_secs(1),
            )
            .unwrap();
            drop(portal);
            assert_eq!(
                *observed.events.lock().unwrap(),
                vec![(0xe9, 1), (0xe9, 0), (0x0101_f642, 1), (0x0101_f642, 0)]
            );
            assert_eq!(observed.sessions_closed.load(Ordering::SeqCst), 1);
        });
    }
    #[test]
    fn permission_denial_closes_session_without_input() {
        future::block_on(async {
            let bus = Bus::new();
            let observed = Observations::default();
            let _service = service(&bus, 1, observed.clone()).await;
            assert!(
                Portal::authorize_on(bus.client().await, &Cancellation::default())
                    .await
                    .is_err()
            );
            assert!(observed.events.lock().unwrap().is_empty());
            assert_eq!(observed.sessions_closed.load(Ordering::SeqCst), 1);
        });
    }
    #[test]
    fn cancellation_closes_pending_request() {
        future::block_on(async {
            let bus = Bus::new();
            let observed = Observations::default();
            let _service = service(&bus, 2, observed.clone()).await;
            let cancel = Cancellation::default();
            let signal = cancel.clone();
            let thread = std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(50));
                signal.cancel();
            });
            assert!(Portal::authorize_on(bus.client().await, &cancel)
                .await
                .is_err());
            thread.join().unwrap();
            assert!(observed.events.lock().unwrap().is_empty());
            assert_eq!(observed.requests_closed.load(Ordering::SeqCst), 1);
        });
    }
    #[test]
    fn revoked_input_attempts_release_then_closes_session() {
        future::block_on(async {
            let bus = Bus::new();
            let observed = Observations::default();
            let _service = service(&bus, 3, observed.clone()).await;
            let mut portal = Portal::authorize_on(bus.client().await, &Cancellation::default())
                .await
                .unwrap();
            let plan = Plan::validate(&[crate::Action::Key {
                key: "Ctrl".parse().unwrap(),
            }])
            .unwrap();
            assert!(crate::runtime::execute(
                &mut portal,
                &plan,
                &Cancellation::default(),
                Duration::from_secs(1)
            )
            .is_err());
            drop(portal);
            assert_eq!(observed.events.lock().unwrap().len(), 2);
            assert_eq!(observed.events.lock().unwrap()[1].1, 0);
            assert_eq!(observed.sessions_closed.load(Ordering::SeqCst), 1);
        });
    }
    #[test]
    fn closed_session_refuses_input() {
        future::block_on(async {
            let bus = Bus::new();
            let observed = Observations::default();
            let _service = service(&bus, 4, observed.clone()).await;
            let mut portal = Portal::authorize_on(bus.client().await, &Cancellation::default())
                .await
                .unwrap();
            assert!(portal.check_context().is_err());
            assert!(observed.events.lock().unwrap().is_empty());
        });
    }
    #[test]
    fn transport_deadline_is_bounded() {
        let start = std::time::Instant::now();
        assert!(future::block_on(bounded(
            std::future::pending::<Result<()>>(),
            Duration::from_millis(10)
        ))
        .is_err());
        assert!(start.elapsed() < Duration::from_secs(1));
    }
}
