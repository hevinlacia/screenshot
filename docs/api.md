# API / CLI Contract

Pinshot is currently a local CLI + native UI app. This document records stable command contracts.

## `capture`

```text
pinshot capture --mode <mode>
                [--output <path>]
                [--delay <ms>]
                [--copy]
                [--edit]
                [--pin]
                [--pointer]
                [--ocr]
                [--ocr-lang <tesseract-lang>]
                [--ocr-copy]
```

Modes:

- `region`
- `fullscreen`
- `current`
- `active-window`
- `window-under-cursor`

Output:

- Writes a PNG file.
- Prints the backend and output path.
- Optional side effects: copy image, run OCR, copy OCR text, open editor, open pin window.

## `pin`

```text
pinshot pin <image> [--opacity <0.2-1.0>] [--annotate]
```

Output:

- Opens an always-on-top native window where supported.
- Offers zoom, opacity, open, close, and OCR-copy controls.
- In annotation mode, Save writes `<stem>-annotated.png` next to the source image.

Annotation tools:

- `Pen`
- `Rect`
- `Arrow`
- `Highlight`
- `Mosaic`

## `edit`

```text
pinshot edit <image> [--output <path>]
```

Output:

- Opens annotation editor.
- If `--output` is omitted, Save replaces the source image via safe temp-file persistence.

## `ocr`

```text
pinshot ocr <image> [--lang <tesseract-lang>] [--copy] [--json]
```

Text output prints recognized text. JSON output:

```json
{
  "image": "/path/to/image.png",
  "lang": "eng",
  "text": "recognized text",
  "copied": false
}
```

## `record`

```text
pinshot record [--mode region|screen|window] [--output <path>]
```

Output:

- Starts the best available recording backend.
- Current backend: KDE Spectacle `--record`.
- Prints backend, pid, and output path if supplied.
