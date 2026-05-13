use std::env;
use std::fs;
use std::io::{self, Write};
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(unix)]
use std::os::unix::fs::{MetadataExt, PermissionsExt};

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
            "cp" => command_cp(args),
            "mv" => command_mv(args),
            "rm" => command_rm(args),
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


fn command_cp(args: &[&str]) {
    if args.len() < 2 {
        eprintln!("cp: missing file operand");
        return;
    }
    
    if args.len() > 2 {
        eprintln!("cp: too many arguments");
        return;
    }
    
    let source = args[0];
    let destination = args[1];
    
    if let Err(error) = fs::copy(source, destination) {
        eprintln!("cp: cannot copy '{}' to '{}': {}", source, destination, error);
    }
}


fn command_mv(args: &[&str]) {
    if args.len() < 2 {
        eprintln!("mv: missing file operand");
        return;
    }
    
    if args.len() > 2 {
        eprintln!("mv: too many arguments");
        return;
    }
    
    let source = args[0];
    let destination = args[1];
    
    if let Err(error) = fs::rename(source, destination) {
        eprintln!("mv: cannot move '{}' to '{}': {}", source, destination, error);
    }
}



fn command_rm(args: &[&str]) {
    if args.is_empty() {
        eprintln!("rm: missing operand");
        return;
    }
    
    let mut recursive = false;
    let mut targets: Vec<&str> = Vec::new();
    
    for &arg in args {
        if arg.starts_with('-') {
            if arg == "-" {
                eprintln!("rm: invalid option '-'");
                return;
            }
            
            for flag in arg[1..].chars() {
                match flag {
                    'r' => recursive = true,
                    _ => {
                        eprintln!("rm: invalid option -- '{}'", flag);
                        return;
                    }
                }
            }
        } else {
            targets.push(arg);
        }
    }
    
    if targets.is_empty() {
        eprintln!("rm: missing operand");
        return;
    }
    
    for target in targets {
        let metadata = match fs::metadata(target) {
            Ok(metadata) => metadata,
            Err(error) => {
                eprintln!("rm: cannot remove '{}': {}", target, error);
                continue;
            }
        };

        if metadata.is_dir() {
            if recursive {
                if let Err(error) = fs::remove_dir_all(target) {
                    eprintln!("rm: cannot remove '{}': {}", target, error);
                }
            } else {
                eprintln!("rm: cannot remove '{}': Is a directory", target);
            }
        } else if let Err(error) = fs::remove_file(target) {
            eprintln!("rm: cannot remove '{}': {}", target, error);
        }
    }
}
fn command_ls(args: &[&str]) {
    let mut show_hidden = false;
    let mut classify = false;
    let mut long_format = false;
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
                    'l' => long_format = true,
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

    let mut files = Vec::new();

    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                eprintln!("ls: {}", error);
                continue;
            }
        };

        let file_name = entry.file_name();
        let name = file_name.to_string_lossy().to_string();

        if !show_hidden && name.starts_with('.') {
            continue;
        }

        files.push(entry);
    }

    files.sort_by_key(|entry| entry.file_name());

    for entry in files {
        let file_name = entry.file_name();
        let mut name = file_name.to_string_lossy().to_string();

        let metadata = match fs::symlink_metadata(entry.path()) {
            Ok(metadata) => metadata,
            Err(error) => {
                eprintln!("ls: {}: {}", name, error);
                continue;
            }
        };

        if classify {
            let file_type = metadata.file_type();

            if file_type.is_dir() {
                name.push('/');
            } else if file_type.is_symlink() {
                name.push('@');
            }
        }

        if long_format {
            print_long_format(&metadata, &name);
        } else {
            println!("{}", name);
        }
    }
}

fn print_long_format(metadata: &fs::Metadata, name: &str) {
    let permissions = format_permissions(metadata);
    let size = metadata.len();
    let modified = format_modified_time(metadata.modified().ok());

    #[cfg(unix)]
    {
        let links = metadata.nlink();
        let uid = metadata.uid();
        let gid = metadata.gid();

        println!(
            "{} {:>2} {:>5} {:>5} {:>8} {} {}",
            permissions,
            links,
            uid,
            gid,
            size,
            modified,
            name
        );
    }

    #[cfg(not(unix))]
    {
        println!(
            "{} {:>8} {} {}",
            permissions,
            size,
            modified,
            name
        );
    }
}

fn format_permissions(metadata: &fs::Metadata) -> String {
    #[cfg(unix)]
    {
        let mode = metadata.permissions().mode();
        let file_type = metadata.file_type();

        let mut permissions = String::new();

        if file_type.is_dir() {
            permissions.push('d');
        } else if file_type.is_symlink() {
            permissions.push('l');
        } else {
            permissions.push('-');
        }

        let permission_flags = [
            (0o400, 'r'),
            (0o200, 'w'),
            (0o100, 'x'),
            (0o040, 'r'),
            (0o020, 'w'),
            (0o010, 'x'),
            (0o004, 'r'),
            (0o002, 'w'),
            (0o001, 'x'),
        ];

        for (flag, character) in permission_flags {
            if mode & flag != 0 {
                permissions.push(character);
            } else {
                permissions.push('-');
            }
        }

        permissions
    }

    #[cfg(not(unix))]
    {
        if metadata.is_dir() {
            "d---------".to_string()
        } else if metadata.permissions().readonly() {
            "-r--r--r--".to_string()
        } else {
            "-rw-rw-rw-".to_string()
        }
    }
}

fn format_modified_time(time: Option<SystemTime>) -> String {
    match time {
        Some(time) => match time.duration_since(UNIX_EPOCH) {
            Ok(duration) => duration.as_secs().to_string(),
            Err(_) => "unknown".to_string(),
        },
        None => "unknown".to_string(),
    }
}