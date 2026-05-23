use serde::{Deserialize, Serialize};
use std::env;

enum Command {
    Add(String),
    List,
    Delete(String),
    Unknown(String),
}

#[derive(Serialize, Deserialize)]
struct Todo {
    id: u32,
    text: String,
    completed: bool,
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match parse_command(&args) {
        Command::Add(text) => handle_add(text),
        Command::List => handle_list(),
        Command::Delete(id) => handle_delete(id),
        Command::Unknown(cmd) => println!("Unknown command: {}", cmd),
    }
}

fn parse_command(args: &[String]) -> Command {
    match args.get(1).map(|s| s.as_str()) {
        Some("add") => {
            let text = args[2..].join(" ");
            Command::Add(text)
        }
        Some("list") => Command::List,
        Some("delete") => {
            let id = args.get(2).cloned().unwrap_or_default();
            Command::Delete(id)
        }
        Some(cmd) => Command::Unknown(cmd.to_string()),
        None => Command::Unknown("Missing command!".to_string()),
    }
}

fn handle_add(text: String) {
    if text.is_empty() {
        println!("Please provide a todo item");
    } else {
        println!("Adding todo: {}", text);
    }
}

fn handle_list() {
    println!("Ran List");
}

fn handle_delete(id: String) {
    println!("Deleting todo with id: {}", id);
}
