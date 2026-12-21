# LawCRM — atalhos de desenvolvimento.
# Requer: Rust (stable), Node 20+, `cargo install tauri-cli --version "^2" --locked`.

.PHONY: install dev build build-linux build-windows test test-rust test-web check icons clean

install:
	npm ci

dev: install
	cargo tauri dev

build: install
	cargo tauri build

build-linux: install
	cargo tauri build --bundles appimage

# Execute no Windows (MSVC + WebView2).
build-windows: install
	cargo tauri build --bundles nsis

test: test-rust test-web

test-rust:
	cd src-tauri && cargo test

test-web:
	npm test

check:
	npm run check
	cd src-tauri && cargo clippy --all-targets -- -D warnings
	cd src-tauri && cargo fmt --check

icons:
	cargo tauri icon app-icon.png -o src-tauri/icons
	rm -rf src-tauri/icons/android src-tauri/icons/ios

clean:
	rm -rf dist node_modules src-tauri/target
