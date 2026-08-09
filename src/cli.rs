use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};

#[derive(Debug, Parser)]
#[command(name = "pinshot")]
#[command(about = "Fast local screenshot, pin-board, annotation, and OCR utility")]
#[command(version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Capture a screenshot to a file and optionally copy/open/pin it.
    Capture(CaptureArgs),
    /// Open an image as an always-on-top pin window.
    Pin(PinArgs),
    /// Run OCR on an image using local Tesseract.
    Ocr(OcrArgs),
    /// Start screen recording through the best available desktop backend.
    Record(RecordArgs),
    /// Open a lightweight annotation editor for an image.
    Edit(EditArgs),
}

#[derive(Debug, Clone, Args)]
pub struct CaptureArgs {
    /// Capture mode.
    #[arg(short, long, value_enum, default_value_t = CaptureMode::Region)]
    pub mode: CaptureMode,

    /// Output image path. Defaults to ~/Pictures/Pinshot/<timestamp>.png.
    #[arg(short, long)]
    pub output: Option<PathBuf>,

    /// Millisecond delay before capture.
    #[arg(short, long, default_value_t = 0)]
    pub delay: u64,

    /// Copy the captured image to clipboard.
    #[arg(long)]
    pub copy: bool,

    /// Open annotation editor after capture.
    #[arg(long)]
    pub edit: bool,

    /// Open captured image as an always-on-top pin.
    #[arg(long)]
    pub pin: bool,

    /// Include pointer if the selected backend supports it.
    #[arg(long)]
    pub pointer: bool,

    /// Run local OCR on the captured image.
    #[arg(long)]
    pub ocr: bool,

    /// Tesseract language for --ocr, e.g. eng, chi_sim, or eng+chi_sim.
    #[arg(long, default_value = "eng")]
    pub ocr_lang: String,

    /// Copy OCR text to clipboard when --ocr is enabled.
    #[arg(long)]
    pub ocr_copy: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum CaptureMode {
    Region,
    Fullscreen,
    Current,
    ActiveWindow,
    WindowUnderCursor,
}

#[derive(Debug, Clone, Args)]
pub struct PinArgs {
    /// Image path to pin.
    pub image: PathBuf,

    /// Initial window opacity, 0.2-1.0.
    #[arg(long, default_value_t = 1.0)]
    pub opacity: f32,

    /// Open in annotation mode.
    #[arg(long)]
    pub annotate: bool,
}

#[derive(Debug, Clone, Args)]
pub struct OcrArgs {
    /// Image path to OCR.
    pub image: PathBuf,

    /// Tesseract language, e.g. eng, chi_sim, jpn, or eng+chi_sim.
    #[arg(short, long, default_value = "eng")]
    pub lang: String,

    /// Copy OCR text to clipboard.
    #[arg(long)]
    pub copy: bool,

    /// Emit JSON output.
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Clone, Args)]
pub struct RecordArgs {
    /// Recording mode.
    #[arg(short, long, value_enum, default_value_t = RecordMode::Region)]
    pub mode: RecordMode,

    /// Output video path if the backend supports it.
    #[arg(short, long)]
    pub output: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum RecordMode {
    Region,
    Screen,
    Window,
}

#[derive(Debug, Clone, Args)]
pub struct EditArgs {
    /// Image path to annotate.
    pub image: PathBuf,

    /// Save destination. Defaults to overwriting through safe temp-file replacement.
    #[arg(short, long)]
    pub output: Option<PathBuf>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_capture_defaults() {
        let cli = Cli::try_parse_from(["pinshot", "capture"]).expect("capture should parse");
        match cli.command {
            Command::Capture(args) => {
                assert_eq!(args.mode, CaptureMode::Region);
                assert!(!args.copy);
                assert!(!args.pin);
                assert!(!args.edit);
                assert_eq!(args.delay, 0);
                assert!(!args.ocr);
                assert_eq!(args.ocr_lang, "eng");
                assert!(!args.ocr_copy);
            }
            _ => panic!("expected capture command"),
        }
    }

    #[test]
    fn parses_capture_ocr_options() {
        let cli = Cli::try_parse_from([
            "pinshot",
            "capture",
            "--ocr",
            "--ocr-lang",
            "eng+chi_sim",
            "--ocr-copy",
        ])
        .expect("capture OCR should parse");

        match cli.command {
            Command::Capture(args) => {
                assert!(args.ocr);
                assert_eq!(args.ocr_lang, "eng+chi_sim");
                assert!(args.ocr_copy);
            }
            _ => panic!("expected capture command"),
        }
    }

    #[test]
    fn parses_record_defaults() {
        let cli = Cli::try_parse_from(["pinshot", "record"]).expect("record should parse");
        match cli.command {
            Command::Record(args) => {
                assert_eq!(args.mode, RecordMode::Region);
                assert!(args.output.is_none());
            }
            _ => panic!("expected record command"),
        }
    }

    #[test]
    fn parses_ocr_json_copy() {
        let cli = Cli::try_parse_from([
            "pinshot",
            "ocr",
            "/tmp/image.png",
            "--lang",
            "eng+chi_sim",
            "--copy",
            "--json",
        ])
        .expect("ocr should parse");

        match cli.command {
            Command::Ocr(args) => {
                assert_eq!(args.image, PathBuf::from("/tmp/image.png"));
                assert_eq!(args.lang, "eng+chi_sim");
                assert!(args.copy);
                assert!(args.json);
            }
            _ => panic!("expected ocr command"),
        }
    }
}
