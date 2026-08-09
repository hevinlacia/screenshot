use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, anyhow, bail};
use chrono::Local;

use crate::cli::CaptureMode;

#[derive(Debug, Clone)]
pub struct CaptureRequest {
    pub mode: CaptureMode,
    pub output: Option<PathBuf>,
    pub delay_ms: u64,
    pub include_pointer: bool,
}

#[derive(Debug, Clone)]
pub struct CaptureResult {
    pub path: PathBuf,
    pub backend: CaptureBackend,
}

#[derive(Debug, Clone, Copy)]
pub enum CaptureBackend {
    Spectacle,
    Grim,
}

impl CaptureBackend {
    pub fn as_str(self) -> &'static str {
        match self {
            CaptureBackend::Spectacle => "spectacle",
            CaptureBackend::Grim => "grim",
        }
    }
}

pub fn capture(request: &CaptureRequest) -> Result<CaptureResult> {
    let output = request.output.clone().unwrap_or_else(default_output_path);
    ensure_parent_dir(&output)?;

    if is_command_available("spectacle") {
        capture_with_spectacle(request, &output)?;
        return Ok(CaptureResult {
            path: output,
            backend: CaptureBackend::Spectacle,
        });
    }

    if matches!(request.mode, CaptureMode::Fullscreen) && is_command_available("grim") {
        capture_with_grim(request, &output)?;
        return Ok(CaptureResult {
            path: output,
            backend: CaptureBackend::Grim,
        });
    }

    bail!(
        "No supported screenshot backend found. Install KDE Spectacle for region/window capture, or grim for Wayland fullscreen capture."
    )
}

pub fn default_output_path() -> PathBuf {
    let dir = dirs::picture_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Pinshot");
    let stamp = Local::now().format("%Y%m%d-%H%M%S-%3f");
    dir.join(format!("pinshot-{stamp}.png"))
}

fn capture_with_spectacle(request: &CaptureRequest, output: &Path) -> Result<()> {
    let mut command = Command::new("spectacle");
    command.arg("--background");
    command.arg("--nonotify");
    command.arg("--output").arg(output);

    match request.mode {
        CaptureMode::Region => {
            command.arg("--region");
        }
        CaptureMode::Fullscreen => {
            command.arg("--fullscreen");
        }
        CaptureMode::Current => {
            command.arg("--current");
        }
        CaptureMode::ActiveWindow => {
            command.arg("--activewindow");
        }
        CaptureMode::WindowUnderCursor => {
            command.arg("--windowundercursor");
        }
    }

    if request.delay_ms > 0 {
        command.arg("--delay").arg(request.delay_ms.to_string());
    }
    if request.include_pointer {
        command.arg("--pointer");
    }

    run_capture_command(command, output)
}

fn capture_with_grim(request: &CaptureRequest, output: &Path) -> Result<()> {
    let mut command = Command::new("grim");
    if request.include_pointer {
        command.arg("-c");
    }
    command.arg(output);
    run_capture_command(command, output)
}

fn run_capture_command(mut command: Command, output: &Path) -> Result<()> {
    let rendered = format!("{:?}", command);
    let output_result = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .with_context(|| format!("failed to run capture backend: {rendered}"))?;

    if !output_result.status.success() {
        let stderr = String::from_utf8_lossy(&output_result.stderr);
        let stdout = String::from_utf8_lossy(&output_result.stdout);
        bail!(
            "capture backend failed: {rendered}\nstatus: {}\nstdout: {}\nstderr: {}",
            output_result.status,
            stdout.trim(),
            stderr.trim()
        );
    }

    if !output.exists() {
        bail!(
            "capture command succeeded but output file was not created: {}",
            output.display()
        );
    }

    let metadata = output
        .metadata()
        .with_context(|| format!("failed to inspect output: {}", output.display()))?;
    if metadata.len() == 0 {
        bail!(
            "capture command created an empty output file: {}",
            output.display()
        );
    }

    Ok(())
}

fn ensure_parent_dir(path: &Path) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("failed to create output directory: {}", parent.display()))?;
    }
    Ok(())
}

fn is_command_available(name: &str) -> bool {
    Command::new("sh")
        .arg("-c")
        .arg(format!("command -v {name} >/dev/null 2>&1"))
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

pub fn open_in_desktop(path: &Path) -> Result<()> {
    if !is_command_available("xdg-open") {
        return Err(anyhow!("xdg-open is not available"));
    }
    Command::new("xdg-open")
        .arg(path)
        .spawn()
        .with_context(|| format!("failed to open image: {}", path.display()))?;
    Ok(())
}
