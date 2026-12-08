use anyhow::{Result, bail};
use std::{path::PathBuf, str::FromStr};

use BuiltinCommand::*;
use UserCommand::*;

use crate::helper::valid_identifier;

// Top-level command
pub enum UserCommand {
    Builtin(BuiltinCommand),
    Unknown(Vec<String>),
    Redirection(Redirect),
    Pipeline(Vec<Subcommand>),
}

// Built-in commands
pub enum BuiltinCommand {
    Exit,
    Echo(String),
    Type(String),
    Print,
    Move(Box<PathBuf>),
    Complete(CompleteAction),
    Job(BackgroundAction),
    History(HistoryAction),
    Declare(DeclareAction),
}

pub enum CompleteAction {
    Register { target: String, script: PathBuf },
    Remove { target: String },
    Access { target: String },
}

pub enum BackgroundAction {
    Register(Vec<String>),
    Access,
}

pub enum HistoryAction {
    Read { file: PathBuf },
    Write { file: PathBuf },
    Append { file: PathBuf },
    List { number: usize },
}

pub enum DeclareAction {
    Register { key: String, value: String },
    Print { variable: String },
}

// Redirection
pub struct Redirect {
    pub buffer: Vec<String>,
    pub targets: Vec<String>,
    pub orders: Vec<String>,
}

// Pipeline
#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub struct Subcommand {
    pub program: String,
    pub args: Vec<String>,
}

// Parse the first keyword to check if it is a command
pub fn parse_command(command: Vec<String>) -> Result<UserCommand> {
    let mut input = command.iter().map(String::as_str);

    // Because the any() consume the elements
    let has_redirector = command
        .iter()
        .any(|c| matches!(c.as_str(), ">" | "1>" | "2>" | ">>" | "1>>" | "2>>"));

    let has_pipe = command.iter().any(|c| c == "|");

    let last_element = command.iter().last();

    if let Some(last_element) = last_element
        && last_element == "&"
    {
        let background_jobs = command[..command.len() - 1].to_vec();
        return Ok(Builtin(Job(BackgroundAction::Register(background_jobs))));
    } else if has_redirector {
        return Ok(Redirection(
            parse_redirection(command).expect("Parse expect"),
        ));
    }

    if has_pipe {
        return Ok(Pipeline(parse_pipe(command)));
    }

    match input.next() {
        Some("exit") => Ok(Builtin(Exit)),
        Some("echo") => {
            let message = input.collect::<Vec<_>>().join(" ");
            Ok(Builtin(Echo(message)))
        }
        Some("type") => {
            let argument = input.collect::<Vec<_>>().join(" ");
            Ok(Builtin(Type(argument)))
        }
        Some("pwd") => Ok(Builtin(Print)),
        Some("cd") => {
            let path = PathBuf::from(input.next().unwrap());
            Ok(Builtin(Move(Box::new(path))))
        }
        Some("complete") => {
            let arguments: Vec<&str> = input.collect();
            let completer = match arguments.as_slice() {
                ["-C", script, target] => CompleteAction::Register {
                    target: target.to_string(),
                    script: PathBuf::from_str(script)
                        .expect("String is not ill-formated and Input is handled in parser logic"),
                },
                ["-C"] => {
                    bail!("missing argument for option: C");
                }
                ["-p", target] => CompleteAction::Access {
                    target: target.to_string(),
                },
                [target] => CompleteAction::Access {
                    target: target.to_string(),
                },
                ["-r", target] => CompleteAction::Remove {
                    target: target.to_string(),
                },
                _ => bail!("Invalid complete arguments"),
            };

            Ok(Builtin(Complete(completer)))
        }
        Some("jobs") => Ok(Builtin(Job(BackgroundAction::Access))),
        Some("history") => {
            let arguments: Vec<&str> = input.collect();

            let history_action = match arguments.as_slice() {
                ["-r", file] => HistoryAction::Read {
                    file: PathBuf::from(file),
                },
                ["-w", file] => HistoryAction::Write {
                    file: PathBuf::from(file),
                },
                ["-a", file] => HistoryAction::Append {
                    file: PathBuf::from(file),
                },
                [] => HistoryAction::List { number: 0 },
                [num] => {
                    let Ok(number) = num.parse::<usize>() else {
                        eprintln!("history: numeric argument required");
                        return Ok(Builtin(Exit));
                    };

                    HistoryAction::List { number }
                }
                _ => bail!("invalid history arguments"),
            };

            Ok(Builtin(History(history_action)))
        }
        Some("declare") => {
            let arguments: Vec<&str> = input.collect();

            let declare_action = match arguments.as_slice() {
                ["-p", variable] => DeclareAction::Print {
                    variable: variable.to_string(),
                },
                [command] => {
                    let (key, value) = command.split_once('=').unwrap_or((command, ""));

                    if valid_identifier(key) {
                        DeclareAction::Register {
                            key: key.to_string(),
                            value: value.to_string(),
                        }
                    } else {
                        let message = format!("declare: `{command}': not a valid identifier");
                        return Ok(Builtin(Echo(message)));
                    }
                }
                _ => bail!("invalid declare arguments"),
            };

            Ok(Builtin(Declare(declare_action)))
        }
        _ => Ok(Unknown(command)),
    }
}

// This parse command that has seperator symbol >
fn parse_redirection(argument: Vec<String>) -> Result<Redirect, &'static str> {
    let mut argument_iter = argument.into_iter();
    let mut buffer = Vec::new();
    let mut targets = Vec::new();
    let mut orders = Vec::new();

    while let Some(chunk) = argument_iter.next() {
        match chunk.as_str() {
            ">" | "1>" | "2>" | ">>" | "1>>" | "2>>" => {
                orders.push(chunk);
                match argument_iter.next() {
                    Some(target) => {
                        targets.push(target);
                    }
                    None => return Err("Redirection Error! Please specify the target"),
                }
            }
            _ => {
                buffer.push(chunk);
            }
        }
    }
    Ok(Redirect {
        buffer,
        targets,
        orders,
    })
}

// This parse command that has pipe symbol |
pub fn parse_pipe(argument: Vec<String>) -> Vec<Subcommand> {
    let mut subcommands: Vec<Subcommand> = Vec::new();
    let argument_iter = argument.split(|c| c == "|");
    for slice in argument_iter {
        let program = slice[0].to_string();
        let args = slice[1..].to_vec();
        if !args.is_empty() {
            let subcommand = Subcommand { program, args };
            subcommands.push(subcommand);
        } else {
            let subcommand = Subcommand {
                program,
                args: vec![],
            };
            subcommands.push(subcommand);
        }
    }
    subcommands
}
