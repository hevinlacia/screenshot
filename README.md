# Pinshot

Pinshot is a fast local screenshot utility for CachyOS / Linux desktops, inspired by PixPin-style workflows: capture, pin images on screen, annotate, mosaic sensitive areas, run local OCR, and start screen recordings.

This MVP is designed for performance and long-term portability:

- Native Rust CLI and egui window, no Electron runtime.
- KDE-first capture backend via `spectacle`, with `grim` fallback for Wayland fullscreen capture.
- Always-on-top pin window: toolbar `Pin: on/off` toggle; on KDE Wayland it is driven through KWin's `keepAbove` window property (winit window level is a no-op on Wayland).
- Annotation tools: pen, rectangle, arrow, highlight, mosaic, undo, save.
- Local OCR through `tesseract`; no network service required.
- Recording command backed by KDE Spectacle today, with a clean module boundary for a future PipeWire/ffmpeg backend.

## Quick Start

```bash
cd ~/Developer/tools/pinshot
cargo run -- --help
cargo run -- capture --mode region --copy
cargo run -- capture --mode region --pin
cargo run -- capture --mode region --ocr --ocr-lang eng+chi_sim --ocr-copy
cargo run -- pin ~/Pictures/Pinshot/<image>.png --annotate
cargo run -- ocr ~/Pictures/Pinshot/<image>.png --lang eng+chi_sim --copy
cargo run -- record --mode region
```

For a release binary:

```bash
cargo build --release
./target/release/pinshot --help
```

Install into `~/.local/bin` and create desktop entries:

```bash
./scripts/install-local.sh
```

## System Dependencies

Recommended on CachyOS KDE:

```bash
sudo pacman -S spectacle tesseract tesseract-data-eng tesseract-data-chi_sim wl-clipboard
```

Optional fallback for Wayland fullscreen capture:

```bash
sudo pacman -S grim
```

## Commands

```text
pinshot capture [--mode region|fullscreen|current|active-window|window-under-cursor]
                [--output <png>] [--copy] [--pin] [--edit] [--pointer]
                [--ocr] [--ocr-lang eng+chi_sim] [--ocr-copy]

pinshot pin <image> [--opacity 0.85] [--annotate]

pinshot edit <image> [--output <png>]

pinshot ocr <image> [--lang eng+chi_sim] [--copy] [--json]

pinshot record [--mode region|screen|window] [--output <video>]
```

- `docs/roadmap.md`: implemented scope and next milestones.

## Current Scope

Implemented:

- Region/fullscreen/current/window capture through Spectacle.
- Fullscreen fallback capture through `grim` when Spectacle is unavailable.
- Image clipboard copy.
- Capture-to-OCR and OCR-to-clipboard workflow.
- Pin window with zoom, opacity, drag-to-move, keep-on-top toggle, open, close, and OCR copy.
- Annotation editor with pen/rect/arrow/highlight/mosaic/undo/save.
- Local Tesseract OCR.
- Recording launcher through Spectacle.
- Local install script and desktop entries.

Planned next:

- Native screenshot overlay instead of delegating region selection to Spectacle.
- PipeWire + ffmpeg recording backend with GIF export.
- Long screenshot workflow for scrollable apps/pages.
- Global shortcuts and tray integration.
- Richer annotation tools: text labels, sequence numbers, blur strength, callouts.

## Validation

```bash
cargo fmt --check
cargo check
cargo test
cargo clippy --all-targets --all-features -- -D warnings
```
