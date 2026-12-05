# Wayland-only text expansion — 3.0.0-dev.3

This change removes the keyboard automation experiment and makes Linux Wayland
the only application backend. The previous implementation is preserved in Git
commit `0991c1f1` and historical reports under `docs/audit/` and `docs/wayland/`.

## Removed

* `espanso-automation`, its worker/queue/model, RemoteDesktop and XTest injectors,
  `automation` CLI, action schema, example workflows and automation-only tests.
* Espanso's X11 detector, layout reader, injector/xdotool vendor, clipboard/xclip
  implementation, active-window reader and native compilation/link directives.
* X11-only application patches, the now-empty patch wrapper, backend options,
  alternative build/release jobs and obsolete X11 test/benchmark harnesses.
* The `wayland` Cargo feature: Wayland dependencies are unconditional, including
  builds with `--no-default-features`. Remove that flag from custom build commands.
* macOS login-shell/PATH probing and watcher wiring, Windows cmd/PowerShell/WSL
  launch paths, Windows path/newline branches and unused platform command wrappers.
* The unused bundled wxWidgets 3.1.5 archive/macOS patch and Windows manifest.
* The entire GUI: the `espanso-modulo` crate (wxWidgets Forms, Search bar,
  welcome/wizard, troubleshooter and text viewer), the `modulo` Cargo feature
  and hidden `espanso modulo` subcommand, `espanso cmd search`, the GUI-only
  `espanso-kvs` preferences store and the `#acfg#`/`#detect#`/`#log#` viewers.
  `form`/`choice` variables are no longer rendered, `search_trigger` and
  `search_shortcut` are ignored (ALT+SPACE is no longer grabbed), matches sharing
  a trigger expand the first match, and config errors are reported in the log.
* Inactive macOS/X11 configuration fields and IDE build tasks. Old unknown config
  fields retain the parser's normal ignored-field behavior; they cannot select
  an X11 backend. Old `actions` are explicitly rejected instead of ignored.

The removed X11 vendor included the previously repaired libxdo memory bugs; that
implementation and its sanitizer fixtures are now retired together. Historical
test results are not counted as tests of the current backend.

## Retained deliberately

* EVDEV detection, uinput text injection, physical-key state tracking and the
  existing EVDEV hotkey filter. The old comment claiming all EVDEV hotkeys were
  unimplemented was stale; the actual filter is retained. This is separate from
  the removed arbitrary action/workflow engine.
* libxkbcommon, XKB keysyms and Wayland/Smithay modifier/layout handling. XKB is
  also used by native Wayland; its presence is not an X11 backend.
* `wl-copy`/`wl-paste`, clipboard preservation, plain/regex matches, dynamic
  variables, Linux shell/script extensions and native Linux `pwsh`.
* Application title/class filters used by compositor integrations and XWayland
  applications inside Wayland. Those applications do not require maintaining an
  X11 desktop build. Availability still depends on compositor helpers.
* Foreign `filter_os` values, so imported configurations for other systems remain
  excluded on Linux. They do not enable those platforms.

## Dependencies and build behavior

The Windows-only `dunce` path normalization wrapper was removed in favor of
`std::fs::canonicalize`; the cached 1.0.1 implementation delegates directly to
that function on Linux. Unix path handling now uses `Path::is_absolute` instead
of a Windows-drive regular expression; a real-filesystem regression covers a
drive-shaped Linux filename. No third-party versions were upgraded. The automation workspace package was
removed, as were unused direct edges from detector/injector to app-info, from
app-info to package management, and the injector's unused test dependency.
Empty native build scripts were removed from clipboard/app-info/UI; unused
`cc` build dependencies were removed from clipboard and app-info. EVDEV build scripts no longer contain an x86_64
library search path, preserving supported Linux cross-build possibilities.

