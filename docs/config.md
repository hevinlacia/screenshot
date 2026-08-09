# Configuration

Pinshot currently has no required `.env` configuration.

Runtime behavior is controlled by CLI options:

- Capture output defaults to `~/Pictures/Pinshot/`.
- Capture backend auto-selects `spectacle` first, then `grim` for fullscreen fallback.
- OCR language defaults to `eng`; pass `--lang eng+chi_sim` for mixed English/Simplified Chinese OCR.
- Pin opacity defaults to `1.0`; pass `--opacity 0.85` for translucent pin windows.

Future config candidates:

- Default capture mode.
- Default OCR language.
- Default output directory.
- Global hotkey bindings.
- Backend preference order.
