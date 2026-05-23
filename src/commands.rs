use crate::models::Todo;
use crate::storage::{load_todos, save_todos};
use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "todo", about = "A simple CLI todo app")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    #[command(about = "Add a new todo item")]
    Add { text: Vec<String> },
    #[command(about = "List all todos")]
    List,
    #[command(about = "Delete a todo by ID")]
    Delete { id: u32 },
    #[command(about = "Mark a todo as complete by ID")]
    Complete { id: u32 },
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
