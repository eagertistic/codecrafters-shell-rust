use std::env;
use std::process::ExitCode;

mod command;
mod get_user_input;
mod helper;
mod parser;

use command::*;
use get_user_input::get_user_input;
use parser::{BuiltinCommand::*, UserCommand::*, *};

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
        Builtin(Complete(command)) => {
            complete_command(command);
        }
    }
    true
}

fn main() -> ExitCode {
    loop {
        let user_input = get_user_input();
        let command = parse_input(user_input.unwrap()).expect("Parsing expect:");
        if !run_command(command) {
            return ExitCode::from(0);
        };
    }
}