Both the Rustls and default-TLS **selected Linux dependency graphs** contain zero
Windows/macOS-only packages. Off-platform packages may remain in `Cargo.lock`
because upstream libraries declare target-specific dependencies. Cargo resolves
the lockfile across targets/features; deleting these entries manually would not
remove a Linux dependency and would make the lockfile inconsistent. See the
[Cargo resolver documentation](https://doc.rust-lang.org/cargo/reference/resolver.html)
and [target-filtered dependency trees](https://doc.rust-lang.org/cargo/commands/cargo-tree.html).
Exact graph/package changes are in [dependency-changes.json](wayland-only/raw/dependency-changes.json).

Worker/daemon/launcher startup requires a declared Wayland session or Wayland
socket environment. An explicit X11 session is rejected, even with an inherited
Wayland display variable. Inspection commands such as `match list` still work
headlessly. This is a session check, not an authorization or device-permission
grant. Existing device access requirements remain unchanged; no input group,
socket permissions or new privileged service is configured by source builds.

Removed action configuration is discarded without retaining its text, converted
to a typed configuration error and reported even by CLI commands without a
logger. Ordinary malformed-match diagnostics retain their previous nonfatal
behavior. User configuration is not rewritten automatically.

## Verification

Commands, final results and environment are recorded under
[wayland-only/raw/](wayland-only/raw/). The root [README](../README.md) contains
current build instructions. CI now builds/tests only the Wayland backend; IDE,
Deb/AppImage/RPM helpers and the development container follow that same choice.
Release/container packaging is syntax-checked, not a claim of executed artifact
builds or ARM desktop certification.

The contract harness never launches a worker in a valid graphical session: its
startup tests deliberately use rejected X11/headless environments. It checks
that automation is absent, X11 backends/features are absent, regular match forms
load, and old action configurations fail without echoing their contents. This
does not simulate physical keyboard capture or inject into the user's desktop.

| Executed check | Result |
|---|---|
| Release workspace, Modulo/Rustls | **228 passed, 0 failed**; 4 normally ignored |
| Normally ignored IPC and package-download tests, explicitly run | **4 passed** |
| Wayland-only/session/migration contracts | **14 passed** |
| Existing CLI error cases | **7 passed** |
| Strict workspace/all-target Clippy, Modulo/Rustls | Passed |
| Rustfmt, source whitespace, Python syntax | Passed |
| Release builds: default TLS, Rustls/Modulo, Rustls without Modulo | Passed |
| CI YAML, schemas and packaging shell syntax | Passed |
| Cached RustSec Linux scan | **Failed: 17 advisory entries**, unchanged release risk |

Raw [workspace output](wayland-only/raw/test-final.log),
[contract results](wayland-only/raw/contracts.json),
[build variants](wayland-only/raw/build-variants.json),
[verification](wayland-only/raw/verification.json) and
[security status](wayland-only/raw/security-status.json).
The no-Modulo build retains feature-dependent unused-code warnings; native GUI
signedness and the `nom` future-compatibility warning remain. The strict Clippy
result applies to the documented Modulo/Rustls feature set.

Early compilation/lint failures from removing fields were fixed, and retained
in the raw logs. The first CLI fixture used JSON surrogate escapes in a YAML
file; the harness now writes Unicode literally. The migration harness also
exposed that nonfatal config errors were invisible to CLI commands without a
logger; removed actions now produce a typed fatal error with a sanitized
message. Other malformed YAML retains its existing exit behavior.

### Warm CLI comparison

Same CachyOS x86_64 host, release profile, Modulo/Rustls, three warmups and 61
randomly interleaved runs per command/binary. The baseline is the preserved
installed 3.0.0-dev.1 Wayland binary; the new binary is 3.0.0-dev.2. No compilation
ran during runtime samples. OS caches and the user's ordinary desktop processes
were left unchanged. These are process-lifetime measurements, not cold-cache
startup or expansion/input-to-photon latency.

| Command, milliseconds median / p95 | Before | After |
|---|---:|---:|
| `--version` | 19.159 / 21.272 | 19.235 / 21.259 |
| `--help` | 19.567 / 23.555 | 19.462 / 21.405 |
| Load/list 1000 text matches | 22.245 / 24.043 | 22.193 / 23.985 |

The small CLI differences overlap observed variation; **no significant runtime
speedup is established**. CLI list peak RSS medians were 40,164 → 39,236 KiB,
which is a short-lived process observation, not an idle-worker memory claim.
Executable size fell **25,055,496 → 23,235,760 bytes**, a measured reduction of
**1,819,736 bytes (7.26%)**. Source removal, smaller CLI/config handling and the
removed automation runtime are not isolated independent causes.

[Raw samples/resource counters](wayland-only/raw/cli-benchmark.json),
[environment/compiler versions/binary hashes](wayland-only/raw/environment.json).
To reproduce after building the new binary:

```sh
python3 scripts/benchmark_linux.py --binary before=target/audit/espanso-before-wayland-only --binary after=target/audit/wayland/release/espanso --output /tmp/wayland-cli.json --runs 61
```

The baseline copy is local; rebuild commit `0991c1f1` with
`--no-default-features --features wayland,modulo,vendored-tls` in an isolated
checkout when the preserved binary is unavailable. Do not pass `wayland` when
building the current revision.

The executable's [direct ELF dependencies](wayland-only/raw/elf-dynamic.txt)
contain no Xlib/XTest/XCB dependency. [ldd](wayland-only/raw/ldd.txt) still lists
those libraries transitively through the installed GTK/wxWidgets stack. This is
intentional and distinct from retaining Espanso's removed X11 backend.

## Limitations

Wayland text expansion still uses EVDEV/uinput device access; this change does
not solve unprivileged passive global capture through compositor APIs. Layout
and active-application discovery remain compositor-dependent. Backspace undo
remains disabled on Wayland. Native desktop input, clipboard restoration and
Forms/Search across the full KDE/GNOME/wlroots/app matrix are not certified by
headless unit/CLI tests. Existing RustSec advisories and native GUI signedness
warnings remain open; see the raw security scan and previous audit.

Version 3.0.0-dev.2 is an unreleased development version. The next stable major
remains 3.0.0; removing standalone X11 and the experimental action API is breaking
relative to the preceding development snapshot. No remote release is published.
