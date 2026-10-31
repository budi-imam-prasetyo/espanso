# Linux benchmark: previous commit, Linux-only commit, audited tree

> Historical initial Linux-only audit. Subsequent automation/portal changes and
> current verification are in [the continuation report](../wayland/RESULTS.md).
> The pre-feature measured binary is preserved as
> `target/audit/espanso-pre-wayland-automation`; original raw observations remain unchanged.

## Reproduction and controls

The baseline is the immediate previous commit `0cadaead`, not an unrelated
upstream release. `7cca600a` is the original Linux-only commit. The third variant
is the audited working tree (`3.0.0-dev.1`). All runtime comparisons use optimized
Cargo release builds with `modulo,vendored-tls`, without default features, on
the same host. No LTO, stripping, custom RUSTFLAGS, CPU affinity, global cache
eviction, privilege changes, or profiler installation was added.

Environment and exact versions are in [environment.json](raw/environment.json).
The machine is a CachyOS x86_64 laptop with an Intel i3-1115G4 (2 cores / 4
hardware threads), 11 GiB usable RAM as reported by `free`, kernel `7.3.0-4-cachyos`, rustc/Cargo
1.95.0, and wxWidgets as recorded in that file. The desktop and other user
processes remained running. CPU frequency, thermal state, swap, scheduler noise,
and background services are uncontrolled. Do not interpret small differences as
statistically established improvements.

To rebuild a comparison from a clean checkout (choose an unused worktree path):

```sh
git worktree add --detach /tmp/espanso-audit-parent 0cadaead
git worktree add --detach /tmp/espanso-audit-linux-only 7cca600a
audit_root="$PWD"
# Run each build separately. Separate target dirs prevent artifact contamination.
(cd /tmp/espanso-audit-parent && /usr/bin/time -v cargo build --locked --release -p espanso --no-default-features --features modulo,vendored-tls --target-dir "$audit_root/target/audit/parent")
(cd /tmp/espanso-audit-linux-only && /usr/bin/time -v cargo build --locked --release -p espanso --no-default-features --features modulo,vendored-tls --target-dir "$audit_root/target/audit/original")
cargo build --locked --release -p espanso --no-default-features --features modulo,vendored-tls --target-dir target/audit/head
python3 scripts/benchmark_linux.py \
  --binary parent=target/audit/parent/release/espanso \
  --binary linux_only=target/audit/original/release/espanso \
  --binary audited=target/audit/head/release/espanso \
  --output target/audit/cli.json
```

The CLI harness verifies identical JSON results for 1,000 generated matches,
warms each command three times, then records 61 process invocations per variant
in deterministically shuffled order. Timings include process creation, dynamic
loading, the CLI operation, and process exit; they are not engine input latency.
Eleven separate GNU time runs per operation record CPU, peak RSS, block I/O, and
context switches. Data contain median, nearest-rank p95, sample standard
deviation, min/max, and every individual observation.

```sh
cc -O2 scripts/x11_expansion_probe.c -lX11 -lXtst -o target/audit/x11_expansion_probe
python3 scripts/benchmark_worker.py \
  --binary parent=target/audit/parent/release/espanso \
  --binary linux_only=target/audit/original/release/espanso \
  --binary audited=target/audit/head/release/espanso \
  --probe target/audit/x11_expansion_probe \
  --output target/audit/worker.json
```

The worker harness starts a disposable Xvfb server, uses private temporary
configuration/runtime/package directories, and launches workers directly with
`--start-reason manual_restart` to avoid interactive welcome windows. It never
connects to the user's X11/Wayland display or invokes process-name force-stop.
Startup is **time to IPC socket creation**, not full detector/GUI readiness.
Each variant has seven fresh application-state startup/shutdown cycles, with a
2 ms startup polling interval; OS caches remain warm. Shutdown timing includes
Python's process-wait polling and should not be interpreted at microsecond scale.

In the first cycle, an Xlib/XTest probe creates a real receiving window and
verifies 32 `zztest` → `expanded` text expansions, discarding one warm-up. The
31 latency samples begin after the final trigger key has been flushed and end
when all replacement text is observed by the receiving window, with 1 ms
polling. They exclude typing the preceding trigger characters and do not model
real hardware keyboards, compositor latency, clipboard mode, IMEs, browser
behavior, or native Wayland. The event buffer is ASCII-only by design.

