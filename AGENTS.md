# AGENTS.md - pinshot

## Scope

Pinshot is a Rust-native Linux screenshot utility under `~/Developer/tools/`. It targets CachyOS/KDE first while keeping Linux desktop backends pluggable.

## Architecture Entry

- CLI entry: `src/main.rs`
- CLI args: `src/cli.rs`
- Command orchestration: `src/commands/mod.rs`
- Capture backends: `src/capture/mod.rs`
- Clipboard adapter: `src/clipboard/mod.rs`
- OCR adapter: `src/ocr/mod.rs`
- Native egui UI: `src/ui/mod.rs`
- Architecture notes: `docs/architecture.md`
- Testing notes: `docs/testing.md`

## Commands

- Dev help: `cargo run -- --help`
- Capture smoke: `cargo run -- capture --mode fullscreen --output /tmp/pinshot-smoke.png`
- Test: `cargo test`
- Lint: `cargo clippy --all-targets --all-features`
- Format: `cargo fmt`
- Build: `cargo build --release`
- Check: `just check` if `just` is installed, otherwise run `cargo fmt --check && cargo check && cargo test`

## Rules

- Keep `main.rs` thin; add behavior in feature modules.
- Prefer Rust-native implementation for performance-critical code.
- External tools (`spectacle`, `grim`, `tesseract`) are backend adapters and must remain isolated.
- Do not add Electron or heavyweight JS runtime for the desktop UI.
- For destructive file operations, use safe temp-file replacement.
- Update README/docs when adding user-visible commands or dependencies.
