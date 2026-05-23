use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::env;
use std::fs;

const DB_PATH: &str = "todos.json";

enum Command {
    Add(String),
    List,
    Delete(String),
    Complete(String),
    Unknown(String),
}

#[derive(Serialize, Deserialize)]
struct Todo {
    id: u32,
    text: String,
    completed: bool,
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();

    match parse_command(&args) {
        Command::Add(text) => handle_add(text)?,
        Command::List => handle_list()?,
        Command::Delete(id) => handle_delete(id)?,
        Command::Complete(id) => handle_complete(id)?,
        Command::Unknown(cmd) => println!("Unknown command: {}", cmd),
    }

    Ok(())
}

fn parse_command(args: &[String]) -> Command {
    match args.get(1).map(|s| s.as_str()) {
        Some("add") => Command::Add(args[2..].join(" ")),
        Some("list") => Command::List,
        Some("delete") => Command::Delete(args.get(2).cloned().unwrap_or_default()),
        Some("complete") => Command::Complete(args.get(2).cloned().unwrap_or_default()),
        Some(cmd) => Command::Unknown(cmd.to_string()),
        None => Command::Unknown("Missing command!".to_string()),
    }
}

fn handle_add(text: String) -> Result<()> {
    if text.is_empty() {
        println!("Please provide a todo item");
        return Ok(());
    }

    let mut todos = load_todos()?;
    let id = todos.iter().map(|t| t.id).max().unwrap_or(0) + 1;
    todos.push(Todo {
        id,
        text: text.clone(),
        completed: false,
    });
    save_todos(&todos)?;
    println!("Added todo #{}: {}", id, text);
    Ok(())
}

fn handle_list() -> Result<()> {
    let todos = load_todos()?;

    if todos.is_empty() {
        println!("No todos yet!");
        return Ok(());
    }

    for todo in &todos {
        let status = if todo.completed { "✓" } else { "✗" };
        println!("[{}] #{}: {}", status, todo.id, todo.text);
    }

    Ok(())
}

fn handle_delete(id: String) -> Result<()> {
    let mut todos = load_todos()?;

    let id: u32 = match id.parse() {
        Ok(n) => n,
        Err(_) => {
            println!("Invalid id: {}", id);
            return Ok(());
        }
    };

    let original_len = todos.len();
    todos.retain(|todo| todo.id != id);

    if todos.len() == original_len {
        println!("No todo found with id: {}", id);
        return Ok(());
    }

    save_todos(&todos)?;
    println!("Deleted todo #{}", id);
    Ok(())
}

fn handle_complete(id: String) -> Result<()> {
    let mut todos = load_todos()?;

    let id: u32 = match id.parse() {
        Ok(n) => n,
        Err(_) => {
            println!("Invalid id: {}", id);
            return Ok(());
        }
    };

    match todos.iter_mut().find(|t| t.id == id) {
        Some(todo) => {
            todo.completed = true;
            save_todos(&todos)?;
            println!("Completed todo #{}", id);
        }
        None => println!("No todo found with id: {}", id),
    }

    Ok(())
}

fn load_todos() -> Result<Vec<Todo>> {
    let content = fs::read_to_string(DB_PATH).unwrap_or_default();
    Ok(serde_json::from_str(&content).unwrap_or_default())
}

fn save_todos(todos: &[Todo]) -> Result<()> {
    let content = serde_json::to_string_pretty(todos)?;
    fs::write(DB_PATH, content)?;
    Ok(())
}
