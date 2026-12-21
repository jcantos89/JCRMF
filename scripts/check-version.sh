#!/usr/bin/env bash
# Confere que package.json, src-tauri/Cargo.toml e src-tauri/tauri.conf.json têm a mesma versão
# (e, se informado, que ela é igual ao argumento — usado com o nome da tag no release).
set -euo pipefail
cd "$(dirname "$0")/.."
pkg=$(node -p "require('./package.json').version")
conf=$(node -p "require('./src-tauri/tauri.conf.json').version")
cargo=$(sed -n 's/^version = "\(.*\)"/\1/p' src-tauri/Cargo.toml | head -1)
echo "package.json=$pkg  tauri.conf.json=$conf  Cargo.toml=$cargo${1:+  esperado=$1}"
[ "$pkg" = "$conf" ] && [ "$conf" = "$cargo" ] || { echo "versões diferentes" >&2; exit 1; }
[ -z "${1:-}" ] || [ "$1" = "$conf" ] || { echo "a tag não confere com a versão $conf" >&2; exit 1; }
