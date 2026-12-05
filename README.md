# ![Espanso Logo](images/espanso-dark.png#gh-dark-mode-only) ![Espanso Logo](images/espanso-light.png#gh-light-mode-only)

> *A Linux Wayland Text Expander written in Rust*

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

## Linux Wayland support and development

This fork supports **Linux Wayland only**. Windows, macOS and standalone X11
sessions are unsupported. The current development version is **3.0.0-dev.3**;
the next stable major remains 3.0.0. Upstream links and archived reports below
may describe older versions with different platform support.

Espanso focuses on text expansion: plain/regex matches, dynamic variables,
shell/script extensions and clipboard insertion. The build is fully headless:
the wxWidgets GUI (Forms, Search bar, welcome wizard, troubleshooter and text
viewer) has been removed. `form`/`choice` variables are no longer rendered,
`search_trigger`/`search_shortcut` are ignored, matches sharing a trigger expand
the first match, and config errors are reported in the log. The separate
keyboard automation feature, its `automation` CLI and `actions` match syntax
have been removed. Existing action matches produce a migration diagnostic;
convert them to text replacements or remove them.

Detection uses EVDEV and text injection uses uinput. These require appropriate
existing permissions for input devices and `/dev/uinput`; builds do not grant
permissions or modify user groups. This is device-based Wayland support, not a
compositor-mediated passive-input portal. Existing EVDEV hotkey filtering is retained. Backspace undo remains disabled
on Wayland. No additional input permissions are granted.
Clipboard operations require `wl-copy` and `wl-paste` (`wl-clipboard`).

Active application information depends on the compositor and available tools
(e.g. kdotool on KDE, wlrctl on supported compositors). Missing integration can
limit app-specific filters. Keyboard layout discovery is compositor-dependent;
set `keyboard_layout` explicitly if automatic detection cannot determine it.
XWayland applications inside a Wayland session can still receive expansions via
the compositor; this does not provide an X11 desktop backend.

Build requirements: Rust/Cargo (tested with 1.95.0), a C compiler and
libxkbcommon. No GUI toolkit (wxWidgets/GTK) is needed. The Linux UI has no
system tray implementation; libxkbcommon/XKB keysyms remain necessary for
Wayland keyboard layouts. Espanso has no direct Xlib/XTest/XCB/xdotool/xclip backend.
Notifications use a D-Bus session. Systemd is optional for unmanaged execution.
Default TLS uses OpenSSL; `vendored-tls` is the historical name for Rustls support.

```sh
# Wayland is unconditional; there is no --features wayland switch.
cargo build --locked --release -p espanso --no-default-features --features vendored-tls
cargo test --locked --workspace --no-default-features --features espanso/vendored-tls
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets --no-default-features --features espanso/vendored-tls -- -D warnings
python3 scripts/check_wayland_only.py --binary target/release/espanso --output /tmp/wayland-only.json
```

Config/runtime/package paths can be isolated with `ESPANSO_CONFIG_DIR`,
`ESPANSO_RUNTIME_DIR`, and `ESPANSO_PACKAGE_DIR`. Legacy configuration flags for
X11 backends and macOS Secure Input are no longer active. `apply_patch` is a
legacy setting with no built-in Wayland application patches. OS filters remain so
imported packages can exclude foreign-platform configurations; Linux-capable
shells, including optional native `pwsh`, remain supported.

See the [Wayland-only change and verification report](docs/WAYLAND_ONLY.md).
The earlier [Linux audit](docs/audit/AUDIT.md) and
[automation experiment](docs/wayland/RESULTS.md) are historical snapshots from
before this cleanup. Their old X11/automation measurements are not current
support claims. Dependency advisories remain tracked in those reports.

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

* Linux Wayland desktop support
* Privacy-first (100% local, no tracking)
* Works with almost **any program**
* **Emoji** support 😄
* **Image** support
* **Date** expansion support
* **Custom scripts** support
* **Shell commands** support
* **App-specific** configurations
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
