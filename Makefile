# LawCRM — atalhos de desenvolvimento e empacotamento.
# Requer: Rust (stable) e Node 22+. A CLI do Tauri vem do npm (devDependency), nada global.

.PHONY: install dev build build-linux build-windows smoke-linux test test-rust test-web check \
        version check-version icons clean

TAURI   := npx tauri
VERSION := $(shell node -p "require('./src-tauri/tauri.conf.json').version" 2>/dev/null)
APPIMAGE = src-tauri/target/release/bundle/appimage/LawCRM_$(VERSION)_amd64.AppImage

install:
	npm ci

dev: install
	$(TAURI) dev

build: install
	$(TAURI) build

# AppImage x86_64 (rode no Linux). O WebKitGTK vai dentro como biblioteca dinâmica.
build-linux: install
	$(TAURI) build --bundles appimage
	@echo "→ $(APPIMAGE)"

# Instalador NSIS (rode no Windows com MSVC + WebView2).
build-windows: install
	$(TAURI) build --bundles nsis

# Abre o AppImage num Arch Linux limpo (Docker, sem rede) e confere o encerramento limpo.
smoke-linux:
	@test -f "$(APPIMAGE)" || $(MAKE) build-linux
	scripts/smoke-appimage-arch.sh "$(APPIMAGE)" smoke-out

test: test-rust test-web

test-rust:
	cd src-tauri && cargo test

test-web:
	npm test

check: check-version
	npm run check
	cd src-tauri && cargo clippy --all-targets -- -D warnings
	cd src-tauri && cargo fmt --check

check-version:
	scripts/check-version.sh

# Muda a versão nos três arquivos: make version V=0.2.0
version:
	@test -n "$(V)" || (echo "uso: make version V=x.y.z" && exit 1)
	npm version --no-git-tag-version "$(V)"
	sed -i.bak 's/"version": "[^"]*"/"version": "$(V)"/' src-tauri/tauri.conf.json && rm src-tauri/tauri.conf.json.bak
	sed -i.bak '0,/^version = ".*"/s//version = "$(V)"/' src-tauri/Cargo.toml && rm src-tauri/Cargo.toml.bak
	cd src-tauri && (cargo update -p lawcrm --offline -q || cargo check -q)
	scripts/check-version.sh "$(V)"

icons:
	$(TAURI) icon app-icon.png -o src-tauri/icons
	rm -rf src-tauri/icons/android src-tauri/icons/ios

clean:
	rm -rf dist node_modules src-tauri/target smoke-out
