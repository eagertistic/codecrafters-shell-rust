use std::env;
use std::ffi::OsString;
use std::fs::File;
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

mod parser;

use parser::{BuiltinCommand::*, UserCommand::*, *};

// This function checks if the file has execute permissions.
fn check_permission(dir: &Path) -> bool {
    let metadata = dir.metadata().expect("metadata call failed");
    metadata.permissions().mode() & 0o111 != 0
}

fn get_env_var(key: &str) -> Result<OsString, String> {
    env::var_os(key).ok_or_else(|| format!("{} is not defined in the environment.", key))
}

fn find_executable(executable: &str) -> Option<PathBuf> {
    let paths = env::var_os("PATH")?;

    for path in env::split_paths(&paths) {
        let directory = path.join(executable);

        if directory.is_file() && check_permission(&directory) {
            return Some(directory);
        }
    }
    None
}

// This function executes the file
fn execute(argument: Vec<String>) {
    let mut argument_iter = argument.into_iter();
    // split at redirect operator if it exists

    let Some(executable) = argument_iter.next() else {
        return;
    };

    match find_executable(&executable) {
        Some(_) => {
            let output = Command::new(&executable)
                .args(argument_iter)
                .output()
                .expect("The command should start");

            io::stdout().write_all(&output.stdout).unwrap();
            io::stderr().write_all(&output.stderr).unwrap();
        }
        None => println!("{}: command not found", executable),
    }
}

fn move_dir(path: PathBuf) {
    let home_path = get_env_var("HOME").unwrap();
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

// This function implements the logic for type builtin
fn type_command(argument: &str) {
    let builtins = ["exit", "echo", "type", "pwd", "cd"];

    if builtins.contains(&argument) {
        println!("{} is a shell builtin", argument);
        return;
    }

    match find_executable(argument) {
        Some(path) => {
            println!("{} is {}", argument, path.display());
        }
        None => {
            println!("{}: not found", argument);
        }
    }
}

// This function implement logic for type Direction
fn redirect_command(output: Vec<String>, targets: Vec<String>, orders: Vec<String>) {
    let program = &output[0];

    let args = &output[1..];

    let mut command = Command::new(program);
    command.args(args);

    for (target, order) in targets.iter().zip(orders.iter()) {
        let file = File::create(target).expect("Failed to create file");

        match order.as_str() {
            "1>" | ">" => {
                command.stdout(file);
            }
            "2>" => {
                command.stderr(file);
            }
            _ => {
                // This does nothing
            }
        }
    }
    command
        .status()
        .expect("process should execute successfully");
}

fn run_command(command: Vec<String>) -> bool {
    let user_command = parse_command(command);
    match user_command {
        Builtin(Exit) => return false,
        Builtin(Echo(command)) => {
            println!("{}", command)
        }
        Builtin(Type(argument)) => {
            type_command(&argument);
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
        Redirection(Redirect {
            output,
            targets,
            orders,
        }) => {
            redirect_command(output, targets, orders);
        }
    }
    true
}

fn main() -> ExitCode {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let user_input = get_user_input();
        let command = parse_input(user_input).expect("Parsing expect:");
        if !run_command(command) {
            return ExitCode::from(0);
        };
    }
}
