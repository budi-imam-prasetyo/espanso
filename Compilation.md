# Linux Wayland compilation

Use the [current build and test instructions](README.md#linux-wayland-support-and-development).
Wayland support is unconditional. X11, Windows and macOS builds are not supported;
remove the former `--features wayland` argument from build scripts.

Forms/Search use wxWidgets/GTK and may link X11 libraries transitively. Keep those
system toolkit dependencies; Espanso no longer builds its own X11 backends.
See [current verification](docs/WAYLAND_ONLY.md). Historical benchmarks in
`docs/audit/` and `docs/wayland/` refer to older revisions.
