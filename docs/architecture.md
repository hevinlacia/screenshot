# Architecture

Pinshot follows a small native-core architecture so performance-sensitive work stays in Rust and Linux desktop integrations remain replaceable.

## Design Goals

- **Fast local workflow**: command startup, screenshot file handling, annotation rendering, OCR orchestration, and save paths happen locally.
- **KDE/CachyOS first**: use `spectacle` for reliable region/window capture and recording on the user's current desktop.
- **Backend portability**: screenshot, recording, OCR, and clipboard are adapter modules, so future PipeWire/portal/native backends can be added without rewriting commands or UI.
- **No Electron**: the interactive window is Rust + egui/eframe for low memory overhead and GPU-accelerated drawing.

## Module Boundaries

```text
src/main.rs              thin process entry
src/cli.rs               clap argument definitions
src/commands/mod.rs      command orchestration and validation
src/capture/mod.rs       screenshot backends: spectacle, grim fallback
src/record/mod.rs        recording backend launcher: spectacle now, PipeWire later
src/clipboard/mod.rs     image/text clipboard adapter
src/ocr/mod.rs           local tesseract adapter
src/ui/mod.rs            egui pin window and annotation editor
src/keep_above.rs         keep-on-top bridge: egui WindowLevel (X11) + KWin scripting (Wayland)
scripts/install-local.sh local release install and desktop entries
```

## Capture Flow

1. `pinshot capture` builds a `CaptureRequest`.
2. `capture` chooses the best available backend.
3. KDE Spectacle is preferred because it already handles Wayland region/window selection securely.
4. The result can be copied, OCRed, pinned, or opened in the annotation editor.

## Annotation Flow

- The egui app loads the screenshot as a GPU texture for responsive display.
- User annotations are stored as vector annotations in image coordinates.
- Save rasterizes pen/rect/arrow/highlight/mosaic annotations into a PNG through a temp file and atomically persists it.
- Mosaic is implemented as block-average pixelation over the selected rectangle.

## Recording Flow

- `pinshot record` launches the best available recording backend.
- Current implementation delegates to Spectacle `--record` for KDE/Wayland compatibility.
- Future PipeWire/ffmpeg work should stay inside `src/record/` and preserve the command contract.

## Platform Notes

- Wayland intentionally restricts global screen access; robust region/window capture should use desktop portals or trusted tools.
- Always-on-top on KDE Wayland is driven through KWin's scripting DBus interface (`/Scripting`, `keepAbove` window property) because winit's window level is a no-op on Wayland. On X11 the native `_NET_WM_STATE_ABOVE` path is used. The pin toolbar exposes a `Pin: on/off` toggle backed by `src/keep_above.rs`; pin windows start pinned by default.
- OCR is intentionally local via Tesseract; cloud OCR can be added later behind an explicit opt-in adapter.

## Future Backends

- `capture/portal.rs`: xdg-desktop-portal screenshot API.
- `record/pipewire.rs`: PipeWire frame capture / ffmpeg encoder orchestration.
- `shortcuts/kglobalaccel.rs`: KDE global shortcut integration.
- `tray/ksni.rs`: StatusNotifierItem tray integration.
