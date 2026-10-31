#!/bin/bash

set -e

echo "Installing cargo-generate-rpm"
cargo install cargo-generate-rpm --version 0.14.0

cd espanso

echo "Building Wayland"
cargo build --locked --release -p espanso --no-default-features --features modulo,vendored-tls

echo "Building Wayland RPM package"
cargo generate-rpm -p espanso

cd ..
cp espanso/target/generate-rpm/*.rpm espanso-fedora-wayland-amd64.rpm
ls -la

echo "Copying to mounted volume"
cp espanso-fedora-* /shared
