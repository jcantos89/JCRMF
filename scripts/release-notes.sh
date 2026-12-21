#!/usr/bin/env bash
# Imprime a seção do CHANGELOG.md de uma versão: scripts/release-notes.sh 0.1.1
# Falha se a versão não tiver seção (para não publicar release sem notas).
set -euo pipefail
v="${1:?uso: release-notes.sh x.y.z}"
notes=$(awk -v v="$v" '
  /^## \[/ { if (inside) exit; inside = index($0, "## [" v "]") == 1; next }
  inside' "$(dirname "$0")/../CHANGELOG.md")
if [ -z "${notes//[$'\n ']/}" ]; then
  echo "CHANGELOG.md não tem a seção ## [$v]" >&2
  exit 1
fi
printf '%s\n' "$notes"