Worker `/proc` samples record RSS, high-water RSS, CPU ticks, thread/FD counts,
and I/O counters. Idle CPU uses a two-second interval and is quantized by
`SC_CLK_TCK`; a reported zero is below the measurement resolution, not proof of
zero CPU use. Workload CPU covers the paced expansion probe, including waits.
The harness also waits for 10,000 logged toggle operations and sends another
1,000 toggles/second for ten seconds, sampling retained resources. Completion
includes logging; it is not matcher throughput. These are short retention
checks, not a long-duration leak certification.

The isolated hot-path benchmark includes the actual private middleware source
without changing the production crate's public API. Copy only the example into
baseline checkouts, then build/run it for each variant:

```sh
mkdir -p /tmp/espanso-audit-parent/espanso-engine/examples
cp espanso-engine/examples/open_config_bench.rs /tmp/espanso-audit-parent/espanso-engine/examples/
(cd /tmp/espanso-audit-parent && cargo build --locked --release -p espanso-engine --example open_config_bench --target-dir "$audit_root/target/audit/parent")
cargo build --locked --release -p espanso-engine --example open_config_bench --target-dir target/audit/head
target/audit/parent/release/examples/open_config_bench
target/audit/head/release/examples/open_config_bench
```

It warms 1,000 events, measures eleven batches of 200,000 unrelated events with
`black_box`, and counts config-path lookups. It isolates one middleware cost;
percentages from this benchmark are never advertised as whole-application
speedups. The unmodified parent and Linux-only middleware sources are identical.

## Measurement limits

True cold-cache startup was **not measured**: the page cache was not globally
flushed or manipulated on this shared workstation. Fresh runtime directories
measure cold application state with warm OS caches. Allocation frequency,
whole-worker leak profiling, perf hardware counters, and native Wayland latency
were not measured; perf/Valgrind/heaptrack were unavailable. GNU time, `/proc`,
the release microbenchmark, and the already installed compiler sanitizers were
used instead. Sanitizers validate the native test harness, not a fully
instrumented Rust daemon.

First builds have separate empty target directories, but shared registry/native
libraries and a running desktop. Some later compilation/checks overlapped the
parent build, so clean-build durations are observations rather than controlled
evidence of a platform-removal speedup. Release profiles disable Rust incremental
code generation by default. A no-op build and a touched-main-source rebuild are
reported separately, not mislabeled as cold builds or incremental-IR speedups.

The result tables below are derived from the final raw measurements.

<!-- measured-results -->
## Observed results

The final runtime run started at the timestamp in [runtime-conditions.json](raw/runtime-conditions.json), after all compilation finished. Earlier pilots and pre-final-fix observations are retained separately and are not pooled into these tables. Binary SHA-256 values are in [binaries-runtime.sha256](raw/binaries-runtime.sha256).

CLI values are median / p95 in milliseconds, 61 invocations each:

| Operation | Parent `0cadaead` | Linux-only `7cca600a` | Audited tree |
| --- | ---: | ---: | ---: |
| `--version` process lifetime | 20.771 / 22.170 | 20.884 / 23.318 | 20.759 / 22.184 |
| `--help` process lifetime | 20.881 / 22.816 | 20.780 / 22.828 | 20.972 / 22.508 |
| Load/list 1,000 matches | 23.692 / 25.276 | 23.779 / 25.707 | 23.824 / 25.469 |

Worker observations (warm OS cache, fresh application directories):

| Metric | Parent | Linux-only | Audited |
| --- | ---: | ---: | ---: |
| IPC-ready startup median / range (ms) | 31.708 / 19.047–41.291 | 33.627 / 25.229–33.768 | 31.551 / 29.428–33.698 |
| Shutdown median (ms) | 3.224 | 3.229 | 3.240 |
| Expansion median / p95 (ms, 31 samples) | 2.184 / 2.345 | 2.171 / 2.232 | 2.173 / 2.228 |
| Idle RSS median (KiB) | 36824 | 36804 | 36852 |
| Peak sampled worker RSS (KiB) | 38312 | 38388 | 38120 |
| Idle CPU observed (%; quantized) | 0.0 | 0.0 | 0.0 |
| CPU during paced expansion workload (%) | 0.293 | 0.293 | 0.293 |
| Worker processes / threads / FDs | 1 / 5 / 11 | 1 / 5 / 11 | 1 / 5 / 11 |
| 10,000-toggle burst completion (ms; one trial) | 110.428 | 116.751 | 63.731 |
| RSS at start → end of 10-second paced toggle load (KiB) | 38312 → 38312 | 38388 → 38388 | 38120 → 38120 |
| Executable size (bytes) | 22,374,960 | 22,369,256 | 22,365,736 |
| CLI list peak RSS median (KiB; GNU time) | 39904 | 40200 | 40060 |

