# Changelog

## 3.0.0-dev.3 — unreleased

* Remove the entire GUI to make Espanso fully headless: the `espanso-modulo`
  crate (wxWidgets Forms, Search bar, welcome/wizard, troubleshooter and text
  viewer), the `modulo` Cargo feature, the hidden `espanso modulo` subcommand,
  `espanso cmd search`, the GUI-only `espanso-kvs` preferences store and the
  `#acfg#`/`#detect#`/`#log#` viewer matches. No GUI toolkit is needed to build.
* `form`/`choice` variables are no longer rendered; `search_trigger` and
  `search_shortcut` are ignored (ALT+SPACE is no longer grabbed); matches sharing
  a trigger expand the first match; config errors are reported in the log and a
  fatal error at startup makes the daemon exit.

## 3.0.0-dev.2 — unreleased

* Target Linux Wayland exclusively, including builds without default features.
  Remove the standalone X11 detector, injector, clipboard/app-info backends,
  native libraries, X11 workarounds and related build/CI/release configurations.
* Remove explicit keyboard automation: action runtime, portal/XTest injectors,
  CLI, schema, example workflows and associated tests. Reject old `actions`
  configurations with a migration diagnostic without echoing their contents.
* Preserve EVDEV/uinput text expansion, libxkbcommon, wl-clipboard, dynamic
  variables, Linux shell/script extensions, and wxWidgets/GTK Forms/Search.
* Remove remaining macOS PATH probing, Windows cmd/WSL shell support, Windows
  path/line-ending branches, unused platform wrappers and macOS watcher wiring.
  Remove the unused bundled wxWidgets archive/macOS patch and Windows manifest;
  retain the system Linux wxWidgets toolkit.
  Keep native Linux `pwsh` and OS filters for imported package compatibility.
* Replace platform feature selection with unconditional Wayland dependencies.
  Drop X11-only settings and the inactive X11 patch wrapper. Keep toolkit-level
  transitive X11 dependencies required by the installed Linux GUI libraries.
* Reject X11/headless worker startup before opening input devices. CLI inspection
  remains usable without a graphical session. Add targeted migration/session tests.
* See [verification and dependency analysis](docs/WAYLAND_ONLY.md). Older entries
  below describe historical revisions; automation and X11 support were removed.

## 3.0.0-dev.1 — 2026-10-30

Development prerelease; recommended next stable version: **3.0.0**.
Previous application version: **2.4.1**. Dropping supported operating systems
requires a major release under Semantic Versioning; this is not a published
stable release.

### Breaking changes

* This fork supports Linux only. Windows and macOS backends, packaging, and CI
  were removed in `7cca600a`.
* That commit also removed Linux Nix and Snap packaging; those formats are not
  maintained by this fork.
* Remove obsolete direct Windows dependencies, `avoid-gdi` Cargo features,
  unbuilt Objective-C sources, and non-Linux native GUI branches.

### Fixes

* Correct two pre-existing libxdo array reallocation bugs: an invalid pointer
  passed to `realloc` and an undersized key-sequence allocation. Handle failed
  reallocations with cleanup; add AddressSanitizer/UBSan regression cases.
* Resolve/canonicalize the config directory only for folder-opening events.
  Report unavailable/failing `xdg-open` without crashing the engine.
* Report fatal configuration-read errors, including permission denial, with a
  diagnostic and exit code 2 instead of panicking; add isolated CLI regressions.
* Fix formatting and Clippy failures exposed by platform removal, and correct
  a native build include path pointing at header files rather than a directory.
* Correct native-source tracking in two build scripts that watched nonexistent
  `.c` paths, avoiding recompilation on unchanged X11 builds while retaining
  header-change invalidation.
* Remove a five-minute unconditional sleep from the opt-in GitHub download test;
  the test remains opt-in because it requires external network access.
* Include IPC/Modulo tests in Linux CI, lock dependency resolution, align
  Clippy features with production builds, and add native memory regressions.

### Verification and benchmarks

* Compare immediate parent `0cadaead`, original Linux-only `7cca600a`, and the
  audited working tree using equivalent release settings.
* Add reproducible CLI, isolated X11 worker, real text-expansion, and config
  middleware benchmarks with machine-readable observations and environment data.
* The middleware initially performed 2,200,000 unnecessary config-path lookups
  in the measured workload; the fix removes them. This is a separate change
  from dropping platforms, not a claimed platform-removal speedup.
* See [benchmark results](docs/audit/BENCHMARKS.md),
  [executed checks and limitations](docs/audit/TESTS.md), and
  [remaining security/compatibility risks](docs/audit/AUDIT.md).

### Explicit automation and portal integration (unreleased continuation)

* Add a validated keyboard action model and an asynchronous bounded runner with
  cancellation, cooperative timeouts, reverse key cleanup and CLI overlap locks.
* Add keyboard-only RemoteDesktop portal authorization and D-Bus keysym injection,
  bounded requests and session-close detection. No EIS connection, privileged
  device fallback or global typed-input capture is introduced.
* Add a dedicated X11 XTest backend with preflight, focus/layout/key-state checks
  and cleanup limited to owned injected keys. Unmapped text fails before input.
* Add `automation doctor/check/run`, standalone documents and explicit named
  action matches. Automatic typed-trigger execution, variables and regex action
  matches are unsupported. Existing text-expansion behavior remains separate.
* Require explicit portal follow-focus acknowledgement; refuse execution while
  a worker may observe injected events. Do not change running workers or their
  permissions. Distinguish different known local X servers for isolated use.
* Add private D-Bus contract tests, config/runtime regression coverage, JSON
  schemas, a private Qt/Xvfb native keyboard harness and a rolling matcher
  benchmark. Document actual executed results and remaining desktop tests in
  [the Wayland report](docs/wayland/RESULTS.md).
* Keep version 3.0.0-dev.1 and the next stable recommendation 3.0.0; no release or
  production-readiness claim is made by this development change.
