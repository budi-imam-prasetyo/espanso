#!/usr/bin/env bash

set -Eeuf -o pipefail

log() {
  printf '%s\n' "$*" >&2
}

main() {
  log "Testing espanso..."
  pushd espanso
  cargo test \
    --workspace \
    --no-default-features \
    --features modulo,vendored-tls \
    --release

  log "Building espanso and creating AppImage"
  cargo build \
    --no-default-features \
    --features modulo,vendored-tls \
    --release
  bash ./scripts/create_app_image.sh

  popd

  find 'espanso/target/linux/AppImage/out' -maxdepth 1 -name 'Espanso-*.AppImage' -exec cp {} Espanso-Wayland.AppImage \; -quit

  ls -la

  log "Copying to mounted volume"
  find . -maxdepth 1 -name 'Espanso-Wayland*' -exec cp -t /shared {} +
}
main "$@"
