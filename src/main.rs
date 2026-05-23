use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::env;
use std::fs;

const DB_PATH: &str = "todos.json";

enum Command {
    Add(String),
    List,
    Delete(u32),
    Complete(u32),
}

#[derive(Serialize, Deserialize)]
struct Todo {
    id: u32,
    text: String,
    completed: bool,
}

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

fn parse_command(args: &[String]) -> Result<Command> {
    match args.get(1).map(|s| s.as_str()) {
        Some("add") => Ok(Command::Add(args[2..].join(" "))),
        Some("list") => Ok(Command::List),
        Some("delete") => {
            let id = args
                .get(2)
                .ok_or_else(|| anyhow::anyhow!("Missing ID for delete"))?
                .parse::<u32>()
                .map_err(|_| anyhow::anyhow!("Invalid ID for delete"))?;
            Ok(Command::Delete(id))
        }
        Some("complete") => {
            let id = args
                .get(2)
                .ok_or_else(|| anyhow::anyhow!("Missing ID for complete"))?
                .parse::<u32>()
                .map_err(|_| anyhow::anyhow!("Invalid ID for complete"))?;
            Ok(Command::Complete(id))
        }
        Some(cmd) => anyhow::bail!("Unknown command: {}", cmd),
        None => anyhow::bail!("Missing command!"),
    }
}

fn handle_add(text: String) -> Result<()> {
    if text.is_empty() {
        println!("Please provide a todo item");
        return Ok(());
    }

    let mut todos = load_todos()?;
    let id = todos.iter().map(|t| t.id).max().unwrap_or(0) + 1;
    println!("Added todo #{}: {}", id, text);
    todos.push(Todo {
        id,
        text,
        completed: false,
    });
    save_todos(&todos)?;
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

fn handle_delete(id: u32) -> Result<()> {
    let mut todos = load_todos()?;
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

fn handle_complete(id: u32) -> Result<()> {
    let mut todos = load_todos()?;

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
    match fs::read_to_string(DB_PATH) {
        Ok(content) => serde_json::from_str(&content)
            .map_err(|e| anyhow::anyhow!("Failed to parse todos.json: {}", e)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(vec![]),
        Err(e) => Err(anyhow::anyhow!("Failed to read todos.json: {}", e)),
    }
}

fn save_todos(todos: &[Todo]) -> Result<()> {
    let content = serde_json::to_string_pretty(todos)?;
    fs::write(DB_PATH, content)?;
    Ok(())
}
