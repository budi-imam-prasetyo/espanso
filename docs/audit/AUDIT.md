# Linux-only fork audit

> Historical initial Linux-only audit. Subsequent automation/portal changes and
> current verification are in [the continuation report](../wayland/RESULTS.md).
> The pre-feature measured binary is preserved as
> `target/audit/espanso-pre-wayland-automation`; original raw observations remain unchanged.

Audit date: 2026-10-30. The requested comparison is the immediate parent
`0cadaead` against Linux-only commit `7cca600a`, plus the audited working tree.
The working tree was clean at entry. No commits, releases, service registrations,
input-device permissions, system configuration, or existing user configuration
were modified by the audit. The detached parent checkout is in
`/tmp/espanso-audit-parent`; generated binaries are under `target/audit/`.

## Scope and initial architecture

The tracked-file inventory, supporting-file inventory, platform search, Cargo
metadata, environment, and raw command outputs are in [raw/](raw/). Discovery
covered the workspace manifests, native build scripts and backends, process
lifecycle, engine pipeline, configuration and rendering, package download and
extraction, paths/locks/IPC, CI/release/packaging scripts, and documentation.
Vendored library internals were reviewed selectively, not exhaustively.
This is an engineering audit, not a proof that every unsafe/FFI path is safe.

There are 14 Rust 2021 workspace packages, down from 15 (the removed package is
`espanso-mac-utils`). Cargo builds Rust plus bundled C/C++ code through `cc`;
Modulo uses wxWidgets and C++17. No JavaScript application runtime is involved.

The launcher configures the application; the daemon supervises and restarts a
worker and watches configuration; the worker runs the engine and Unix-socket
IPC; Modulo provides GUI subprocesses. Engine stages are detection, funnel,
middleware processing, and dispatch/injection. Supporting crates provide YAML
configuration, rolling/regex matching, rendering extensions, clipboard, app
information, persistent storage, and package resolution/download/extraction.
Shell/script extensions intentionally execute user-configured programs.

X11 uses XRecord/Xlib/XTest and bundled libxdo; evdev/uinput remains a Linux
alternative. The `wayland` feature selects evdev input/injection, Wayland
clipboard utilities, and a different application-information backend. These
backends are necessary Linux abstractions, not obsolete platform shims.
TLS selection, optional Modulo, traits for testing, Linux application patches,
legacy/portable paths, and wxWidgets version guards also remain necessary.

## Comparison and safe removals

The original platform-removal commit changes 145 files, adding 71 lines and
removing 35,234, including a 25,447-line Windows JSON header. Tracked files fall
from 579 to 488 and tracked blob bytes from 78,583,954 to 75,559,185. These are
tree contents, not Git object storage or source-code-only sizes. Lockfile package
entries fall from 477 to 473; the additional cleanup reduces them to 471.
See [repository-comparison.json](raw/repository-comparison.json).

The audit additionally removes direct `named_pipe`/old `winreg` dependencies,
empty Windows `avoid-gdi` features, unbuilt Objective-C implementation files,
Windows/macOS branches in owned Modulo C++, macOS root/translocation no-ops,
and the non-Linux capabilities fallback. Linux build paths and Linux-specific
UI behavior are preserved. Third-party transitive Windows packages can remain
in Cargo.lock because dependencies support multiple targets; deleting them
manually would make the lockfile invalid.

The fork also removed Linux Nix, Snap, flake-update, and Nix-build support in
the platform-removal commit. Those removals are unrelated to eliminating
Windows/macOS. They are a Linux packaging regression if users depended on those
formats; this audit does not claim those distribution methods remain supported.

Remaining platform references include shell/script options and tests, matcher
defaults, clipboard hotkey selection, launcher/wizard data models, shared engine
secure-input event/dispatch types, an unused Linux secure-input channel/source,
schemas, legacy documentation, images, and vendored libraries. Many constant
branches are already eliminated by Rust optimization. Schema/configuration
options and shared models were not indiscriminately deleted because doing so
would alter configuration or API compatibility. Historical developer docs
still describe upstream platforms; README is the fork's support contract.
Further removal should be a separate reviewed cleanup with corresponding schema
and migration decisions, rather than a claim of runtime speedup.

## Correctness, performance, and implemented fixes

Two pre-existing libxdo memory bugs are reproduced against the parent with
AddressSanitizer: modifier-array growth passes a stack pointer to `realloc`,
and key-sequence growth allocates `sizeof(KeyCode)` per `charcodemap_t` element.
Both now use the correct allocation address/size, retain the original pointer
until reallocation succeeds, and clean up on failure. Four sanitizer cases
cover growth and forced allocation failure. These bugs were not introduced by
dropping other platforms.

