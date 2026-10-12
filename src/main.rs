use std::env;
#[allow(unused_imports)]
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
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
}

fn get_command() -> String {
    let mut command = String::new();
    io::stdin().read_line(&mut command).unwrap();
    command.trim().to_string()
}
fn parse_command(command: String) -> UserCommand {
    let mut input = command.split_whitespace();

    match input.next() {
        Some("exit") => UserCommand::Builtin(BuiltinCommand::Exit),
        Some("echo") => {
            let message = input.collect::<Vec<_>>().join(" ");
            UserCommand::Builtin(BuiltinCommand::Echo(message))
        }
        Some("type") => {
            let argument = input.collect::<Vec<_>>().join(" ");
            UserCommand::Builtin(BuiltinCommand::Type(argument))
        }
        Some("pwd") => UserCommand::Builtin(BuiltinCommand::Print),
        _ => UserCommand::Unknown(command),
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
fn main() -> ExitCode {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let command = get_command();
        let parsed_command = parse_command(command);
        match parsed_command {
            UserCommand::Builtin(BuiltinCommand::Exit) => return ExitCode::from(0),
            UserCommand::Builtin(BuiltinCommand::Echo(command)) => {
                println!("{}", command)
            }
            UserCommand::Builtin(BuiltinCommand::Type(argument)) => {
                let builtins = ["exit", "echo", "type","pwd"];
                if builtins.iter().any(|builtin| *builtin == argument) {
                    println!("{} is a shell builtin", argument)
                } else {
                    find_executable(argument);
                }
            }
            UserCommand::Builtin(BuiltinCommand::Print) => {
                if let Ok(path) = env::current_dir() {
                    println!("{}", path.display());
                } else {
                    println!("The current directory failed")
                }
            }
            UserCommand::Unknown(command) => {
                execute(command);
            }
        }
    }
}
