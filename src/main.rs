mod capture;
mod cli;
mod clipboard;
mod commands;
mod keep_above;
mod ocr;
mod record;
mod ui;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Command};

fn main() -> Result<()> {
    env_logger::init();

    let cli = Cli::parse();
    match cli.command {
        Command::Capture(args) => commands::capture(args),
        Command::Pin(args) => commands::pin(args),
        Command::Ocr(args) => commands::ocr(args),
        Command::Record(args) => commands::record(args),
        Command::Edit(args) => commands::edit(args),
    }
}
