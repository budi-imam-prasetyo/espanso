# Final audit summary

| Required field | Result |
| --- | --- |
| Current version | `3.0.0-dev.1` (previously `2.4.1`) |
| Recommended next version | `3.0.0` stable, after release blockers are resolved |
| Files changed | 240 paths including 183 raw artifacts; [inventory](FILES.md) |
| Tests executed / passed | 230 X11 and 223 Wayland regular tests; all four normal ignores separately; 4 native sanitizer cases; 7 audited CLI cases; 96 text expansions, 21 worker cycles and 6 daemon scenarios across variants |
| Tests failed | 0 final functional cases; security gate fails and full existing-native style check fails, both documented; historical failures investigated in [TESTS.md](TESTS.md) |
| Benchmark results | Parent vs original Linux-only vs audited tree, same machine/settings; [full results](BENCHMARKS.md). Audited expansion median 2.173 ms; warm `--version` median 20.759 ms |
| Performance improvements | Unchanged-build median 12.408 → 0.151 s (98.78% lower); isolated middleware 291.612 → 16.421 ns/event |
| Performance regressions | None confirmed by runtime measurements; small help/list/RSS and startup differences are inconclusive. Linux Nix/Snap support loss is documented separately |
| Remaining risks | Advisory findings; native FFI/IPC/service/path issues; first-start welcome shutdown; untested configurations and profiling limits; [audit](AUDIT.md) |
| Final verification status | Executed builds and functional checks pass; advisory gate prevents a clean release recommendation. No release published, no commit pushed |

The platform-removal commit itself does not demonstrate a meaningful runtime speedup. Its observed binary is 5,704 bytes smaller; source checkout paths/code generation can contribute to this small difference. The strong performance result is the separately isolated build-cache fix, not deletion of already conditionally excluded OS code.

Raw results, full required-field values and exact file paths are in [final-summary.json](raw/final-summary.json).