Profiling the config-folder middleware found filesystem canonicalization on
unrelated events. The isolated release harness records 2,200,000 config-path
lookups before the fix. The middleware now checks event type first and uses
Linux `xdg-open`, reporting missing/failing opener errors instead of panicking.
Three regression tests cover event/source preservation without accessing the
path, missing executable/directory, and nonzero opener status. Benchmark impact
is reported separately from platform removal in [BENCHMARKS.md](BENCHMARKS.md).

Two native build scripts watched nonexistent `.c` paths instead of their `.cpp`
implementations, forcing repeat compilation on unchanged builds. They now track
the real implementation and bundled clipboard source/header directory. Repeated
no-op builds and touched-main rebuilds are measured, and touching native headers
is checked to still invalidate the relevant native build. A separate control
temporarily applies only these two tracking fixes to the parent and then
restores its tracked files. This isolates the cache fix from other audit changes.
During the cache-fix experiment, executable SHA-256 stayed unchanged. Final
runtime benchmarks were repeated after the separate configuration-error fix.

Fatal configuration-read errors now print a diagnostic and exit 2 instead of
panicking. Black-box CLI fixtures reproduce the permission panic in both
baselines and verify the fix. Isolated daemon integration checks also pass for
single-instance enforcement, config-triggered worker replacement, normal
shutdown, and worker exit after unexpected daemon death. No tested daemon worker PID
remained in /proc after the harness completed. A final read-only check of 31
recorded worker PIDs across pilots/integration runs found no remaining entries.

Formatting and fork-induced Clippy failures are corrected. CI now locks Cargo
resolution, includes IPC and Modulo tests previously excluded, uses the same
explicit features for Clippy, and runs native memory regressions on X11.
CI edits were inspected locally; hosted GitHub/ARM jobs were not executed here.

## Linux integration and remaining risks

* Actual coverage is CachyOS x86_64 GNU/Linux, X11 integration in Xvfb, and
  compilation/unit tests for the Wayland feature. Ubuntu CI targets are
  configured, not certified by this run. No ARM/musl/native compositor input
  certification is implied. Wayland hotkeys are explicitly unimplemented.
* XDG config/cache/data paths coexist with intentionally higher-priority
  portable and legacy Linux paths. Runtime sockets are stored under the cache
  directory rather than XDG_RUNTIME_DIR. Directory permissions inherit the
  user's umask; runtime ownership/symlink hardening deserves follow-up.
* Unix IPC services clients serially with byte-at-a-time reads, unbounded
  message lengths, and no read deadline. A connected idle client can block
  later clients. The ignored multi-client test can deadlock if it accepts the
  client waiting for the other client first. This behavior predates the fork.
* Unix socket filesystem entries remain after worker exit and are removed on
  the next bind. Benchmark temporary directories are removed by the harness.
  A leftover pathname is not evidence of a retained process or open FD.
* A first-start worker can wait for its welcome GUI subprocess after receiving
  an exit request. The pilot observed a 10-second timeout. Benchmarks use the
  normal `manual_restart` reason and explicitly exclude welcome interaction.
* `espanso-info/src/x11/native.cpp` has existing compiler warnings about
  uninitialized property-size handling and constness. Inspection also finds
  eager allocation of both title properties, signed-byte PID decoding, and
  incomplete error handling around `readlink`. These FFI paths need focused
  native property tests and follow-up hardening; they were not silently fixed
  without that coverage.
* Systemd service registration interpolates an executable path without complete
  systemd escaping and assumes a regex match when checking ExecStart. Paths
  containing spaces or unusual existing units need regression coverage.
  Managed services and D-Bus notification servers were not altered or tested
  against the user's active desktop.
* The existing force-stop fallback kills processes by name, and path removal
  can unlink a regular file at `/usr/local/bin/espanso`. Neither path was invoked.
  Scoped process termination and symlink validation need follow-up.
* Package ZIP extraction uses `enclosed_name` for path traversal checks, but
  extraction into a directory with pre-existing symlinks still needs review.
  HTTP status handling, download size limits, subprocess timeouts, and locale/
  non-UTF8 path error handling are incomplete. Package scripts are trusted code.
* Cargo audit reports 18 unfiltered lockfile advisory entries, 17 after
  Linux/x86_64 filtering, and 14 after also intersecting with the selected release
  dependency graph. Some refer to APIs not used by this application; see raw
  JSON and the scope analysis. They are not all proven exploitable vulnerabilities. A dependency
  migration remains a release blocker, not an optimization bundled into the
  baseline comparison.
* Cargo.lock is retained and builds use `--locked`; `stable`, native libraries,
  unpinned GitHub Actions, and unversioned packaging tool installs prevent a
  claim of hermetic/bit-for-bit reproducibility. A declared MSRV is absent.

The development version is now `3.0.0-dev.1`; the recommended next stable version
is `3.0.0`, because supported platforms and Linux packaging methods were removed.
This audit does not publish a release. See [TESTS.md](TESTS.md) for executed checks,
failures, and the limits of final verification.
