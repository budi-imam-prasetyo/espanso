#!/usr/bin/env sh

echo "Activating feature 'espanso_wayland'"

# Devcontainer install scripts always run as root, therefore we don't need to use "sudo".
apt update -y
apt install -y --no-install-recommends libxkbcommon-dev libdbus-1-dev libwxgtk3.*-dev wl-clipboard
