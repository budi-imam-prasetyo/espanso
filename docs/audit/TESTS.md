# Test and verification report

> Historical initial Linux-only audit. Subsequent automation/portal changes and
> current verification are in [the continuation report](../wayland/RESULTS.md).
> The pre-feature measured binary is preserved as
> `target/audit/espanso-pre-wayland-automation`; original raw observations remain unchanged.

Final code is the uncommitted audited tree, application version `3.0.0-dev.1`.
Commands, durations, exit codes, and timeouts are recorded in
[final-checks.json](raw/final-checks.json),
[final-build-variants.json](raw/final-build-variants.json), and the linked logs.
Earlier attempts remain in raw data; they are not silently counted as passes.

## Executed tests

| Variant / check | Passed | Failed | Ignored in normal suite | Evidence |
| --- | ---: | ---: | ---: | --- |
| Parent `0cadaead`, release workspace | 227 | 0 | 4 | [log](raw/test-parent.log) |
| Original Linux-only `7cca600a`, release workspace | 227 | 0 | 4 | [log](raw/test-head-original.log) |
| Final X11, release workspace | 230 | 0 | 4 | [log](raw/test-complete-x11.log) |
| Final Wayland, release workspace | 223 | 0 | 4 | [log](raw/test-complete-wayland.log) |
| Three ignored IPC tests, run separately | 3 | 0 | 0 | [async](raw/test-ipc-async-verified.log), [sync](raw/test-ipc-sync-verified.log), [multiple clients](raw/test-ipc-multiple-verified.log) |
| Ignored GitHub download test, after removing its sleep | 1 | 0 | 0 | [log](raw/test-package-complete.log) |
| Native ASan/UBSan array regressions | 4 | 0 | 0 | [log](raw/native-memory-complete.log) |
| Final CLI black-box scenarios | 7 | 0 | 0 | [JSON](raw/cli-errors.json), [log](raw/cli-errors-complete.log) |
| Real X11 expansions, 32 per variant | 96 | 0 | 0 | [worker JSON](raw/worker.json) |
| Normal worker start/exit cycles, 7 per variant | 21 | 0 | 0 | [worker JSON](raw/worker.json) |
| Daemon reload/shutdown and unexpected-parent-death scenarios | 6 | 0 | 0 | [daemon JSON](raw/daemon.json) |

The daemon harness uses Xvfb and private config/runtime paths. It verifies that
a second daemon exits 1, a YAML edit replaces the worker PID, toggle commands
reach the replacement, an ExitAllProcesses request shuts down normally, and an
unexpected SIGTERM of the daemon causes its monitored worker to exit. All nine
observed initial/replacement worker PIDs were absent from /proc afterward.

The four normal-suite ignores were all exercised separately. They remain opt-in
in source because of existing IPC flakiness and an external network requirement.
X11/Wayland totals differ because X11-only detection tests are conditionally
compiled. Counts above are separate checks, not an invented aggregate number of
unique tests; core tests repeat across feature sets. Zero-test doctest targets
are present in the logs and add nothing to the pass counts.

The three new Rust regressions verify that unrelated events preserve their
source/type without fetching the config path, and that missing/failing openers
with a nonexistent config directory do not panic. Native cases exercise both
arrays past their initial capacity and force `realloc` failure for each array.
The CLI checks cover an unknown command, missing/empty trigger, missing worker
for commands and expansions, malformed match YAML, and permission-denied config.
All CLI fixtures and workers use private temporary directories.

Both historical binaries panic with exit 101 for an unreadable config. The final
binary exits 2 with a diagnostic. The comparison harness explicitly permits that
known historical panic **only for named baseline labels**; current/default checks
must not panic. Malformed match YAML remains a nonfatal diagnostic (exit 0),
preserving existing behavior. Other checked CLI exit codes match the baselines.

## Builds and static checks

* Release X11 with `modulo,vendored-tls`: successful.
* Release Wayland with `modulo,vendored-tls,wayland`: successful.
* Default-feature release (Modulo/native OpenSSL TLS): recorded in
  [final build variants](raw/final-build-variants.json); the benchmark Rustls
  binary is rebuilt afterward so `target/audit/head/release/espanso` has the
  documented benchmark feature set.
* Strict Clippy (`--workspace --all-targets -- -D warnings`) succeeds for both
  explicit X11 and Wayland feature sets:
  [X11](raw/clippy-complete-x11.log), [Wayland](raw/clippy-complete-wayland.log).
* Rustfmt and `git diff --check` succeed:
  [format](raw/fmt-complete.log), [diff](raw/diff-check-complete.log).
* New Python harnesses were syntax checked and executed; native probe C was
  compiled and executed; the sanitizer shell harness passed `bash -n` and ran.
* New C fixtures pass Clang formatting. The full existing-native-files Clang
  formatting check fails on legacy style, also failing against the parent.
  Added C lines were checked with `git clang-format --diff HEAD`; its one
  requested wrap was applied. The existing pre-commit Clang hook is disabled
  in repository configuration. No repository-wide native reformat was applied:
  [current native check](raw/clang-format-existing-final.log),
  [parent native check](raw/clang-format-parent.log).
