mod commands;
mod models;
mod storage;

use anyhow::Result;
use commands::{Command, handle_add, handle_complete, handle_delete, handle_list, parse_command};
use std::env;

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();

    match parse_command(&args)? {
        Command::Add(text) => handle_add(text)?,
        Command::List => handle_list()?,
        Command::Delete(id) => handle_delete(id)?,
        Command::Complete(id) => handle_complete(id)?,
    }

    Ok(())
}
