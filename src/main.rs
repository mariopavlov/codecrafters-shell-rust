#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    // Uncomment this block to pass the first stage

    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        // Wait for user input
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        let command = input.trim().to_string();
        if !is_valid(&command) {
            println!("{}: command not found", command);
        }
    }
}

fn is_valid(command: &str) -> bool {
    // println!("[DEBUG] Checking Command: {}", command);

    return false;
}
