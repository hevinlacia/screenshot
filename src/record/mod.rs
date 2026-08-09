use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail};

use crate::cli::RecordMode;

#[derive(Debug, Clone)]
pub struct RecordRequest {
    pub mode: RecordMode,
    pub output: Option<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct RecordResult {
    pub backend: RecordBackend,
    pub pid: u32,
    pub output: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy)]
pub enum RecordBackend {
    Spectacle,
}

impl RecordBackend {
    pub fn as_str(self) -> &'static str {
        match self {
            RecordBackend::Spectacle => "spectacle",
        }
    }
}

pub fn start_recording(request: &RecordRequest) -> Result<RecordResult> {
    if !is_command_available("spectacle") {
        bail!(
            "No supported recording backend found. Install KDE Spectacle, or add a PipeWire backend later."
        );
    }

    if let Some(output) = &request.output {
        ensure_parent_dir(output)?;
    }

    let mut command = Command::new("spectacle");
    command.arg("--record").arg(record_mode_arg(request.mode));
    if let Some(output) = &request.output {
        command.arg("--output").arg(output);
    }

    let child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("failed to launch Spectacle recording")?;

    Ok(RecordResult {
        backend: RecordBackend::Spectacle,
        pid: child.id(),
        output: request.output.clone(),
    })
}

fn record_mode_arg(mode: RecordMode) -> &'static str {
    match mode {
        RecordMode::Region => "r",
        RecordMode::Screen => "s",
        RecordMode::Window => "w",
    }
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
