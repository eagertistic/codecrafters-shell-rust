use std::env;
use std::process::ExitCode;
use std::{collections::HashMap, path::PathBuf};

mod command;
mod get_user_input;
mod helper;
mod parser;

use command::*;
use get_user_input::get_user_input;
use parser::{BuiltinCommand::*, UserCommand::*, *};

fn run_command(command: Vec<String>, completions: &mut HashMap<String, PathBuf>) -> bool {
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
        Builtin(Job(tokens)) => {
            background_command(tokens)
            // TODO
        }
    }
    true
}

fn main() -> ExitCode {
    let mut completions: HashMap<String, PathBuf> = HashMap::new();
    loop {
        let user_input = get_user_input(&completions);
        let command = parse_input(user_input.unwrap()).expect("Parsing expect:");
        if !run_command(command, &mut completions) {
            return ExitCode::from(0);
        };
    }
}
