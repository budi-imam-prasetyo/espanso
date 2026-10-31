# Changelog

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
