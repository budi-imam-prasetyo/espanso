# Linux Wayland compilation

Use the [current build and test instructions](README.md#linux-wayland-support-and-development).
Wayland support is unconditional. X11, Windows and macOS builds are not supported;
remove the former `--features wayland` argument from build scripts.

Espanso is headless: the wxWidgets-based GUI (Forms, Search, wizard,
troubleshooter) and the `modulo` feature were removed, so no GUI toolkit is
needed to build. Drop `modulo` from any `--features` list.
See [current verification](docs/WAYLAND_ONLY.md). Historical benchmarks in
`docs/audit/` and `docs/wayland/` refer to older revisions.
