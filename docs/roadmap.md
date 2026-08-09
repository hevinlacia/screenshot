# Roadmap

Pinshot is intentionally built as a native Linux app first, with pluggable backends. This roadmap tracks the gap from the current MVP to a full PixPin-like workflow.

## Implemented MVP

- Screenshot capture through KDE Spectacle.
- Fullscreen fallback through `grim`.
- Capture-to-pin and capture-to-editor workflows.
- Always-on-top pin window where supported.
- Annotation: pen, rectangle, arrow, highlight, mosaic.
- Save annotated image through temp-file persistence.
- OCR image / OCR selected screenshot using local Tesseract.
- OCR copy in CLI and pin/editor UI.
- Recording launcher through Spectacle.
- Local install script and desktop entries.

## Next Milestone: Daily Driver

- Add KDE global shortcut setup documentation and optional helper script.
- Add tray/status item with quick actions: region capture, OCR capture, record.
- Add text annotation and numbered callouts.
- Add blur strength and mosaic block-size presets.
- Add config file for default OCR language, output directory, and capture action.

## Next Milestone: Linux-Native Backends

- Implement xdg-desktop-portal screenshot backend.
- Implement PipeWire + ffmpeg recording backend.
- Add GIF/WebM/MP4 output profiles.
- Add compositor capability detection and clearer warnings for Wayland limitations.

## Next Milestone: Long Screenshot

- Browser/app automation strategy for scroll capture.
- Stitching pipeline with overlap detection.
- Manual scroll assist mode when app automation is unavailable.

## Technology Direction

- Keep core app in Rust.
- Keep UI in egui until richer desktop shell integration demands Tauri/Qt.
- Avoid Electron for baseline performance.
- Keep external tools behind modules so they can be swapped without touching CLI contracts.
