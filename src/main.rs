use std::env;
use std::io::{self, Write};
use std::process::ExitCode;

mod command;
mod helper;
mod parser;

use command::*;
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
