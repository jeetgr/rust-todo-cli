use std::env;

enum Command {
    Add,
    List,
    Delete,
    Unknown(String),
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.get(1) {
        Some(command) => {
            let parsed_command = parse_command(command.as_str());

            match parsed_command {
                Command::Add => handle_add(&args),
                Command::List => handle_list(),
                Command::Delete => handle_delete(),
                Command::Unknown(cmd) => println!("Unknown command: {}", cmd),
            }
        }
        None => {
            println!("Missing command!");
        }
    }
}

fn parse_command(command: &str) -> Command {
    match command {
        "add" => Command::Add,
        "list" => Command::List,
        "delete" => Command::Delete,
        _ => Command::Unknown(command.to_string()),
    }
}

fn handle_add(args: &[String]) {
    let todo_text = args[2..].join(" ");

    if todo_text.is_empty() {
        println!("Please provide a todo item");
    } else {
        println!("Adding todo: {}", todo_text);
    }
}

fn handle_list() {
    println!("Ran List");
}

fn handle_delete() {
    println!("Ran Delete");
}
