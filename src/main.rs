#[allow(unused_imports)]
use std::io::{self, Write};
use std::process;

fn main() {
    // Uncomment this block to pass the first stage

    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        // Wait for user input
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        let mut command_parts = input.trim().split_whitespace();

        let command = command_parts.next();
        let argument = command_parts.next();

        is_valid(command, argument);
    }
}

fn handle_exit(code: &str) {
    let exit_code = code.parse::<i32>().unwrap_or(0);
    process::exit(exit_code);
}

fn is_valid(command: Option<&str>, argument: Option<&str>) {
    // println!("[DEBUG] Checking Command: {}", command);

    match command {
        Some("exit") => {
            let code = argument.unwrap_or("0");
            handle_exit(code);
        }
        Some(cmd) => {
            println!("{}: command not found", cmd);
        }
        None => {
            // Empty
        }
    }
}
