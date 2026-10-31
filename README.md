# ![Espanso Logo](images/espanso-dark.png#gh-dark-mode-only) ![Espanso Logo](images/espanso-light.png#gh-light-mode-only)

> *A Linux-only Text Expander written in Rust*

![GitHub release (latest by date)](https://img.shields.io/github/v/release/espanso/espanso)
![Maintenance](https://img.shields.io/badge/Maintained-yes-green.svg)
![Language](https://img.shields.io/badge/language-rust-orange)
[![inspect.software](https://raw.githubusercontent.com/inspect-software/badges/main/v1/e/espanso/espanso.svg)](https://inspect.software/software/espanso/espanso)
![License](https://img.shields.io/github/license/espanso/espanso)

![Platforms](https://img.shields.io/badge/platforms-Linux-blue)

[![Ask DeepWiki](https://deepwiki.com/badge.svg)](https://deepwiki.com/espanso/espanso)

|         Example: 2019          |              Example: 2025              |
| :----------------------------: | :-------------------------------------: |
| ![example](images/example.gif) | ![example2025](images/example-2025.gif) |

## Linux fork support and development

This fork targets Linux only. Windows and macOS support was removed in
`7cca600a`; the next stable release is planned as **3.0.0**, with development
version **3.0.0-dev.1**, because removing supported platforms is a breaking change.
The upstream links below describe the original project and may include platforms
this fork does not support.

Choose the build matching your session (`echo "$XDG_SESSION_TYPE"`). X11 and
Wayland are separate compile-time backends; an X11 build does not become a native
Wayland build under XWayland. Wayland remains experimental and requires access to
input devices and `/dev/uinput`, `wl-copy`/`wl-paste`, and compositor-specific app
information support. Global hotkeys are not implemented by the evdev backend.
The Linux UI has no system tray implementation. Forms and Search require Modulo.
Systemd is optional for unmanaged execution and required for managed services.

Build requirements: Rust/Cargo (tested with 1.95.0), a C/C++17 toolchain,
libxkbcommon, and wxWidgets with `wx-config` for Modulo. X11 additionally needs
Xlib, XCB, and XTest development libraries. Notifications require a D-Bus session
and a notification service; Rust's Zbus backend does not link libdbus. Default TLS
uses OpenSSL; the commands below select the existing Rustls feature, historically
named `vendored-tls`. These names do not imply a bundled OpenSSL build.

```sh
# X11, including Forms and Search
cargo build --locked --release -p espanso --no-default-features --features modulo,vendored-tls
# Wayland: use a separate output directory to keep both binaries
cargo build --locked --release -p espanso --no-default-features --features modulo,vendored-tls,wayland --target-dir target/wayland
# Unit and IPC tests, including the Modulo parser
cargo test --locked --workspace --no-default-features --features espanso/modulo,espanso/vendored-tls
# Add espanso/wayland to test the Wayland build
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets --no-default-features --features espanso/modulo,espanso/vendored-tls -- -D warnings
bash scripts/test_xdo_memory.sh
```

The audit ran on CachyOS x86_64 GNU/Linux with X11 integration tested in Xvfb.
Ubuntu X11/Wayland and Ubuntu ARM64 are configured in CI; this audit does not
certify those distributions, native Wayland input, ARM64, musl, or every desktop
environment. Config/runtime/package paths can be isolated with
`ESPANSO_CONFIG_DIR`, `ESPANSO_RUNTIME_DIR`, and `ESPANSO_PACKAGE_DIR`.
Existing portable and legacy Linux configuration paths remain supported.

See the [audit](docs/audit/AUDIT.md), [test report](docs/audit/TESTS.md), and
[reproducible benchmark instructions and results](docs/audit/BENCHMARKS.md).
Dependency advisories and known runtime limitations remain open; see the audit
before treating this development version as release-ready.

### Explicit keyboard automation and Wayland portals

The development build adds `espanso automation doctor`, `check`, and `run` with
validated text, key, shortcut, delay, balanced key-down/up and bounded repeat
actions. Named `actions` matches are invoked explicitly with `run --trigger`;
typing their trigger does not execute them. Existing expansion matches keep
using the existing workers.

On Wayland, automation uses the RemoteDesktop portal's keyboard permission
dialog and requires `--follow-focus`, acknowledging that the portal cannot
verify the target window or concurrent physical input. It does not provide
passive global text capture. On X11, a dedicated XTest connection checks focus,
layout and pressed-key snapshots. Overlapping jobs and potentially observing
expansion workers are rejected. No input-device permissions are granted.

```sh
espanso automation doctor
espanso automation check --file docs/wayland/examples/workflow.yml
# Stop expansion workers, review the workflow, then authorize in the desktop dialog:
espanso automation run --file docs/wayland/examples/workflow.yml --backend portal --follow-focus --start-delay 3000
```

See [setup, syntax, capability matrix and security limitations](docs/wayland/README.md)
and [test/benchmark evidence](docs/wayland/RESULTS.md). This does not replace
legacy EVDEV Wayland expansion or certify all requested desktop integrations.

## Quick Links

* [espanso website](https://espanso.org)
* [espanso hub](https://hub.espanso.org/)

### What is a Text Expander?

A *text expander* is a program that detects when you type
a specific **keyword** and replaces it with **something else**.
This is useful in many ways:

* **Save a lot of typing**, expanding common sentences
* Create **system-wide** code snippets
* Execute **custom scripts**
* Use **emojis** like a pro
* System-wide 'autocorrect' specific to you

## Key Features

* Linux desktop support with separate X11 and experimental Wayland builds
* Privacy-first (100% local, no tracking)
* Works with almost **any program**
* **Emoji** support 😄
* **Image** support
* Includes a powerful **Search Bar** 🔎
* **Date** expansion support
* **Custom scripts** support
* **Shell commands** support
* **App-specific** configurations
* Support [Forms](https://espanso.org/docs/matches/forms/)
* Expandable with **packages**
* Built-in **package manager** for [espanso hub](https://hub.espanso.org/)
* File based configuration
* Support Regex triggers
* Experimental Wayland support
* Written in Rust (Fast, Reliable)

## Community & Support
* 💬 [espanso Discord Server](https://discord.gg/DFcCNDg7bB)
* 📖 [official documentation](https://espanso.org/docs/)
* 💬 [official Subreddit](https://www.reddit.com/r/espanso/)
* 🐛 [Report Issues](https://github.com/espanso/espanso/issues)
* 💡 [Feature Requests](https://github.com/espanso/espanso/discussions)

## Quick Start Examples

You can create additional files to organize your matches any way you want.<br />
Make sure to adhere to proper YAML spacing.
```yaml
matches:
  - trigger: ":hello"
    replace: "Hi There!"
  - triggers: [":test1", ":test2"]
    replace: "These both expand to the same thing"
```
## Team Members and Contributors

### Team

[Federico Terzi](https://github.com/federico-terzi) (Creator of espanso)<br />
Rest of team in Alphabetical Order<br />
[Archigos](https://github.com/Archigos) (Maintainer)<br />
[Auca](https://github.com/AucaCoyan) (Lead Maintainer)<br />
[n8henrie](https://github.com/n8henrie)<br />
[smeech](https://github.com/smeech)<br />

You can also see the up to date list of Team Members [here](https://github.com/orgs/espanso/people)

### Contributors

So many people have helped the project along the way. Thank you all!

[![Image](https://contrib.rocks/image?repo=espanso/espanso)](https://github.com/espanso/espanso/graphs/contributors)

## Donations

espanso is a free, open-source software project created by [Federico Terzi](https://github.com/federico-terzi) and now maintained by a small team.<br />
If you liked the project and would like to support further development,
please consider  making a small donation, it really helps :)

### Current Options

| PayPal | Coming Soon |
| :----: | :---------: |
| [![Donate with PayPal](images/donate.gif)](https://www.paypal.com/cgi-bin/webscr?cmd=_s-xclick&hosted_button_id=FHNLR5DRS267E&source=url) | |

## Remarks

* Thanks to [libxdo](https://github.com/jordansissel/xdotool) and [xclip](https://github.com/astrand/xclip), used to implement the Linux port.
* Thanks to [libxkbcommon](https://xkbcommon.org/) and [wl-clipboard](https://github.com/bugaevc/wl-clipboard), used to implement the Wayland port.
* Thanks to [wxWidgets](https://www.wxwidgets.org/) for providing a powerful cross-platform GUI library.

## License

espanso was created by [Federico Terzi](http://federicoterzi.com)
and is licensed under the [GPL-3.0 license](/LICENSE).
