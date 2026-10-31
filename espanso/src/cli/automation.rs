use super::{CliModule, CliModuleArgs};
use anyhow::{anyhow, bail, ensure, Context, Result};
use espanso_automation::{model::MAX_DURATION_MS, portal, Backend, Document, Plan, Runner};
use espanso_config::matches::{MatchCause, MatchEffect};
use fs2::FileExt;
use std::{
    fs::OpenOptions,
    io::Read,
    os::unix::fs::{MetadataExt, OpenOptionsExt},
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

static INTERRUPTED: AtomicBool = AtomicBool::new(false);
extern "C" fn interrupt(_: libc::c_int) {
    INTERRUPTED.store(true, Ordering::Relaxed);
}
struct Signals(libc::sighandler_t, libc::sighandler_t);
impl Signals {
    fn install() -> Self {
        INTERRUPTED.store(false, Ordering::Relaxed);
        unsafe {
            Self(
                libc::signal(libc::SIGINT, interrupt as *const () as libc::sighandler_t),
                libc::signal(libc::SIGTERM, interrupt as *const () as libc::sighandler_t),
            )
        }
    }
}
impl Drop for Signals {
    fn drop(&mut self) {
        unsafe {
            libc::signal(libc::SIGINT, self.0);
            libc::signal(libc::SIGTERM, self.1);
        }
    }
}

pub fn new() -> CliModule {
    CliModule {
        subcommand: "automation".into(),
        requires_paths: true,
        entry: main,
        ..Default::default()
    }
}
fn main(args: CliModuleArgs) -> i32 {
    match run(args) {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("automation: {error:#}");
            2
        }
    }
}

fn document(path: &str) -> Result<Plan> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK)
        .open(path)
        .context("cannot open automation file")?;
    ensure!(
        file.metadata()?.is_file(),
        "automation document must be a regular file"
    );
    let mut bytes = Vec::new();
    file.take(65_537).read_to_end(&mut bytes)?;
    ensure!(bytes.len() <= 65_536, "automation document exceeds 64 KiB");
    let text =
        std::str::from_utf8(&bytes).map_err(|_| anyhow!("automation document must be UTF-8"))?;
    let parsed:Document=serde_norway::from_str(text).map_err(|error| {
        let where_=error.location().map_or_else(String::new,|p|format!(" at line {}, column {}",p.line(),p.column()));
        anyhow!(format!("invalid automation document{where_}; check action fields and key names against the schema"))
    })?;
    Plan::validate(&parsed.actions)
}

fn plan(cli: &clap::ArgMatches, config: &Path) -> Result<Plan> {
    if let Some(file) = cli.value_of("file") {
        return document(file);
    }
    let trigger = cli
        .value_of("trigger")
        .ok_or_else(|| anyhow!("specify --file or --trigger"))?;
    let loaded = crate::config::load_config(config)
        .map_err(|_| anyhow!("cannot load configuration; check YAML and the automation schema"))?;
    ensure!(
        loaded.non_fatal_errors.is_empty(),
        "configuration contains invalid matches; correct the configuration before automation"
    );
    let set = loaded
        .match_store
        .query(loaded.config_store.default().match_paths());
    let matches:Vec<_>=set.matches.iter().filter(|m| matches!(&m.cause,MatchCause::Trigger(cause) if cause.triggers.iter().any(|value|value==trigger))).collect();
    ensure!(
        matches.len() == 1,
        "trigger must identify exactly one match in the default configuration"
    );
    match &matches[0].effect {
        MatchEffect::Actions(actions) => Plan::validate(actions),
        _ => bail!(
            "selected match has no actions; existing text matches still use the expansion worker"
        ),
    }
}

fn local_x_server(display: &str) -> Option<u32> {
    display.strip_prefix(':')?.split('.').next()?.parse().ok()
}

fn prevent_recursion(runtime: &Path, x11_backend: bool) -> Result<std::fs::File> {
    // Do not change the worker's enabled state or interfere with another configuration.
    let worker_lock = runtime.join("espanso-worker.lock");
    let worker_guard = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW)
        .open(worker_lock)?;
    worker_guard.try_lock_exclusive().map_err(|_|anyhow!("stop the expansion worker before standalone automation to prevent injected-trigger recursion"))?;
    // A worker belonging to another runtime directory can also see global X11 input.
    for entry in std::fs::read_dir("/proc")? {
        let Ok(entry) = entry else { continue };
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        if metadata.uid() != unsafe { libc::geteuid() } {
            continue;
        }
        let Ok(command) = std::fs::read(entry.path().join("cmdline")) else {
            continue;
        };
        let mut parts = command.split(|c| *c == 0);
        let executable = parts.next().unwrap_or_default();
        let name = executable.rsplit(|c| *c == b'/').next().unwrap_or_default();
        if name.starts_with(b"espanso") && parts.next() == Some(b"worker".as_slice()) {
            // A worker on a different local X server cannot observe this server's
            // XTest events. Fail closed for remote/unknown displays and Wayland.
            if x11_backend {
                let current = std::env::var("DISPLAY")
                    .ok()
                    .and_then(|v| local_x_server(&v));
                let worker = std::fs::read(entry.path().join("environ"))
                    .ok()
                    .and_then(|env| {
                        env.split(|c| *c == 0).find_map(|v| {
                            let value = v.strip_prefix(b"DISPLAY=")?;
                            local_x_server(std::str::from_utf8(value).ok()?)
                        })
                    });
                if matches!((current, worker), (Some(a), Some(b)) if a != b) {
                    continue;
                }
            }
            bail!(
                "an Espanso expansion worker is running; stop workers before standalone automation"
            );
        }
    }
    // Keep this lock for the entire job: a daemon must not restart an observing
    // worker in this runtime directory between validation and injection.
    Ok(worker_guard)
}

