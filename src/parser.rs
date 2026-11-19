use std::{path::PathBuf, str::FromStr};
pub enum UserCommand {
    Builtin(BuiltinCommand),
    Unknown(Vec<String>),
    Redirection(Redirect),
}

pub struct Redirect {
    pub buffer: Vec<String>,
    pub targets: Vec<String>,
    pub orders: Vec<String>,
}

// This struct is for complete
pub enum CompleteAction {
    Register { target: String, script: PathBuf },
    Remove { target: String },
    Error,
    Access { target: String },
}

pub enum BuiltinCommand {
    Exit,
    Echo(String),
    Type(String),
    Print,
    Move(Box<PathBuf>),
    Complete(CompleteAction),
    Job(Vec<String>),
}
#[derive(PartialEq)]
pub enum SpecialCharacter {
    SingleQuote,
    DoubleQuote,
    Normal,
}

use BuiltinCommand::*;
use UserCommand::*;

// This parse command that has seperator symbol >
pub fn parse_redirection(argument: Vec<String>) -> Result<Redirect, &'static str> {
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

// Initial parsing of the user input
pub fn parse_input(input: String) -> Result<Vec<String>, &'static str> {
    let mut input_iter = input.chars().peekable();
    let mut tokens = Vec::new();
    let mut chunk = String::new();
    let mut current_state = SpecialCharacter::Normal; // In quote or not 
    let mut started = false; // This handles whitespace inside a quoted string and empty string input 

    while let Some(c) = input_iter.next() {
        match (&current_state, c) {
            // This handles the opening single quote
            (SpecialCharacter::Normal, '\'') => {
                current_state = SpecialCharacter::SingleQuote;
                started = true;
            }
            // This handles the closing single quote
            (SpecialCharacter::SingleQuote, '\'') => {
                current_state = SpecialCharacter::Normal;
            }
            // This handles the opening double quote
            (SpecialCharacter::Normal, '"') => {
                current_state = SpecialCharacter::DoubleQuote;
                started = true;
            }
            // This handles the closing double quote
            (SpecialCharacter::DoubleQuote, '"') => {
                current_state = SpecialCharacter::Normal;
            }
            // This handles the backslash
            (SpecialCharacter::Normal, '\\') => {
                if let Some(next) = input_iter.next() {
                    chunk.push(next);
                }
            }
            // Backslash gets collapsed inside double quotes
            (SpecialCharacter::DoubleQuote, '\\') => match input_iter.peek().copied() {
                // This checks the next element
                Some(char @ ('\\' | '"')) => {
                    input_iter.next();
                    chunk.push(char);
                }
                _ => {
                    // In case there's only one backslash inside the quotation marks
                    chunk.push('\\');
                }
            },
            // This handles whitespace as delimiter
            (SpecialCharacter::Normal, ' ') => {
                if started {
                    tokens.push(std::mem::take(&mut chunk));
                    started = false;
                }
            }
            _ => {
                chunk.push(c);
                started = true;
            }
        }
    }
    // Handles the error when user only enter an opening quote without a closing quote
    if current_state == SpecialCharacter::SingleQuote
        || current_state == SpecialCharacter::DoubleQuote
    {
        return Err("Unclosed quote mark");
    }
    // Final push at the end of the Iterator
    if started {
        tokens.push(chunk);
    }
    Ok(tokens)
}

// Parse the first keyword to check if it is a command
pub fn parse_command(command: Vec<String>) -> UserCommand {
    let mut input = command.iter().map(String::as_str);

    // Because the any() consume the elements
    let has_redirector = command
        .iter()
        .any(|c| matches!(c.as_str(), ">" | "1>" | "2>" | ">>" | "1>>" | "2>>"));

    let last_element = command.iter().last();

    if let Some(last_element) = last_element
        && last_element == "&"
    {
        let background_jobs = command[..command.len() -1].to_vec(); // This will be executed later 
        return Builtin(Job(background_jobs));
    }

    if has_redirector {
        return Redirection(parse_redirection(command).expect("Parse expect"));
    }

    match input.next() {
        Some("exit") => Builtin(Exit),
        Some("echo") => {
            let message = input.collect::<Vec<_>>().join(" ");
            UserCommand::Builtin(Echo(message))
        }
        Some("type") => {
            let argument = input.collect::<Vec<_>>().join(" ");
            UserCommand::Builtin(Type(argument))
        }
        Some("pwd") => Builtin(Print),
        Some("cd") => {
            let path = PathBuf::from(input.next().unwrap());
            Builtin(Move(Box::new(path)))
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
                    println!("missing argument for option: C");
                    CompleteAction::Error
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
                _ => CompleteAction::Error,
            };

            Builtin(Complete(completer))
        }
        Some("jobs") => {
            let background_jobs = Vec::new();
            Builtin(Job(background_jobs))},
        _ => Unknown(command),
    }
}

