use crate::models::Todo;
use anyhow::Result;
use std::fs;

const DB_PATH: &str = "todos.json";

pub fn load_todos() -> Result<Vec<Todo>> {
    match fs::read_to_string(DB_PATH) {
        Ok(content) => serde_json::from_str(&content)
            .map_err(|e| anyhow::anyhow!("Failed to parse todos.json: {}", e)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(vec![]),
        Err(e) => Err(anyhow::anyhow!("Failed to read todos.json: {}", e)),
    }
}

pub fn save_todos(todos: &[Todo]) -> Result<()> {
    let content = serde_json::to_string_pretty(todos)?;
    fs::write(DB_PATH, content)?;
    Ok(())
}
