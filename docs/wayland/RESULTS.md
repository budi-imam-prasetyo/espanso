> Historical snapshot of commit `0991c1f1`. Keyboard automation and standalone
> X11 support have since been removed. Old source/command links describe that
> revision; see [the current Wayland-only report](../WAYLAND_ONLY.md).

# Implementation, verification and benchmark report

This continuation implements explicit keyboard automation and authorized portal
injection. **Full native Wayland text expansion and production desktop validation
are not complete.** Capability restrictions are not bypassed. Commands and the
compatibility matrix are in [the integration guide](README.md); changed source
paths are in [FILES.txt](FILES.txt). All changes remain uncommitted.

## Repository audit and architecture decisions

The existing detector → matching middleware → renderer → trigger erasure →
injector flow remains intact. The new `espanso-automation` crate adds a typed
model, validator, scheduler and backend contract alongside that flow. Config
loads action matches but excludes them from automatic expansion, regex matching
and the expansion cache. The CLI invokes actions explicitly without deleting a
trigger. No existing detector, clipboard implementation or matcher is rewritten.

The existing EVDEVSource/EVDEVInjector remain legacy device backends, not native
permission-mediated capture. New portal injection is independently usable in
either build. The supported portal cannot supply the continuous passive typed
stream required to replace EVDEV detection. The prior Linux-only audit,
obsolete-platform cleanup and actual parent-commit benchmarks remain documented
in [the earlier audit](../audit/AUDIT.md).

