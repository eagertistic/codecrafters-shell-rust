use std::collections::{BTreeMap, VecDeque};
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

use crate::helper::update_background_jobs;

pub struct BackgroundJob {
    command: String,
    status: String,
    child: Child,
}

struct ShellState {
    completions: HashMap<String, PathBuf>,
    background_jobs: BTreeMap<u32, BackgroundJob>,
    history: VecDeque<String>,
}

impl ShellState {
    fn new() -> Self {
        Self {
            completions: HashMap::new(),
            background_jobs: BTreeMap::new(),
            history: VecDeque::new(),
        }
    }
    fn get_history(&self) -> VecDeque<&String> {
        self.history.iter().collect()
    }
}

fn run_command(command: Vec<String>, shellstate: &mut ShellState) -> bool {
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
            complete_command(completer, &mut shellstate.completions);
        }
        Builtin(Job(action)) => {
            background_command(action, &mut shellstate.background_jobs);
        }
        Pipeline(subcommands) => pipeline_command(&subcommands, shellstate),
        Builtin(History) => {
            let history_list = ShellState::get_history(shellstate);
            for (mut number, line) in history_list.iter().enumerate() {
                number += 1;
                println!("{number}  {line}")
            }
        }
    }
    true
}

fn main() -> ExitCode {
    let mut shellstate = ShellState::new();
    loop {
        update_background_jobs(&mut shellstate.background_jobs);
        shellstate
            .background_jobs
            .retain(|_job_id, job| job.status != "Done");
        let user_input = get_user_input(&shellstate.completions, &mut shellstate.history);
        let command = parse_input(&user_input.unwrap()).expect("Parsing expect:");
        if !run_command(command, &mut shellstate) {
            return ExitCode::from(0);
        };
    }
}
