use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.get(1) {
        Some(command) => {
            println!("Here is your command \"{}\"", command);
        }
        None => {
            println!("Missing command");
        }
    }
}