Verified protocol capabilities and primary specifications are linked in the
[API evidence](README.md#repository-audit-and-api-evidence). Live KDE properties
advertised RemoteDesktop v2 with keyboard, GlobalShortcuts v2 and InputCapture v2:
[doctor JSON](raw/doctor-kde.json), [introspection](raw/portal-introspection.txt).
These properties are not evidence of granted access or global text capture.

## Implemented features and security results

* Text, keys, shortcuts, delays, balanced key-down/up and bounded nested repeats;
  strict action/shortcut validation, sanitized diagnostics and redacted Debug.
* A worker thread, one pending-job queue, backpressure, deterministic execution,
  cooperative cancellation/deadlines and best-effort reverse release of owned keys.
* Keyboard-only RemoteDesktop CreateSession/SelectDevices/Start and documented
  NotifyKeyboardKeysym calls; response subscription precedes method calls;
  session-close/revocation detection, cancellation and bounded RPC cleanup.
* Dedicated XTest connection with full-plan text preflight, focused-XID,
  layout/lock and pressed-key snapshot checks. No global keymap remapping or
  release-all-physical-modifiers operation.
* `automation doctor/check/run`, capability-aware failure, private overlap lock,
  worker-recursion guard held throughout a job, schemas and example documents.

No root/input-group grants, device/socket permission changes, background service,
passive capture, clipboard read or implicit shell execution was added. Explicit
copy/paste shortcuts can naturally affect application clipboard behavior. Portal
follow-focus mode requires acknowledgement because focus and concurrent physical
typing cannot be attested. A new worker in a different runtime can still race the
startup scan; keep other configurations stopped. No claim of atomic desktop
input isolation or guaranteed key release after connection loss/SIGKILL is made.

The lockfile adds one workspace package and no new third-party package versions;
the optional runtime reuses already locked libraries. The current cached Linux
security scan still returns **exit 1, 17 advisory entries**:
[status](raw/security-check.json), [scan](raw/cargo-audit-linux.json).
This is a failing release gate. The database was not refreshed (`--no-fetch`);
these are advisory matches, not demonstrated exploits. See the earlier audit for
the selected-build scope analysis. Dependency migrations remain separate work.

## Executed verification

| Check | Passed | Failed | Evidence |
|---|---:|---:|---|
| Release workspace, X11 + Modulo + Rustls | 252 | 0 | [log](raw/test-x11-final.log) |
| Release workspace, Wayland + Modulo + Rustls | 245 | 0 | [log](raw/test-wayland-final.log) |
| Three normally ignored IPC tests, explicitly run in private TMPDIR | 3 | 0 | [log](raw/opt-in-espanso_ipc.log) |
| Normally ignored GitHub package download test | 1 | 0 | [log](raw/opt-in-espanso_package.log) |
| Private native Qt/Xvfb automation scenarios | 22 | 0 | [JSON](raw/x11-automation.json), [log](raw/x11-automation.log) |
| JSON schemas, valid fixtures and invalid cases | 9 | 0 | [JSON](raw/schema-tests.json) |
| Existing CLI error scenarios | 7 | 0 | [JSON](raw/cli-errors.json) |
| Existing native ASan/UBSan regressions | 4 | 0 | [log](raw/native-memory.log) |
| Existing daemon supervision/reload/parent-death scenarios | 2 | 0 | [JSON](raw/daemon.json) |
| Baseline/current expansion operations, private X11 | 64 | 0 | [worker JSON](raw/worker-comparison.json) |
| Baseline/current worker startup/normal exit cycles | 14 | 0 | [worker JSON](raw/worker-comparison.json) |

Counts are separate checks, not a sum of unique tests. Normal workspace runs
report four ignored tests each; all four were separately executed successfully.
The X11/Wayland count difference comes from conditional native tests. Zero-test
doctest targets add no passes. Opt-in test commands/exit codes are recorded in
[opt-in-tests.json](raw/opt-in-tests.json).

The 18 new-crate tests cover parsing/budgets, Unicode/model redaction, queue
backpressure, deterministic ordering, cancellation/timeout/error cleanup and a
private D-Bus server's authorization, denial, revocation, early Response signals
and deadlines. Three new config tests cover action loading, invalid/mixed/regex
rejection and sanitized errors. One CLI unit test covers local-display identity.
These explain the 22-test increase over the preceding audit's 230/223 totals.

Native GUI tests verify text, uppercase Shift, Tab, Ctrl+A, Backspace, repetition,
named workflows, an unchanged private clipboard, backend/portal selection guards, unmapped Unicode rejection
before any input, SIGINT, timeout, focus/layout changes, target closure, simulated
external key state, ownership-limited release, worker/overlap guards, FIFO
rejection and unsafe/symlink lock rejection. Xvfb's XTEST keyboard is initialized
in the fixture before jobs: first fake input otherwise installs a real new map,
which the backend correctly treats as context loss. No real hardware typing or
personal desktop input was generated.

Builds succeed for release X11/Rustls, Wayland/Rustls and default features with
native OpenSSL TLS: [X11](raw/build-x11-final.log),
[Wayland](raw/build-wayland-final.log), [default](raw/build-default-final.log).
Strict workspace/all-target Clippy succeeds for both explicit feature sets:
[X11](raw/clippy-x11-final.log), [Wayland](raw/clippy-wayland-final.log).
Rustfmt succeeds: [log](raw/fmt-final.log). Existing native signedness warnings
and the `nom 6.1.2` future-compatibility warning remain; they are not counted as
clean native diagnostics. The earlier full-native-format failure remains known.

Early failures are not counted as final passes: initial Zbus API assumptions were
corrected against locked 5.9.0; mock property spelling was corrected to lowercase
`version`; initial strict-Clippy findings were fixed. GUI pilots caught an
overbroad cross-display worker guard and Xvfb device initialization; both were
investigated. XKB shared-event-code handling now distinguishes mapping from state
subtypes. Initial/trial logs remain under raw/; only the named final logs/JSON
feed the following results. Security scan failure remains unresolved.

**NOT RUN:** real KDE permission dialog and input injection, native Qt/GTK/browser/
Electron/terminal Wayland matrix, GNOME, wlroots, actual compositor restart and
keyboard hotplug, physical simultaneous typing and a complete layout matrix.
Mock portal tests do not satisfy those desktop tests. Existing clipboard restore,
Forms and active-app detection were not comprehensively GUI-tested in this phase.

## Performance environment and method

CachyOS x86_64, Linux 7.3.0-4-cachyos, Intel i3-1115G4 (2 cores/4 threads),
Rust/Cargo 1.95.0, optimized release profile, Modulo and Rustls. X11 GUI observer:
Qt 6.12.0 on private Xvfb. Exact compiler/library/desktop versions, timestamps,
sizes and binary SHA-256 values: [environment.json](raw/environment.json).
Hardware details are also in [the earlier environment](../audit/raw/environment.json).

Comparators use the same machine and equivalent release features:

* `parent`: pristine previous Git commit `0cadaead`, preserved binary.
* `before`: preceding audited working tree (3.0.0-dev.1), preserved before the
  automation work; [hash](raw/baseline-binary.sha256). This is not a Git release.
* `after`: final automation implementation. Its hash is checked again after the
  default-feature/build experiments, which restore the measured Rustls binary.

No compiles ran during runtime samples. Desktop processes were left running;
CPU governor, scheduling and caches were not changed. These are **warm-cache**
measurements, not cold-cache startup. CLI workloads use three warmups, 61 samples
per binary and randomized binary order. GUI automation uses three warmups and
31 samples per text length. Worker startup/shutdown uses seven sequential cycles
per binary; expansion uses one warmup and 31 timed operations per binary. The
worker p95 with seven samples is effectively its maximum, not a robust tail
estimate. Raw data preserves ranges and standard deviations.

## Runtime observations

CLI median / p95, milliseconds:

| Workload | Parent commit | Before automation | After automation |
|---|---:|---:|---:|
| `--version`, full process lifetime | 20.645 / 26.813 | 20.794 / 27.046 | 20.426 / 27.862 |
| `--help`, full process lifetime | 19.871 / 21.643 | 19.974 / 22.962 | 20.239 / 23.012 |
| Load/list 1000 text matches | 22.861 / 27.219 | 22.815 / 27.400 | 22.994 / 28.141 |

[CLI raw samples, GNU time RSS/I/O observations and sizes](raw/cli-comparison.json).
CLI list peak RSS medians: 40,692 / 40,452 / 40,488 KiB respectively.

| Worker metric | Before | After |
|---|---:|---:|
| IPC-ready startup median; range (ms) | 31.514; 21.120–40.033 | 31.543; 29.586–40.067 |
| Shutdown median; maximum (ms) | 3.223; 3.242 | 3.204; 3.426 |
| Visible text-expansion median / p95 (ms) | 2.172 / 2.276 | 2.163 / 2.246 |
| Idle RSS median (KiB) | 37,496 | 37,252 |
| Peak sampled RSS (KiB) | 38,748 | 38,232 |
| Idle CPU median; maximum (%) | 0; 0 | 0; 0 |
| CPU during paced expansion workload (%) | 0.293 | 0.293 |
| Worker processes / threads / FDs | 1 / 5 / 11 | 1 / 5 / 11 |
| 10,000-toggle burst, one trial (ms) | 97.567 | 64.251 |
| RSS throughout 10-second paced toggles (KiB) | 38,748 | 38,232 |
| Executable bytes | 22,365,736 | 24,171,616 |

[Worker raw observations](raw/worker-comparison.json). Startup is IPC binding,
not full engine readiness. Both variants processed the 10,000-toggle paced load
and returned all sampled FDs/threads/RSS to a stable plateau. This short test does
not exclude long-term leaks or allocation churn. Idle CPU has 100 Hz tick
resolution over two-second intervals: one tick yields roughly 0.5% of one core.
Character I/O, block I/O, peaks and resource snapshots remain in the raw file;
buffered/cached counters are not a claim of zero disk work.

## New automation measurements

| Isolated workload | Samples | Median | p95 |
|---|---:|---:|---:|
| Rolling recognition, entire 10-character trigger, 1000 patterns | 10,000 | 2.182 µs | 2.283 µs |
| Automation runner submit → first press, no-op observer backend | 10,000 | 0.706 µs | 1.200 µs |
| 10-character native text, internal execution | 31 | 0.318 ms | 0.493 ms |
| 10-character native text, visible including CLI | 31 | 21.729 ms | 22.922 ms |
| 1000-character native text, internal execution | 31 | 32.474 ms | 50.004 ms |
| 1000-character native text, visible including CLI | 31 | 102.602 ms | 115.698 ms |

[Matcher samples](raw/matcher-latency.json),
[runner samples](raw/dispatch-latency.json), [GUI samples](raw/x11-automation.json).
The microbenchmarks warm up 100 iterations; they exclude native capture,
rendering and compositor work. Runner dispatch is not the existing expansion
engine's complete dispatch path. GUI observation includes fixture document
creation, process startup, application processing and approximately 1 ms polling;
it is not hardware input-to-photon latency. All 68 GUI text runs (warmups included)
matched the expected field text without observed loss/duplication. The feature
has no equivalent pre-feature automation API, so no automation speedup is claimed.

## Optimization assessment and tradeoffs

No new runtime speedup is established. Existing expansion medians differ by
0.009 ms, within observed variation. CLI list median is about 0.8% higher with
overlapping distributions. Worker startup differs by 0.029 ms in the final run;
[trial 1](raw/worker-comparison-trial-1.json) and
[trial 2](raw/worker-comparison-trial-2.json) varied in opposing directions.
Sequential seven-cycle startup comparisons are statistically inconclusive. The
single toggle burst is faster here, but was slower in trial 2: no reliable
throughput change is established. These observations must not be reported as
proven improvement or proof that no regression is possible.

Executable growth is definite: **+1,805,880 bytes (+8.07%)** versus the pre-feature
tree, the cost of the new runtime/backend/config/CLI code. Idle memory differences
are too small to infer a resource improvement. No allocation-frequency profile,
long-duration leak study or real Wayland latency measurement was executed.

Maintainability benefits are a bounded typed API and separation from the working
expansion pipeline. The portal proxy is reused per job and no extra idle worker
thread/service is introduced. There are no added fixed injection sleeps; delays
are explicit actions or the user-selected start delay. X11 safety checks and
native input calls remain synchronous. Measured action processing and GUI work
must be profiled separately before sacrificing checks for throughput.

The 1000-character run's internal median corresponds to about 30,794 characters
per second. This is a rate derived from the measured batch duration, not a
sustained throughput or compositor presentation guarantee.

## Build duration and reproducibility checks

After runtime benchmarks, the default-feature release build succeeded in
8.939 s using cached dependencies. The measured Rustls build was then restored.
Five unchanged builds had median **0.152 s**, range 0.148–0.152 s. Three
source-touch/main.rs rebuilds had median **9.454 s**, range 9.140–9.545 s.
Source contents were unchanged and original timestamps were restored. Release
incremental IR is disabled, so the latter is cached dependency recompilation/
linking, not incremental-IR timing. See [commands/durations/exit codes](raw/build-verification.json).

The baseline parent build experiments remain in the
[earlier build report](../audit/BENCHMARKS.md#build-and-isolated-middleware-improvements).
They are not a new simultaneous pre-feature build comparison. No clean full
build, cold-cache runtime or cross-host reproducible-build test was performed.
All four runtime binary hashes still match their pre-benchmark recorded values
after the final build experiments: [verification](raw/final-verification.json).

## Semantic version, compatibility and final status

Current **3.0.0-dev.1**; recommended stable **3.0.0**, retaining the earlier
Linux-only major-release decision from 2.4.1. No downgrade to 2.4.0 or release
publication is performed. [CHANGELOG](../../CHANGELOG.md) and root README describe
the implemented scope and migration. [Compatibility matrix](README.md#security-and-compatibility)
distinguishes existing device-based expansion, tested X11 automation and
unverified compositor-dependent portal automation.

Automated verification passes for the tested builds. Production acceptance is
**incomplete**: passive native Wayland triggers, GlobalShortcuts registration,
libei/EIS, virtual-keyboard backends, compositor focus/physical-input guarantees
and desktop/restart validation remain unsupported or unexecuted. The dependency
security gate still fails. Existing X11 behavior is covered by automated/native
tests, not by certification of every Linux distribution or application.
