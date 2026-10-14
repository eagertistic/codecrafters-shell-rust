use std::env;
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

enum UserCommand {
    Builtin(BuiltinCommand),
    Unknown(String),
}

enum BuiltinCommand {
    Exit,
    Echo(String),
    Type(String),
    Print,
    Move(Box<PathBuf>),
}

use BuiltinCommand::{Echo, Exit, Move, Print, Type};
use UserCommand::{Builtin, Unknown};
fn get_command() -> String {
    let mut command = String::new();
    io::stdin().read_line(&mut command).unwrap();
    command.trim().to_string()
}
fn parse_command(command: String) -> UserCommand {
    let mut input = command.split_whitespace();

    match input.next() {
        Some("exit") => Builtin(Exit),
        Some("echo") => {
            let message = input.collect::<Vec<_>>().join(" ");
            UserCommand::Builtin(Echo(message))
        }
        Some("type") => {
            let argument = input.collect::<Vec<_>>().join(" ");
            UserCommand::Builtin(Type(argument))
        }
        Some("pwd") => Builtin(Print),
        Some("cd") => {
            let path = PathBuf::from(input.next().unwrap());
            Builtin(Move(Box::new(path)))
        }
        _ => Unknown(command),
    }
}
fn find_executable(argument: String) {
    let executable = argument.split_whitespace().next().unwrap();
    match env::var_os("PATH") {
        Some(paths) => {
            for path in env::split_paths(&paths) {
                let directory = path.join(executable);
                if directory.is_file() && check_permission(&directory) {
                    println!("{} is {}", executable, directory.display());
                    return;
                }
            }
            println!("{}: not found", executable)
        }
        None => println!("PATH is not defined in the environment."),
    }
}
// This function checks if the file has execute permissions.
fn check_permission(dir: &Path) -> bool {
    let metadata = dir.metadata().expect("metadata call failed");
    metadata.permissions().mode() & 0o111 != 0
}

// This function executes the file
fn execute(argument: String) {
    let executable = argument.split_whitespace().next().unwrap();
    match env::var_os("PATH") {
        Some(paths) => {
            for path in env::split_paths(&paths) {
                let directory = path.join(executable);
                if directory.is_file() && check_permission(&directory) {
                    let output = Command::new(executable)
                        .args(argument.split_whitespace().skip(1))
                        .output()
                        .expect("The command should start");
                    io::stdout().write_all(&output.stdout).unwrap();
                    return;
                }
            }
            println!("{}: command not found", executable)
        }
        None => println!("PATH is not defined in the environment."),
    }
}

fn move_dir(path: PathBuf) {
    let home_path = env::var_os("HOME").unwrap();
    let tilde = Path::new("~");
    if path != tilde {
        match env::set_current_dir(&path) {
            Ok(_) => {}
            Err(_) => println!("cd: {}: No such file or directory", path.display()),
        }
    } else {
        env::set_current_dir(home_path).unwrap()
    }
}
fn main() -> ExitCode {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let command = get_command();
        let parsed_command = parse_command(command);
        match parsed_command {
            Builtin(Exit) => return ExitCode::from(0),
            Builtin(Echo(command)) => {
                println!("{}", command)
            }
            Builtin(Type(argument)) => {
                let builtins = ["exit", "echo", "type", "pwd", "cd"];
                if builtins.iter().any(|builtin| *builtin == argument) {
                    println!("{} is a shell builtin", argument)
                } else {
                    find_executable(argument);
                }
            }
            Builtin(Print) => {
                if let Ok(path) = env::current_dir() {
                    println!("{}", path.display());
                } else {
                    println!("The current directory failed")
                }
            }
            Builtin(Move(dir)) => move_dir(*dir),

            Unknown(command) => {
                execute(command);
            }
        }
    }
}
