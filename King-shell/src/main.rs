use std::env;
use std::io::{self, Write};
use std::fs;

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
            "ls" => command_ls(args),
            "cat" => command_cat(args),
            "mkdir" => command_mkdir(args),
            "exit" => break,
            _ => println!("Command '{}' not found", command),
        }
    }
}


fn command_ls(args: &[&str]) {
    let mut show_hidden = false;
    let mut classify = false;
    let mut target_path = ".";

    for &arg in args {
        if arg.starts_with('-') {
            if arg == "-" {
                eprintln!("ls: invalid option '-'");
                return;
            }

            for flag in arg[1..].chars() {
                match flag {
                    'a' => show_hidden = true,
                    'F' => classify = true,
                    _ => {
                        eprintln!("ls: invalid option -- '{}'", flag);
                        return;
                    }
                }
            }
        } else {
            target_path = arg;
        }
    }

    let entries = match fs::read_dir(target_path) {
        Ok(entries) => entries,
        Err(error) => {
            eprintln!("ls: {}: {}", target_path, error);
            return;
        }
    };

    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                eprintln!("ls: {}", error);
                continue;
            }
        };

        let file_name = entry.file_name();
        let mut name = file_name.to_string_lossy().to_string();

        if !show_hidden && name.starts_with('.') {
            continue;
        }

        if classify {
            if let Ok(file_type) = entry.file_type() {
                if file_type.is_dir() {
                    name.push('/');
                } else if file_type.is_symlink() {
                    name.push('@');
                }
            }
        }

        println!("{}", name);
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

fn command_cat(args: &[&str]) {
    if args.is_empty() {
        eprintln!("cat: missing file operand");
        return;
    }

    for &file_path in args {
        match fs::read_to_string(file_path) {
            Ok(content) => print!("{}", content),
            Err(error) => eprintln!("cat: {}: {}", file_path, error),
        }
    }
}

fn command_mkdir(args: &[&str]) {
    if args.is_empty() {
        eprintln!("mkdir: missing operand");
        return;
    }

    for &dir_path in args {
        if let Err(error) = fs::create_dir(dir_path) {
            eprintln!("mkdir: {}: {}", dir_path, error);
        }
    }
}