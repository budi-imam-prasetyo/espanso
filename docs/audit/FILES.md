# Changed-file inventory

All changes are uncommitted. Existing files are relative to original Linux-only HEAD `7cca600a`; no original user changes were present at entry.

| Status | File |
| --- | --- |
| M | [.github/workflows/ci-arm.yml](../../.github/workflows/ci-arm.yml) |
| M | [.github/workflows/ci.yml](../../.github/workflows/ci.yml) |
| M | [.gitignore](../../.gitignore) |
| A (untracked) | [CHANGELOG.md](../../CHANGELOG.md) |
| M | [Cargo.lock](../../Cargo.lock) |
| M | [Compilation.md](../../Compilation.md) |
| M | [README.md](../../README.md) |
| M | [docs/README.md](../../docs/README.md) |
| A (untracked) | [docs/audit/AUDIT.md](../../docs/audit/AUDIT.md) |
| A (untracked) | [docs/audit/BENCHMARKS.md](../../docs/audit/BENCHMARKS.md) |
| A (untracked) | [docs/audit/FILES.md](../../docs/audit/FILES.md) |
| A (untracked) | [docs/audit/OPTIMIZATIONS.md](../../docs/audit/OPTIMIZATIONS.md) |
| A (untracked) | [docs/audit/SUMMARY.md](../../docs/audit/SUMMARY.md) |
| A (untracked) | [docs/audit/TESTS.md](../../docs/audit/TESTS.md) |
| M | [docs/src/ch03-03-linux.md](../../docs/src/ch03-03-linux.md) |
| M | [espanso-clipboard/Cargo.toml](../../espanso-clipboard/Cargo.toml) |
| M | [espanso-clipboard/build.rs](../../espanso-clipboard/build.rs) |
| M | [espanso-config/src/config/resolve.rs](../../espanso-config/src/config/resolve.rs) |
| M | [espanso-detect/src/lib.rs](../../espanso-detect/src/lib.rs) |
| A (untracked) | [espanso-engine/examples/open_config_bench.rs](../../espanso-engine/examples/open_config_bench.rs) |
| M | [espanso-engine/src/process/middleware/open_config.rs](../../espanso-engine/src/process/middleware/open_config.rs) |
| M | [espanso-info/build.rs](../../espanso-info/build.rs) |
| M | [espanso-inject/build.rs](../../espanso-inject/build.rs) |
| M | [espanso-inject/src/lib.rs](../../espanso-inject/src/lib.rs) |
| M | [espanso-inject/src/x11/xdotool/vendor/xdo.c](../../espanso-inject/src/x11/xdotool/vendor/xdo.c) |
| M | [espanso-ipc/src/lib.rs](../../espanso-ipc/src/lib.rs) |
| M | [espanso-modulo/build.rs](../../espanso-modulo/build.rs) |
| M | [espanso-modulo/src/sys/common/common.cpp](../../espanso-modulo/src/sys/common/common.cpp) |
| D | `espanso-modulo/src/sys/common/mac.h` |
| D | `espanso-modulo/src/sys/common/mac.mm` |
| M | [espanso-modulo/src/sys/form/form.cpp](../../espanso-modulo/src/sys/form/form.cpp) |
| M | [espanso-modulo/src/sys/search/search.cpp](../../espanso-modulo/src/sys/search/search.cpp) |
| D | `espanso-modulo/src/sys/search/search_mac.mm` |
| M | [espanso-modulo/src/sys/textview/textview.cpp](../../espanso-modulo/src/sys/textview/textview.cpp) |
| M | [espanso-modulo/src/sys/troubleshooting/troubleshooting.cpp](../../espanso-modulo/src/sys/troubleshooting/troubleshooting.cpp) |
| M | [espanso-modulo/src/sys/welcome/welcome.cpp](../../espanso-modulo/src/sys/welcome/welcome.cpp) |
| M | [espanso-modulo/src/sys/wizard/wizard.cpp](../../espanso-modulo/src/sys/wizard/wizard.cpp) |
| M | [espanso-package/src/provider/github.rs](../../espanso-package/src/provider/github.rs) |
| M | [espanso-ui/Cargo.toml](../../espanso-ui/Cargo.toml) |
| M | [espanso/Cargo.toml](../../espanso/Cargo.toml) |
| D | `espanso/src/capabilities/fallback.rs` |
| M | [espanso/src/capabilities/mod.rs](../../espanso/src/capabilities/mod.rs) |
| M | [espanso/src/cli/daemon/mod.rs](../../espanso/src/cli/daemon/mod.rs) |
| M | [espanso/src/cli/launcher/mod.rs](../../espanso/src/cli/launcher/mod.rs) |
| M | [espanso/src/cli/util.rs](../../espanso/src/cli/util.rs) |
| M | [espanso/src/cli/worker/mod.rs](../../espanso/src/cli/worker/mod.rs) |
| M | [espanso/src/exit_code.rs](../../espanso/src/exit_code.rs) |
| M | [espanso/src/main.rs](../../espanso/src/main.rs) |
| A (untracked) | [scripts/benchmark_build.py](../../scripts/benchmark_build.py) |
| A (untracked) | [scripts/benchmark_linux.py](../../scripts/benchmark_linux.py) |
| A (untracked) | [scripts/benchmark_worker.py](../../scripts/benchmark_worker.py) |
| A (untracked) | [scripts/check_linux_cli.py](../../scripts/check_linux_cli.py) |
| A (untracked) | [scripts/check_linux_daemon.py](../../scripts/check_linux_daemon.py) |
| M | [scripts/format_clang.sh](../../scripts/format_clang.sh) |
| A (untracked) | [scripts/test_xdo_memory.c](../../scripts/test_xdo_memory.c) |
| A (untracked) | [scripts/test_xdo_memory.sh](../../scripts/test_xdo_memory.sh) |
| A (untracked) | [scripts/x11_expansion_probe.c](../../scripts/x11_expansion_probe.c) |

There are 183 generated raw evidence files under [raw/](raw/), including command logs, measurements, metadata and checksums. The complete 240-path list is in [final-summary.json](raw/final-summary.json). The [working-tree patch](raw/working-tree.patch) includes tracked changes and new non-raw source/report files; generated raw data are retained directly in this directory. Binaries and compiler artifacts stay ignored under `target/audit/`.
