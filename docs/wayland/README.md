> Historical snapshot of commit `0991c1f1`. Keyboard automation and standalone
> X11 support have since been removed. Old source/command links describe that
> revision; see [the current Wayland-only report](../WAYLAND_ONLY.md).

# Wayland capabilities and explicit keyboard automation

This development change adds a working automation runtime, a consent-based
RemoteDesktop portal injector and an X11 injector. It **does not replace the
existing Wayland text-expansion worker** or enable unprivileged global typed
triggers. Actions are explicitly invoked; typing their configured trigger does
not run them. This is a limited implementation, not completion of every requested
production desktop integration.

## Repository audit and API evidence

The workspace already separates detection (`espanso-detect`), matching
(`espanso-match`), middleware (`espanso-engine`), injection (`espanso-inject`),
clipboard and configuration. The worker assembles these components, converts
configured matches, renders variables, erases triggers and injects replacements.
X11 and EVDEV detection/injection remain separate compile-time builds. The legacy
EVDEV source reads input devices; its injector uses uinput. Neither is a portal
implementation. Existing clipboard insertion/restoration and application-info
code are retained. See the earlier [architecture/security audit](../audit/AUDIT.md).

Verified interfaces:

* [RemoteDesktop](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.RemoteDesktop.html)
  permits authorized keyboard **injection**, not passive global keyboard reading.
  We request keyboard only, with no persistent restore token, screen stream,
  pointer or clipboard access. CreateSession → SelectDevices → Start is followed
  by NotifyKeyboardKeysym. No ConnectToEIS call is made: D-Bus and EIS transports
  must not be mixed in a session.
* [InputCapture](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.InputCapture.html)
  requires compositor activation (normally pointer barriers). Enabling a session
  does not grant continuous passive monitoring for text-expander triggers.