* Native-header touch experiments force the relevant native recompilation;
  unchanged builds subsequently remain fresh. See
  [build-benchmark.json](raw/build-benchmark.json) and its linked command logs.
* The Linux/x86_64 Cargo security gate returns **exit 1**, with 17 lockfile
  advisory entries. The full unfiltered scan has 18 entries; 14 entries remain
  after intersecting Linux filtering with the selected release dependency graph.
  These are advisory matches, not 14 demonstrated exploits. This gate is an
  **open release risk**, not a passed check:
  [status](raw/security-check.json), [Linux scan](raw/cargo-audit-linux.json),
  [scope analysis](raw/advisory-scope.json).

The complete pre-commit runner, Biome, and Nushell are unavailable locally.
Applicable YAML/TOML/JSON parsing, Rust formatting, and new C formatting are
validated directly; see [final static checks](raw/final-static-checks.json).
The repo-wide TODO hook was not executed through the unavailable Nushell runner.

Clippy checks Rust; native C/C++ warnings remain, including signedness in Modulo
and property-format handling in `espanso-info`. The Wayland dependency graph
also reports a future Rust compatibility warning for `nom 6.1.2`. These warnings
are explicitly retained in logs and in the audit's remaining risks.

## Failures investigated during the audit

1. Initial Rustfmt fails in three files changed by platform removal; formatted.
   Clippy exposes an explicit-iterator loop in the rewritten build script,
   a now-derivable detection default, and a boolean-to-integer default; fixed.
   Subsequent full strict runs pass without lint suppression.
2. Parent sanitizer reproductions fail with an invalid free and a heap buffer
   overflow. Both defects are corrected. Four final growth/OOM cases pass.
3. A first worker pilot times out at shutdown while waiting for its welcome GUI.
   Later measurements explicitly use `--start-reason manual_restart`, avoiding
   interactive first-use behavior. The welcome-window behavior remains a known
   limitation, not a fixed regression.
4. An early bounded ignored-IPC run compiles for about 48 seconds, then stalls
   on the multi-client case before the 60-second limit. Each ignored test later
   passes separately, including the multi-client test on the parent. Source
   inspection confirms serial connection handling can deadlock with that test's
   client ordering. No claim of complete IPC concurrency repair is made.
5. Early bounded network-test attempts spend time compiling and/or time out.
   Inspection reveals a five-minute sleep after the download assertion. The
   sleep validates nothing and is removed; the actual GitHub test then passes
   in the final run. No network assertion was removed or replaced.
6. The first CLI error harness rejects the parent's permission panic. It then
   reproduces that behavior in original Linux-only HEAD, and the final code
   handles the error cleanly. The baseline panic is kept as explicit evidence.
7. The first native key-sequence harness used single-digit names that Xlib
   recognizes as keysyms rather than raw numeric keycodes; corrected to
   zero-padded numeric keycodes. Final tests exercise the real array growth.
8. A locked build initially rejects intentional version/dependency changes;
   the lockfile is regenerated with existing dependency versions preserved.
   An all-target offline metadata attempt lacks an uncached Android package;
   Linux-filtered locked metadata and all Linux builds succeed. No Android
   support is declared.

## Reproduction

```sh
cargo test --locked --release --workspace --no-default-features --features espanso/modulo,espanso/vendored-tls
cargo test --locked --release --workspace --no-default-features --features espanso/modulo,espanso/vendored-tls,espanso/wayland --target-dir target/wayland
bash scripts/test_xdo_memory.sh
python3 scripts/check_linux_cli.py --binary current=target/audit/head/release/espanso --output target/audit/cli-errors.json
python3 scripts/check_linux_daemon.py --binary current=target/audit/head/release/espanso --output target/audit/daemon.json
# Run each ignored filter separately with the same workspace features:
cargo test --locked --release --workspace --no-default-features --features espanso/modulo,espanso/vendored-tls tests::ipc_sync_message -- --ignored --test-threads=1
cargo test --locked --release --workspace --no-default-features --features espanso/modulo,espanso/vendored-tls test_download_github_package -- --ignored --test-threads=1
cargo audit --no-fetch --target-os linux --target-arch x86_64 --json
```

The CLI permission test must run unprivileged. The sanitizer harness requires a
C compiler with AddressSanitizer/UBSan and X11/XTest/xkbcommon development files.
The external download test requires working GitHub access. Full benchmark
reproduction, including private Xvfb integration, is in
[BENCHMARKS.md](BENCHMARKS.md).

## Unexecuted coverage and final status

No native Wayland keyboard injection, evdev/uinput permission changes, ARM64,
musl, other distributions, interactive Forms/Search GUI verification, managed
systemd lifecycle, active-desktop D-Bus notification testing, AppImage/Deb/RPM
packaging, hosted GitHub CI, long-duration leak profiling, or hermetic rebuild
certification was performed. No-Modulo feature combinations were not exercised.
Wayland unit/build checks do not substitute for native compositor testing.

**Final correctness status:** executed final builds, unit tests, CLI regressions,
native regressions, isolated X11 worker/daemon integration, Rustfmt and Clippy pass.
The legacy full-native Clang formatting check remains failing as documented.
**Release status:** conditional; the advisory gate and documented runtime/FFI/
packaging limitations remain open. No stable release was published.
