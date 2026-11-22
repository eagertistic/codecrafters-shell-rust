use std::collections::BTreeMap;
use std::env;
use std::process::{Child, ExitCode};
use std::{collections::HashMap, path::PathBuf};

mod command;
mod get_user_input;
mod helper;
mod parser;

use command::*;
use get_user_input::get_user_input;
use parser::{BuiltinCommand::*, UserCommand::*, *};

pub struct BackgroundJob {
    command: String,
    status: String,
    child: Child,
}

fn run_command(
    command: Vec<String>,
    completions: &mut HashMap<String, PathBuf>,
    background_jobs: &mut BTreeMap<u32, BackgroundJob>,
) -> bool {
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
        Builtin(Move(dir)) => move_command(*dir),

        Unknown(command) => {
            execute(command);
        }
        Redirection(Redirect {
            buffer,
            targets,
            orders,
        }) => {
            redirect_command(buffer, targets, orders);
        }
        Builtin(Complete(completer)) => {
            complete_command(completer, completions);
        }
        Builtin(Job(action)) => {
            background_command(action, background_jobs);
        }
    }
    true
}

fn main() -> ExitCode {
    let mut completions: HashMap<String, PathBuf> = HashMap::new();
    let mut background_jobs: BTreeMap<u32, BackgroundJob> = BTreeMap::new();
    loop {
        for (job_id, job) in background_jobs.iter_mut() {
            if let Ok(Some(_)) = job.child.try_wait() {
                job.status = "Done".to_string();
                println!("[{job_id}]+  {}  {}", job.status, job.command);
            }
        }
        background_jobs.retain(|_job_id, job| job.status != "Done");
        let user_input = get_user_input(&completions);
        let command = parse_input(user_input.unwrap()).expect("Parsing expect:");
        if !run_command(command, &mut completions, &mut background_jobs) {
            return ExitCode::from(0);
        };
    }
}
