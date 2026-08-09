# Testing

## Automated Checks

Run from project root:

```bash
cargo fmt --check
cargo check
cargo test
cargo clippy --all-targets --all-features -- -D warnings
```

If `just` is installed:

```bash
just check
```

## Manual Smoke Tests

### CLI Help

```bash
cargo run -- --help
cargo run -- capture --help
cargo run -- pin --help
cargo run -- ocr --help
cargo run -- record --help
```

### Fullscreen Capture

```bash
cargo run -- capture --mode fullscreen --output /tmp/pinshot-smoke.png
file /tmp/pinshot-smoke.png
```

### Region Capture + Pin

```bash
cargo run -- capture --mode region --pin
```

Expected: KDE/Spectacle region picker appears, then a Pinshot pin window opens with the captured image.

### Region Capture + OCR

```bash
cargo run -- capture --mode region --ocr --ocr-lang eng+chi_sim --ocr-copy
```

Expected: selected region is saved, OCR text prints to stdout, and recognized text is copied to clipboard.

### Annotation

```bash
cargo run -- pin /tmp/pinshot-smoke.png --annotate
```

Expected: draw with Pen/Rect/Arrow/Highlight/Mosaic, click Save, and inspect `*-annotated.png`.

### OCR

```bash
cargo run -- ocr /tmp/pinshot-smoke.png --lang eng --json
```

Expected: JSON output with recognized text; accuracy depends on image content and installed Tesseract language data.

### Recording

```bash
cargo run -- record --mode region
```

Expected: Spectacle recording UI/backend starts. Stop behavior is controlled by Spectacle/KDE.

### Local Install

```bash
./scripts/install-local.sh
command -v pinshot
```

Expected: `~/.local/bin/pinshot` exists and desktop entries appear in the application launcher after desktop database refresh.
