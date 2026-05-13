use std::env;
use std::io::{self, Write};

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut input = String::new();

        let bytes_read = io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");

        
        if bytes_read == 0 {
            println!();
            break;
        }

        let input = input.trim();

        if input.is_empty() {
            continue;
        }

        let parts: Vec<&str> = input.split_whitespace().collect();
        let command = parts[0];
        let args = &parts[1..];

        match command {
            "echo" => command_echo(args),
            "pwd" => command_pwd(),
            "cd" => command_cd(args),
            "exit" => break,
            _ => println!("Command '{}' not found", command),
        }
    }
}

fn command_echo(args: &[&str]) {
    println!("{}", args.join(" "));
}

fn command_pwd() {
    match env::current_dir() {
        Ok(path) => println!("{}", path.display()),
        Err(error) => eprintln!("pwd: {}", error),
    }
}

fn command_cd(args: &[&str]) {
    if args.is_empty() {
        eprintln!("cd: missing argument");
        return;
    }

    let path = args[0];

    if let Err(error) = env::set_current_dir(path) {
        eprintln!("cd: {}: {}", path, error);
    }
}