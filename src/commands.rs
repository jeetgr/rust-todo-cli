use crate::models::Todo;
use crate::storage::{load_todos, save_todos};
use anyhow::Result;

pub enum Command {
    Add(String),
    List,
    Delete(u32),
    Complete(u32),
}

pub fn parse_command(args: &[String]) -> Result<Command> {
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

pub fn handle_add(text: String) -> Result<()> {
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

pub fn handle_list() -> Result<()> {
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

pub fn handle_delete(id: u32) -> Result<()> {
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

pub fn handle_complete(id: u32) -> Result<()> {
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
