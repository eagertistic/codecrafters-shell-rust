#[allow(unused_imports)]
use std::io::{self, Write};
use std::process::ExitCode;
enum UserCommand {
    Exit,
    Echo(String),
    Unknown(String)
}
fn get_command() -> String {
    let mut command = String::new();
    io::stdin().read_line(&mut command).unwrap();
    command.trim().to_string()
}
fn parse_command(command:String) -> UserCommand {
    if command.as_str() == "exit" {
        UserCommand::Exit
    } else if command.starts_with("echo") {
        UserCommand::Echo(command)
    } else {
        UserCommand::Unknown(command)
    }
}
fn main() -> ExitCode{
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let command = get_command();
        let parsed_command = parse_command(command);
        match parsed_command {
            UserCommand::Exit => return ExitCode::from(42),
            UserCommand::Echo(argument) => println!("{}",&argument[5..]),
            UserCommand::Unknown(command) => println!("{}: command is not valid!", command)
        }
    }
}
