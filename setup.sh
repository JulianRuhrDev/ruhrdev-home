#!/usr/bin/env bash
set -euo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")"
source ./tools.env
mkdir -p "$HOME" "$TMPDIR" "$ANDROID_HOME"

if ! command -v mise >/dev/null; then
  echo 'mise fehlt. Installation: https://mise.jdx.dev/getting-started.html' >&2
  exit 1
fi

mise trust mise.project.toml
mise install
mise exec -- rustup component add rustfmt

# Flutter benötigt neben der Android-CLI auch die SDK Command-line Tools.
mise exec -- android --no-metrics --sdk="$ANDROID_HOME" sdk install \
  cmdline-tools/24.0 platform-tools platforms/android-36 \
  build-tools/36.0.0 ndk/28.2.13676358
mise exec -- adb version

mise exec -- cargo fetch --locked --manifest-path ruhr-shopping-list/backend/Cargo.toml
(
  cd ruhr-shopping-list/clients/mobile
  mise exec -- flutter pub get --enforce-lockfile
)
mise exec -- uv sync --locked --project platform/ansible

if docker compose version; then
  docker compose -f platform/compose.yaml config --quiet
  docker compose -f platform/compose.local.yaml config --quiet
  docker compose -f ruhr-shopping-list/deploy/compose.yaml config --quiet
else
  echo 'Compose-Prüfung übersprungen. Installation: https://wiki.archlinux.org/title/Docker' >&2
fi

echo 'Setup abgeschlossen. Für weitere Befehle siehe README.md.'