* [GlobalShortcuts](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html)
  and [KWin scripting](https://develop.kde.org/docs/plasma/kwin/api/)
  expose shortcuts, not a documented unrestricted typed-character stream.
  Registration of global shortcuts is not implemented in this change. No KWin
  script/plugin is installed.
* [libei](https://libinput.pages.freedesktop.org/libei/) was evaluated (installed
  version 1.6.0). EIS transport is deferred. The
  [Wayland protocol](https://wayland.freedesktop.org/docs/html/apa.html) delivers
  keyboard events to authorized focused clients, not every ordinary client.
  The wlroots virtual-keyboard protocol is injection only, is not universal, and
  is not implemented here.
* X11 uses documented Xlib/XKB and
  [XTest](https://www.x.org/releases/current/doc/xextproto/xtest.html) on a dedicated
  connection. It does not use the legacy injector's physical-modifier clearing.

Related upstream reports reviewed: [#2766](https://github.com/espanso/espanso/issues/2766)
(Wayland latency), [#2079](https://github.com/espanso/espanso/issues/2079)
(key sequences), [#1933](https://github.com/espanso/espanso/issues/1933)
(CLI trigger deletion). Existing device/clipboard/modifier PRs were considered;
this change does not incorporate or claim to solve all of them.

Context7 documentation was retrieved for Zbus, Crossbeam channels and Qt for
Python and Python jsonschema. The implementation was also checked against the actual locked Zbus
5.9.0 source: newer-version `method_timeout` examples do not apply to that
version, so transport futures have explicit deadlines.

## Architecture and implemented features

`espanso-automation` separates the serde action model and validator from the
optional runtime and native backends. `espanso-config` depends on the model only.
Existing matching/rendering middleware is reused and not rewritten. Action
matches are excluded from automatic rolling/regex matching and the expansion
cache. `match exec` refuses them before erasing/injecting anything.

The runtime uses one worker thread and a bounded queue (one active and one pending
job). Its library API rejects excess jobs; CLI processes take an exclusive private
lock and reject overlap. Cancellation wakes delays and portal authorization;
SIGINT/SIGTERM cancel the CLI job. Held keys are released in reverse order on
errors, cancellation and timeouts, as long as the transport remains operational.
Session closure/disconnect fails the job; a subsequent invocation starts a fresh
authorization. There is no automatic replay after compositor restart.
The existing expansion engine's channels are unchanged; the new queue bound
applies to automation only.

No event listener, service or input connection is started by idle expansion
workers for this feature. Connections are created when a CLI job is submitted.
Portal authorization occurs on the automation thread, separate from detection.
The CLI intentionally refuses automation while an expansion worker can observe
its injected input; it never silently disables or resumes a worker. Different
known local X servers can run independently. Unknown/remote displays fail closed. The worker lock in the selected runtime is
held for the complete job, preventing a daemon from restarting that worker.
Workers in other runtime directories are checked through `/proc` at startup;
starting another configuration concurrently is not an atomic exclusion. Keep
other expansion configurations stopped while running a workflow.

## Commands and configuration

Build using the Linux commands in the root README. Both builds include the
portal injector; only the X11 build includes the X11 automation injector.

```sh
espanso automation doctor                  # property queries only; no consent request
espanso automation check --file docs/wayland/examples/workflow.yml
espanso automation run --file /path/to/workflow.yml --backend auto
# KDE/GNOME/other Wayland: stop expansion workers first, then explicitly authorize
espanso automation run --file /path/to/workflow.yml --backend portal --follow-focus --start-delay 3000
```

`auto` selects portal in a Wayland session and X11 otherwise. An X11 build under
Wayland also selects the portal. Explicit X11 selection under Wayland is rejected
because XWayland focus cannot attest native Wayland focus. There is no evdev,
uinput or permission-bypassing fallback.

Portal `--follow-focus` acknowledges that the compositor chooses the target and
that this backend cannot track target validity or concurrent physical typing.
After granting the desktop dialog, use the optional start delay (0–5000 ms) to
focus the intended application. The delay starts **after** authorization. Do not
use this mode for a workflow requiring an invariant target window. Authorization
requests have a 30-second bound per request; execution timeout (1–10000 ms,
default 10000) starts after authorization, delay and preflight. A timeout is a
cooperative execution limit, not a hard process-kill deadline.
Overall authorization is bounded at 90 seconds, in addition to connection setup.

Standalone document:

```yaml
actions:
  - type: text
    value: 'example@example.com'
  - type: key
    key: Tab
  - type: text
    value: 'Example User'
  - type: shortcut
    keys: [Ctrl, A]
  - type: delay
    milliseconds: 100
  - type: repeat
    count: 2
    actions:
      - type: key
        key: Left
```

For named workflows, copy [matches.yml](examples/matches.yml) into the default
configuration's `match/` directory and run
`espanso automation check --trigger ':workflow'` or
`espanso automation run --trigger ':workflow' ...`. This looks up exactly one
named match in the default configuration, independently of active-app filters.
**Typing `:workflow` will not execute it**. Actions do not interpolate variables,
use forms, or support regex triggers. Existing replace/form/regex matches keep
their previous behavior. Do not combine `actions` with text effects, variables or
text injection options. Schema: [automation.schema.json](../../schemas/automation.schema.json).

Key names are case-insensitive: Enter/Return, Tab, Escape/Esc, Backspace, Delete,
Insert, Space, arrows (also ArrowLeft etc.), Home/End, PageUp/PageDown, F1–F24,
A–Z, 0–9, Ctrl/Control, Alt, Shift, Super/Meta. Shortcuts have 1–4 distinct
modifiers followed by exactly one ordinary key. `key_down` and `key_up` require
balanced, nonduplicated keys; text and shortcuts cannot overlap held keys. Raw
keycodes, shell commands and unbounded loops are not supported.

Limits: 256 expanded actions; 4096 total Unicode scalar values; at most four
nested repeats; repeat count 1–20; eight held keys; combined explicit delays below
10 seconds. Standalone files must be regular UTF-8 files of at most 64 KiB.
Runtime validation enforces total/nested budgets beyond the JSON schema.

The CLI prints action counts and microsecond timings only. Execution timing
excludes authorization, optional start delay, backend creation and preflight.
Input-submission timing includes per-character context checks and transport calls,
and excludes explicit delay actions. Neither is a compositor presentation timestamp.

## Security and compatibility

There are no new input-group grants, root requirements, global socket permission
changes, keystroke logs, clipboard reads, secret-bearing diagnostics or implicit
command execution. Debug output redacts text payloads. The CLI lock requires
same-user ownership, no group/other access and rejects final-component symlinks.
This is a cooperative same-user lock, not protection against a malicious process
running under the same UID. Plans intentionally remain in memory while running;
there is no secure-memory/zeroization guarantee. Config files remain user-managed.

X11 preflights every text symbol before sending any input, supports the current
layout's levels 0/1 and never remaps the global keymap. Unavailable Unicode is
rejected; it does not use clipboard/compose fallbacks. During execution it checks
focused XID, layout/locks and pressed-key snapshots. Focus loss, layout changes
or incompatible physical-key state cancel the job. Only owned injected keys are
released. These are snapshots, not atomic isolation: very short physical strokes,
the same physical/injected key and focus races cannot be excluded. Xlib calls
are synchronous and cannot be interrupted while the X server is unresponsive.
Portal RPCs and close attempts have 250 ms bounds. Neither backend can guarantee
key release after SIGKILL, a dead server or revoked permission.
Execution is not transactional: completed text/actions remain after a later
failure or cancellation; the runtime does not try to undo application effects.

| Environment | Existing automatic text expansion | New explicit automation | Evidence |
|---|---|---|---|
| X11 / Xvfb | Existing backend retained | XTest, focused-target checks, mapped text | Private native GUI/worker tests; see RESULTS |
| KDE Plasma Wayland | Legacy EVDEV; requires device privileges | RemoteDesktop with consent and follow-focus limitations | Live properties probed; mocked transport tested; actual permission/injection NOT RUN |
| XWayland in a Wayland session | Existing build limitations remain | Portal only; compositor routes input | Actual application tests NOT RUN |
| GNOME Wayland | Legacy EVDEV limitations remain | Conditional on keyboard-capable portal and consent | NOT RUN |
| Sway/Hyprland/other wlroots | Legacy EVDEV limitations remain | Conditional on installed portal advertising keyboard RemoteDesktop | NOT RUN; virtual-keyboard backend absent |

No desktop name alone is treated as proof of API support. `doctor` reports
advertised interfaces separately from actual granted access. Missing keyboard
capability, permission denial and lost sessions produce errors. GlobalShortcuts
and InputCapture version numbers do not imply passive capture support.

For KDE Plasma 6, run inside the logged-in graphical user's D-Bus session with
`xdg-desktop-portal` and the compositor's portal backend available. This machine's
KDE backend advertises keyboard RemoteDesktop; this is not a version-only promise
for every installation. No KWin scripting, input groups or socket changes are
part of setup. Existing workers must be stopped before portal automation.

Troubleshooting:

* Portal missing/keyboard unavailable: inspect `automation doctor` and the
  compositor's portal backend. GlobalShortcuts/InputCapture versions alone are
  insufficient; the runtime exits without a privileged fallback.
* Authorization cancelled/denied/timed out: no job is replayed. Retry explicitly
  and complete the desktop dialog within the request deadline.
* Active worker/overlapping execution: stop workers or wait for the other job;
  the CLI does not disable a worker or queue another CLI invocation silently.
* X11 context/keymap changed: release physical keys, settle focus/layout and
  retry. A newly initialized virtual keyboard can cause a genuine map change;
  the context check is retained.
* X11 unmapped text: select a layout containing the required symbols or change
  the workflow. This backend will not rewrite the global keymap or silently
  route text through the clipboard.

## Tests, measurements and remaining work

See [executed results](RESULTS.md) for counts, timings, raw observations and
before/after comparisons. The private D-Bus contract tests cover success,
response-before-method-reply, Unicode, denial, cancellation, close/revocation and
transport deadlines. They require `dbus-daemon`, now explicit in Linux CI.
They are not compositor integration tests.

The private Qt/Xvfb test requires Python PySide6 (a test dependency only), Xvfb,
libX11 and libXtst. It never connects to the user's display:

```sh
python3 scripts/check_automation_schemas.py --output /tmp/automation-schemas.json
python3 scripts/check_keyboard_automation.py --binary target/audit/head/release/espanso --output /tmp/automation.json --samples 31
cargo run --locked --release -p espanso-match --example latency --target-dir target/audit/head > /tmp/matcher.json
python3 scripts/benchmark_linux.py --binary before=target/audit/espanso-pre-wayland-automation --binary after=target/audit/head/release/espanso --output /tmp/cli.json --runs 61
cc scripts/x11_expansion_probe.c -o /tmp/espanso-x11-probe -lX11 -lXtst
python3 scripts/benchmark_worker.py --binary before=target/audit/espanso-pre-wayland-automation --binary after=target/audit/head/release/espanso --probe /tmp/espanso-x11-probe --output /tmp/worker.json --cycles 7
```

The pre-task binary is a preserved earlier **audited working tree**, not a
published release or pristine Git revision. Its hash is recorded in raw/. The
earlier [Linux-only comparison](../audit/BENCHMARKS.md) also measures the actual
previous Git commit `0cadaead`; these are separate comparisons. No performance
gain from removing platforms is attributed to the new feature.

Not implemented/verified: unrestricted native typed-trigger capture, portal
GlobalShortcuts registration, libei/EIS, compositor-specific virtual keyboards,
portal focus/physical-input tracking, automatic action triggers, real compositor
restart recovery, full desktop/app/layout matrix, end-to-end Wayland latency,
long-duration leak/allocation profiling and production certification. Existing
dependency advisories and native compiler warnings in the earlier audit remain
release risks. Matching microbenchmarks and submission timing do not establish
visible Wayland latency targets. Further optimization requires that measurement.

## Version

Current version stays **3.0.0-dev.1**. The earlier Linux-only fork dropped support
from 2.4.1, so the recommended next stable version remains **3.0.0**. The proposed
2.4.0 would be a downgrade and is not applied. This uncommitted development tree
has not been released or deployed. See the [changelog](../../CHANGELOG.md).