fn run(args: CliModuleArgs) -> Result<()> {
    let cli = args
        .cli_args
        .ok_or_else(|| anyhow!("missing automation arguments"))?;
    let paths = args.paths.ok_or_else(|| anyhow!("missing runtime paths"))?;
    if cli.subcommand_matches("doctor").is_some() {
        let capabilities = portal::probe();
        let value = serde_json::json!({"wayland_session":wayland_session(),
            "compiled_x11_automation":!cfg!(feature="wayland"),
            "capture":{"passive_wayland_text":false,"legacy_evdev":"existing expansion backend; privileged device access is not used by automation"},
            "portal":capabilities.as_ref().ok(),"portal_error":capabilities.err().map(|_|"portal unavailable or probe timed out"),
            "automation_transport":"RemoteDesktop D-Bus NotifyKeyboardKeysym; EIS transport not opened",
            "focus_policy":"X11 checks target/key state; portal requires explicit --follow-focus and cannot attest target/physical typing"});
        println!("{}", serde_json::to_string_pretty(&value)?);
        return Ok(());
    }
    if let Some(check) = cli.subcommand_matches("check") {
        let plan = plan(check, &paths.config)?;
        println!("valid automation: {} expanded actions", plan.steps().len());
        return Ok(());
    }
    let cli = cli
        .subcommand_matches("run")
        .ok_or_else(|| anyhow!("use automation doctor, check, or run"))?;
    let plan = plan(cli, &paths.config)?;
    let timeout: u64 = cli
        .value_of("timeout")
        .unwrap_or("10000")
        .parse()
        .map_err(|_| anyhow!("timeout must be an integer"))?;
    ensure!(
        (1..=MAX_DURATION_MS).contains(&timeout),
        "timeout must be 1–10000 ms"
    );
    let delay: u64 = cli
        .value_of("start-delay")
        .unwrap_or("0")
        .parse()
        .map_err(|_| anyhow!("start-delay must be an integer"))?;
    ensure!(delay <= 5000, "start-delay must be 0–5000 ms");
    let selected = match cli.value_of("backend").unwrap_or("auto") {
        "auto" => {
            if wayland_session() {
                "portal"
            } else {
                "x11"
            }
        }
        "portal" => "portal",
        "x11" => "x11",
        _ => bail!("unsupported backend"),
    };
    ensure!(selected!="x11" || !wayland_session(),"X11 automation cannot verify native Wayland focus; use the portal backend in a Wayland session");
    let follow_focus = cli.is_present("follow-focus");
    ensure!(selected!="portal" || follow_focus,"portal cannot track target/focus or physical typing; explicit --follow-focus consent is required");
    let lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW)
        .open(paths.runtime.join("automation.lock"))?;
    let metadata = lock.metadata()?;
    ensure!(
        metadata.uid() == unsafe { libc::geteuid() } && metadata.mode() & 0o077 == 0,
        "automation lock must be owned by this user and private (mode 0600)"
    );
    lock.try_lock_exclusive()
        .map_err(|_| anyhow!("another automation is running; overlapping execution is rejected"))?;
    let _worker_guard = prevent_recursion(&paths.runtime, selected == "x11")?;
    let _signals = Signals::install();
    let runner = Runner::start(move |cancel| -> Result<Box<dyn Backend>> {
        let backend: Box<dyn Backend> = if selected == "portal" {
            Box::new(portal::Portal::authorize(cancel, follow_focus)?)
        } else {
            #[cfg(not(feature = "wayland"))]
            {
                Box::new(espanso_automation::x11::X11::open()?)
            }
            #[cfg(feature = "wayland")]
            {
                bail!("this build has no X11 backend; select portal or use an X11 build")
            }
        };
        if delay > 0 {
            eprintln!("backend authorized; execution begins after {delay} ms");
        }
        cancel.wait(Duration::from_millis(delay))?;
        Ok(backend)
    })?;
    let ticket = runner.submit(plan, Duration::from_millis(timeout))?;
    loop {
        if INTERRUPTED.load(Ordering::Relaxed) {
            ticket.cancellation.cancel();
        }
        match ticket.wait(Duration::from_millis(50)) {
            Ok(result) => {
                let metrics = result?;
                println!(
                    "completed {} actions; execution={} us, input submission={} us",
                    metrics.completed_actions, metrics.elapsed_us, metrics.injection_us
                );
                break;
            }
            Err(crossbeam::channel::RecvTimeoutError::Timeout) => {}
            Err(_) => bail!("automation worker stopped unexpectedly"),
        }
    }
    Ok(())
}
fn wayland_session() -> bool {
    std::env::var("XDG_SESSION_TYPE").is_ok_and(|value| value == "wayland")
        || std::env::var_os("WAYLAND_DISPLAY").is_some()
}

#[cfg(test)]
mod tests {
    use super::local_x_server;
    #[test]
    fn distinguishes_only_known_local_x_servers() {
        assert_eq!(local_x_server(":0"), Some(0));
        assert_eq!(local_x_server(":0.1"), Some(0));
        assert_eq!(local_x_server(":12.0"), Some(12));
        for value in ["localhost:0", "host:12", "", ":", "wayland-1"] {
            assert_eq!(local_x_server(value), None);
        }
    }
}
