mod commands;
mod models;
mod storage;

use anyhow::Result;
use clap::Parser;
use commands::{Cli, Command, handle_add, handle_complete, handle_delete, handle_list};

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Add { text } => handle_add(text.join(" "))?,
        Command::List => handle_list()?,
        Command::Delete { id } => handle_delete(id)?,
        Command::Complete { id } => handle_complete(id)?,
    }

    Ok(())
}
