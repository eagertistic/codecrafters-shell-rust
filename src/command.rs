use crate::parser::{BackgroundAction, CompleteAction, Subcommand};
use crate::{BackgroundJob, helper::*, run_command};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::env;
use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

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

pub fn background_command(action: BackgroundAction, jobs: &mut BTreeMap<u32, BackgroundJob>) {
    match action {
        BackgroundAction::Register(command) => {
            let mut command_iter = command.iter();

            let Some(executable) = command_iter.next() else {
                return;
            };

            let child = Command::new(executable)
                .args(command_iter)
                .spawn()
                .expect("Should be able to run the program");

            let pid = child.id();
            let job_id = jobs.keys().next_back().copied().unwrap_or(0) + 1;
            let background_job = BackgroundJob {
                command: command.join(" "),
                status: "".to_string(),
                child,
            };
            jobs.insert(job_id, background_job);
            for job in jobs.values_mut() {
                match job.child.try_wait() {
                    Ok(Some(_)) => job.status = "Done".to_string(),
                    Ok(None) => job.status = "Running".to_string(),
                    Err(e) => {
                        eprintln!("error attempting to wait: {e}");
                    }
                }
            }
            println!("[{job_id}] {pid}");
        }
        BackgroundAction::Access => {
            // update the child processes when user types in jobs
            for job in jobs.values_mut() {
                match job.child.try_wait() {
                    Ok(Some(_)) => job.status = "Done".to_string(),
                    Ok(None) => job.status = "Running".to_string(),
                    Err(e) => {
                        eprintln!("error attempting to wait: {e}");
                    }
                };
            }
            let mut keys = jobs.keys().rev();

            let most_recent = keys.next();
            let second_most_recent = keys.next();

            for (job_id, job) in jobs.iter() {
                let marker = if Some(job_id) == most_recent {
                    "+"
                } else if Some(job_id) == second_most_recent {
                    "-"
                } else {
                    " "
                };
                println!("[{job_id}]{marker}  {}  {}", job.status, job.command);
            }
            // The second time when the user types in jobs the finished jobs will be removed
            jobs.retain(|_job_id, job| job.status != "Done");
        }
    }
}

pub fn pipeline_command(subcommands: &mut BTreeSet<Subcommand>) {
    let mut subcommands_iter = subcommands.iter();

    let first = subcommands_iter
        .next()
        .expect("The Btreeset shouldn't be empty");

    let mut first_command = Command::new(&first.program)
        .args(&first.args)
        .stdout(Stdio::piped())
        .spawn()
        .expect("Failed to spawn the process before the pipe");
    let first_command_out = first_command
        .stdout
        .take()
        .expect("Failed to capture standard output pipe from the process before the pipe");

    let child1 = subcommands_iter
        .next()
        .expect("There should be a child process on the right hand side of the pipe");

    if BUILTINS.contains(&&child1.program[..]) {
        let program = child1.program.to_owned();
        let args = child1.args.join(" ");
        let command = program + " " + &args;
        let command_vec: Vec<String> = command.split_whitespace().map(String::from).collect();
        let mut completions = HashMap::new();
        let mut background_jobs = BTreeMap::new();
        run_command(command_vec, &mut completions, &mut background_jobs);
    } else {
        let mut child1_command = Command::new(&child1.program)
            .args(&child1.args)
            .stdin(first_command_out)
            .spawn()
            .unwrap();
        child1_command.wait().unwrap();
        first_command
            .wait()
            .expect("The first process failed to wait");
    }
    first_command
        .wait()
        .expect("The first process failed to wait");
}