All 96 text expansions and all 21 normal worker shutdowns succeeded. The seven-cycle startup/shutdown p95 values are present in raw data but are effectively maxima with this small sample. Latency dispersion is reported in raw standard deviations; parent startup varies substantially. No sustained FD/thread/RSS increase was observed after warm-up in the ten-second load. This does not exclude long-term leaks or allocation churn.

The three paced expansion runs had identical observed `/proc` deltas of 12,936 bytes read and 54,884 bytes written at the character-I/O level; see the raw counters for exact values. Read/write block-byte deltas were zero at sample time, with warm page caches and buffered logging. This does **not** mean there was no disk traffic or no filesystem work: these counters do not count canonicalization syscalls, and deferred writes may occur later.

The installed Hyperfine independently measured `--version` with 61 runs per binary and three warm-ups: [raw output](raw/hyperfine-version.log), [JSON](raw/hyperfine-version.json). It also shows overlapping distributions, rather than a compelling startup improvement.

## Build and isolated middleware improvements

| Measurement | Parent | Audited | Samples |
| --- | ---: | ---: | ---: |
| Unchanged release build (s) | 12.407993 (11.119360–12.945017) | 0.151206 (0.149213–0.155194) | 5 / 5 |
| Touch main.rs and rebuild (s) | 12.908769 (12.877987–12.949275) | 7.887116 (7.661283–7.961819) | 3 / 3 |

Values above are median (min–max). Unchanged-build time falls by **98.78%**; touched-main rebuild time falls by **38.90%** in these samples. The latter has only three observations per variant and is not an incremental-IR measurement. A parent checkout with **only the two build-tracking fixes** has a no-op median of **0.153263 s**, isolating this benefit from platform removal and other fixes. Parent tracked files were restored afterward. See [build-benchmark.json](raw/build-benchmark.json) and [the isolated control](raw/build-cache-control.json).

Touching `espanso-info/src/x11/native.h` and the clipboard's bundled `clip.h` still caused the appropriate native recompilation; the subsequent unchanged build returned to 0.166 s. No source contents were changed by these touch experiments. Reproduce with:

```sh
python3 scripts/benchmark_build.py --baseline /tmp/espanso-audit-parent --output target/audit/build-results
```

Initial separate-target release builds took **217.41 s** for original Linux-only HEAD and **280.01 s** for the parent (recorded by GNU time). Because background compilation overlapped the parent build, these single samples do not establish a clean-build improvement or regression. See [HEAD timing](raw/build-head.time) and [parent timing](raw/build-parent.time).

Middleware samples are nanoseconds per event, derived from timed batches of 200,000 events; seven process runs each contribute eleven batches:

| Variant | Median ns/event | p95 ns/event | Sample SD | Config-path lookups per 2.2 million events |
| --- | ---: | ---: | ---: | ---: |
| parent | 291.612 | 322.807 | 19.279 | 2,200,000 |
| audited | 16.421 | 17.746 | 0.898 | 0 |

The isolated stage costs **94.37% less** in the measured workload. The removed operation is filesystem canonicalization for unrelated events reaching this middleware. No allocation counts or whole-application speedup are inferred from it. The parent's middleware source is identical to original Linux-only HEAD; [middleware.json](raw/middleware.json) is the final uncontended run. The earlier [contended pilot](raw/middleware-contended.json) is excluded.

## Interpretation

The original Linux-only binary is smaller than the parent by 5,704 bytes (0.0255%) in these builds. Separate checkout paths were used without path remapping, so every byte of this small difference cannot be causally attributed to platform removal. The platform-removal commit removes two normal/build-graph dependency entries (`winres` and its `toml`), 303 → 301 entries including the application. Lockfile entries change 477 → 473 → 471; these are different metrics and include unused target-specific packages.

The parent → Linux-only CLI and expansion differences are small relative to noise and measurement resolution. The Linux-only worker-startup median is higher in this run, while its parent startup has a much wider range. The audited CLI help/list medians and idle RSS are also slightly higher than the parent. These are **observed differences, statistically inconclusive**, not confirmed regressions. No meaningful runtime speedup from removing already conditionally excluded platform code has been demonstrated.

The repeat-build cache fix and isolated middleware improvement are supported by direct measurements. The single toggle burst is faster in the audited run, but one trial is insufficient to advertise a stable throughput improvement. Native memory/error-handling fixes improve correctness; they are not sold as measured latency wins.
