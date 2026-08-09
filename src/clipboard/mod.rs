use std::path::Path;

use anyhow::{Context, Result};
use arboard::{Clipboard, ImageData};
use image::ImageReader;

pub fn copy_image(path: &Path) -> Result<()> {
    let img = ImageReader::open(path)
        .with_context(|| format!("failed to open image for clipboard: {}", path.display()))?
        .decode()
        .with_context(|| format!("failed to decode image for clipboard: {}", path.display()))?
        .to_rgba8();

    let (width, height) = img.dimensions();
    let data = ImageData {
        width: width as usize,
        height: height as usize,
        bytes: std::borrow::Cow::Owned(img.into_raw()),
    };

    Clipboard::new()
        .context("failed to open clipboard")?
        .set_image(data)
        .context("failed to copy image to clipboard")
}

pub fn copy_text(text: &str) -> Result<()> {
    Clipboard::new()
        .context("failed to open clipboard")?
        .set_text(text.to_owned())
        .context("failed to copy text to clipboard")
}
