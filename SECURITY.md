# Security

This fork supports Linux Wayland only. Its text-expansion worker detects keys
through EVDEV and injects text using uinput. It does not use a global Wayland
keyboard-monitoring protocol, an X11 capture backend or the removed keyboard
automation/RemoteDesktop feature.

Access to input devices and `/dev/uinput` is security-sensitive. Use only the
permissions appropriate to your installation. Source builds do not automatically
change device/socket permissions or user groups. Existing Linux packaging may
configure file capabilities; review package installation scripts before use.
Do not run the full application permanently as root.

Matching state is kept in memory, including bounded history and regex buffers;
the worker does not persist a keystroke log. Configured shell/script extensions
execute user-supplied commands as that user and must be treated as executable
configuration. Clipboard preservation may temporarily retain the previous
clipboard contents in memory. Do not share logs/configuration without reviewing
for sensitive data, especially if extension debug logging is enabled.

Dependency advisories identified in the historical audit remain unresolved;
this development fork is not security-certified. Report upstream issues using
[the upstream security policy](https://github.com/espanso/espanso/security/policy).
