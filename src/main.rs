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

fn main() {
    let args: Vec<String> = env::args().collect();

    match parse_command(&args) {
        Command::Add(text) => handle_add(text),
        Command::List => handle_list(),
        Command::Delete(id) => handle_delete(id),
        Command::Complete(id) => handle_complete(id),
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
        Some("complete") => {
            let id = args.get(2).cloned().unwrap_or_default();
            Command::Complete(id)
        }
        Some(cmd) => Command::Unknown(cmd.to_string()),
        None => Command::Unknown("Missing command!".to_string()),
    }
}

fn handle_add(text: String) {
    if text.is_empty() {
        println!("Please provide a todo item");
        return;
    }

    let mut todos = load_todos();
    let id = todos.len() as u32 + 1;
    todos.push(Todo {
        id,
        text: text.clone(),
        completed: false,
    });
    save_todos(&todos);
    println!("Added todo #{}: {}", id, text);
}

fn handle_list() {
    let todos = load_todos();

    if todos.is_empty() {
        println!("No todos yet!");
        return;
    }

    for todo in &todos {
        let status = if todo.completed { "✓" } else { "✗" };
        println!("[{}] #{}: {}", status, todo.id, todo.text);
    }
}

fn handle_delete(id: String) {
    let mut todos = load_todos();

    let id: u32 = match id.parse() {
        Ok(n) => n,
        Err(_) => {
            println!("Invalid id: {}", id);
            return;
        }
    };

    let original_len = todos.len();
    todos.retain(|todo| todo.id != id);

    if todos.len() == original_len {
        println!("No todo found with id: {}", id);
        return;
    }

    save_todos(&todos);
    println!("Deleted todo #{}", id);
}

fn handle_complete(id: String) {
    let mut todos = load_todos();

    let id: u32 = match id.parse() {
        Ok(n) => n,
        Err(_) => {
            println!("Invalid id: {}", id);
            return;
        }
    };

    match todos.iter_mut().find(|t| t.id == id) {
        Some(todo) => {
            todo.completed = true;
            save_todos(&todos);
            println!("Completed todo #{}", id);
        }
        None => println!("No todo found with id: {}", id),
    }
}

fn load_todos() -> Vec<Todo> {
    let content = fs::read_to_string(DB_PATH).unwrap_or_default();
    serde_json::from_str(&content).unwrap_or_default()
}

fn save_todos(todos: &[Todo]) {
    let content = serde_json::to_string_pretty(todos).expect("Failed to serialize todos");
    fs::write(DB_PATH, content).expect("Failed to write todos");
}
