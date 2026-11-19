use crate::parser::{BackgroundAction, CompleteAction};
use crate::{BackgroundJobs, helper::*};
use std::collections::HashMap;
use std::env;
use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

pub const BUILTINS: [&str; 7] = ["exit", "echo", "type", "pwd", "cd", "complete", "jobs"];

// This function implement logic for type Direction
pub fn redirect_command(buffer: Vec<String>, targets: Vec<String>, orders: Vec<String>) {
    let program = &buffer[0];

    let args = &buffer[1..];

    let mut command = Command::new(program);
    command.args(args);

    for (target, order) in targets.iter().zip(orders.iter()) {
        match order.as_str() {
            "1>" | ">" => {
                let file = File::create(target).expect("Failed to create file");
                command.stdout(file);
            }
            "2>" => {
                let file = File::create(target).expect("Failed to create file");
                command.stderr(file);
            }
            ">>" | "1>>" => {
                let file = OpenOptions::new().append(true).create(true).open(target);
                command.stdout(file.expect("Failed to double redirect to a file"));
            }
            "2>>" => {
                let file = OpenOptions::new().append(true).create(true).open(target);
                command
                    .stderr(file.expect("Failed to double redirect to a file with error message"));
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

// This function implements the logic for type builtin
pub fn type_command(argument: &str) {
    if BUILTINS.contains(&argument) {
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

// This function implements the logic for cd builtin
pub fn move_command(path: PathBuf) {
    let home_path = get_env_var("HOME").unwrap();
    let tilde = Path::new("~");
    if path != tilde {
        match env::set_current_dir(&path) {
            Ok(_) => {}
            Err(_) => eprintln!("cd: {}: No such file or directory", path.display()),
        }
    } else {
        env::set_current_dir(home_path).unwrap()
    }
}

// This function executes the file and It's mostly implemented for other executiables
pub fn execute(argument: Vec<String>) {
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

// This function implements the logic for complete Builtin
pub fn complete_command(completer: CompleteAction, completions: &mut HashMap<String, PathBuf>) {
    match completer {
        CompleteAction::Register { target, script } => {
            completions.insert(target, script);
        }
        CompleteAction::Access { target } => {
            if let Some(value) = completions.get(&target) {
                println!("complete -C '{}' {target}", value.display())
            } else {
                println!("complete: {target}: no completion specification")
            }
        }
        CompleteAction::Error => {}
        CompleteAction::Remove { target } => {
            completions.remove(&target);
        }
    }
}

pub fn background_command(action: BackgroundAction, jobs: &mut BackgroundJobs) {
    match action {
        BackgroundAction::Register(command) => {
            let mut command_iter = command.iter();

            let mut job_number = 0;

            let Some(executable) = command_iter.next() else {
                return;
            };

            let mut child = Command::new(executable)
                .args(command_iter)
                .spawn()
                .expect("Should be able to run the program");

            let pid = child.id();

            match child.try_wait() {
                Ok(Some(status)) if status.success() => {}
                Ok(Some(status)) => {
                    println!("exited with: {status}");
                }
                Ok(None) => {
                    job_number += 1;
                    println!("[{}] {}", job_number, pid);
                    jobs.status.push_str("Running");
                    jobs.command.push_str(&command.join(" "));
                }
                Err(e) => {
                    println!("error attempting to wait: {e}");
                }
            }
        }
        BackgroundAction::Access => {
            let command = &jobs.command;
            let status = &jobs.status;

            if !status.is_empty() {
                println!("[1]+  {status}                 {command}")
            }
        }
    }
}
