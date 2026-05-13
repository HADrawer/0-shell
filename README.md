# 0-Shell

0-Shell is a minimalist Unix-like shell built in Rust. It provides a simple command-line interface that reads user commands and executes basic file system operations without using external binaries like `bash`, `sh`, or `/bin/ls`.

## Features

- Displays a shell prompt
- Reads and parses user input
- Executes supported commands directly in Rust
- Handles invalid commands and errors
- Exits using `exit` or EOF

## Supported Commands

| Command | Description |
|---|---|
| `echo` | Prints text to the terminal |
| `cd` | Changes the current directory |
| `ls` | Lists files and directories |
| `pwd` | Prints the current directory |
| `cat` | Displays file contents |
| `cp` | Copies a file |
| `rm` | Removes files |
| `rm -r` | Removes directories recursively |
| `mv` | Moves or renames files |
| `mkdir` | Creates a directory |
| `exit` | Exits the shell |

## `ls` Options

| Option | Description |
|---|---|
| `-a` | Shows hidden files |
| `-F` | Adds indicators such as `/` for directories |
| `-l` | Shows long format output |

Options can be combined, such as:

```bash
ls -aF
ls -la
ls -lF
```

## How to Run

```bash
cargo run
```

Or build it first:

```bash
cargo build
```

Then run the executable:

```bash
./target/debug/zero-shell
```

On Windows:

```powershell
.\target\debug\zero-shell.exe
```

## Example Usage

```bash
$ pwd
/home/student/zero-shell

$ echo Hello
Hello

$ mkdir test

$ ls -F
Cargo.toml
src/
test/

$ rm -r test

$ something
Command 'something' not found

$ exit
```

## EOF Handling

On Linux, macOS, Git Bash, or WSL, press:

```text
Ctrl + D
```

On Windows PowerShell or CMD, press:

```text
Ctrl + Z
Enter
```

## Implementation

All commands are implemented directly using Rust standard library features such as `std::fs` and `std::env`. The shell does not run external programs or use system shells.
