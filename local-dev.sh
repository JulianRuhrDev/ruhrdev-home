#!/usr/bin/env bash
set -euo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")"
compose=(docker compose -f platform/compose.local.yaml)

case "${*:-up}" in
up)
  "${compose[@]}" up --wait --wait-timeout 60
  echo 'PostgreSQL ist bereit. In der Setup-Shell: mise run rust:run:dev'
  ;;
down)
  "${compose[@]}" down
  ;;
*)
  echo 'Aufruf: ./local-dev.sh [up|down]' >&2
  exit 2
  ;;
esac