#[cfg(test)]
mod test {
    use crate::parser::parse_input;

    #[test]
    fn single_quotes() {
        assert_eq!(
            parse_input("echo hello world".to_string()).unwrap(),
            ["echo", "hello", "world"]
        );

        assert_eq!(
            parse_input("echo 'hello   world'".to_string()).unwrap(),
            ["echo", "hello   world"]
        );

        assert_eq!(
            parse_input("echo hello   world".to_string()).unwrap(),
            ["echo", "hello", "world"]
        );

        assert_eq!(
            parse_input("echo 'hello''world'".to_string()).unwrap(),
            ["echo", "helloworld"]
        );

        assert_eq!(
            parse_input("echo '' x".to_string()).unwrap(),
            ["echo", "", "x"]
        );
    }
    #[test]
    fn double_quotes() {
        assert_eq!(
            parse_input(r#"echo "hello    world""#.to_string()).unwrap(),
            ["echo", "hello    world"]
        );
        assert_eq!(
            parse_input(r#"echo "hello""world""#.to_string()).unwrap(),
            ["echo", "helloworld"]
        );
        assert_eq!(
            parse_input(r#"echo "hello"world"#.to_string()).unwrap(),
            ["echo", "helloworld"]
        );
        assert_eq!(
            parse_input(r#"echo "hello" "world""#.to_string()).unwrap(),
            ["echo", "hello", "world"]
        );
        assert_eq!(
            parse_input(r#"echo "shell's test""#.to_string()).unwrap(),
            ["echo", "shell's test"]
        )
    }
    // The user will be asked again for the missing quote marks
    #[test]
    fn unclosed_quote() {
        assert_eq!(
            parse_input("echo 'hello world".to_string()),
            Err("Unclosed quote mark")
        );
    }
    #[test]
    fn backslash() {
        assert_eq!(
            parse_input(r#"echo three\ \ \ spaces"#.to_string()).unwrap(),
            ["echo", "three   spaces"]
        );
        assert_eq!(
            parse_input(r#"echo before\     after"#.to_string()).unwrap(),
            ["echo", "before ", "after"]
        );
        assert_eq!(
            parse_input(r#"echo test\nexample"#.to_string()).unwrap(),
            ["echo", "testnexample"]
        );
        assert_eq!(
            parse_input(r#"echo hello\\world"#.to_string()).unwrap(),
            ["echo", r#"hello\world"#]
        );
        assert_eq!(
            parse_input(r#"echo \'hello\'"#.to_string()).unwrap(),
            ["echo", "'hello'"]
        );
        assert_eq!(
            parse_input(r#"echo \'\"literal quotes\"\'"#.to_string()).unwrap(),
            ["echo", "'\"literal", "quotes\"'"]
        );
        assert_eq!(
            parse_input(r#"echo ignore\_backslash"#.to_string()).unwrap(),
            ["echo", "ignore_backslash"]
        );
        assert_eq!(
            parse_input(
                r#"cat /tmp/pig/\_ignored_64 /tmp/pig/ignore_\69 /tmp/pig/just_one_\\_52"#
                    .to_string()
            )
            .unwrap(),
            [
                "cat",
                "/tmp/pig/_ignored_64",
                "/tmp/pig/ignore_69",
                r"/tmp/pig/just_one_\_52"
            ]
        );
        assert_eq!(
            parse_input(r"echo test\nexample  next".to_string()).unwrap(),
            ["echo", "testnexample", "next"]
        );
        assert_eq!(
            parse_input(r"echo 'hello\world'".to_string()).unwrap(),
            ["echo", r"hello\world"]
        );
    }
}
