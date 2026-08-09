use std::path::PathBuf;

use anyhow::{Context, Result};
use serde::Serialize;

use crate::capture::{self, CaptureRequest};
use crate::cli::{CaptureArgs, EditArgs, OcrArgs, PinArgs, RecordArgs};
use crate::record::{self as record_backend, RecordRequest};
use crate::{clipboard, ocr as local_ocr, ui};

pub fn capture(args: CaptureArgs) -> Result<()> {
    let result = capture::capture(&CaptureRequest {
        mode: args.mode,
        output: args.output,
        delay_ms: args.delay,
        include_pointer: args.pointer,
    })?;

    println!(
        "captured {} screenshot: {}",
        result.backend.as_str(),
        result.path.display()
    );

    if args.copy {
        clipboard::copy_image(&result.path)?;
        println!("copied image to clipboard");
    }

    if args.ocr || args.ocr_copy {
        let text = local_ocr::run_tesseract(&result.path, &args.ocr_lang)?;
        if args.ocr_copy {
            clipboard::copy_text(&text)?;
            eprintln!("copied OCR text to clipboard");
        }
        println!("--- OCR ({}) ---\n{}", args.ocr_lang, text);
    }

    if args.edit {
        ui::run_editor(result.path.clone(), None)?;
    } else if args.pin {
        ui::run_pin(result.path.clone(), 1.0, false)?;
    }

    Ok(())
}

pub fn pin(args: PinArgs) -> Result<()> {
    assert_image_exists(&args.image)?;
    ui::run_pin(args.image, args.opacity, args.annotate)
}

pub fn ocr(args: OcrArgs) -> Result<()> {
    assert_image_exists(&args.image)?;
    let text = local_ocr::run_tesseract(&args.image, &args.lang)?;

    if args.copy {
        clipboard::copy_text(&text)?;
    }

    if args.json {
        #[derive(Serialize)]
        struct OcrOutput<'a> {
            image: &'a str,
            lang: &'a str,
            text: &'a str,
            copied: bool,
        }
        println!(
            "{}",
            serde_json::to_string_pretty(&OcrOutput {
                image: &args.image.to_string_lossy(),
                lang: &args.lang,
                text: &text,
                copied: args.copy,
            })?
        );
    } else {
        println!("{text}");
        if args.copy {
            eprintln!("copied OCR text to clipboard");
        }
    }

    Ok(())
}

pub fn record(args: RecordArgs) -> Result<()> {
    let result = record_backend::start_recording(&RecordRequest {
        mode: args.mode,
        output: args.output,
    })?;
    println!(
        "started {} recording (pid {}){}",
        result.backend.as_str(),
        result.pid,
        result
            .output
            .as_ref()
            .map(|path| format!(": {}", path.display()))
            .unwrap_or_default()
    );
    Ok(())
}

pub fn edit(args: EditArgs) -> Result<()> {
    assert_image_exists(&args.image)?;
    ui::run_editor(args.image, args.output)
}

fn assert_image_exists(path: &PathBuf) -> Result<()> {
    if !path.exists() {
        anyhow::bail!("image does not exist: {}", path.display());
    }
    if !path.is_file() {
        anyhow::bail!("image path is not a file: {}", path.display());
    }
    image::ImageReader::open(path)
        .with_context(|| format!("failed to open image: {}", path.display()))?
        .with_guessed_format()
        .with_context(|| format!("failed to detect image format: {}", path.display()))?
        .decode()
        .with_context(|| format!("failed to decode image: {}", path.display()))?;
    Ok(())
}
