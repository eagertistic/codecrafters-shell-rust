use std::io;
use std::path::PathBuf;
pub enum UserCommand {
    Builtin(BuiltinCommand),
    Unknown(Vec<String>),
    Redirection(Redirect),
}

pub struct Redirect {
    pub output: Vec<String>,
    pub file_paths: Vec<String>,
}

pub enum BuiltinCommand {
    Exit,
    Echo(String),
    Type(String),
    Print,
    Move(Box<PathBuf>),
}
#[derive(PartialEq)]
pub enum SpecialCharacter {
    SingleQuote,
    DoubleQuote,
    BackSlash,
    Normal,
}

use BuiltinCommand::*;
use UserCommand::*;

pub fn get_user_input() -> String {
    let mut command = String::new();
    io::stdin().read_line(&mut command).unwrap();
    command.trim().to_string()
}

// This parse command that has seperator symbol >
pub fn parse_redirection(argument: Vec<String>) -> Result<Redirect, &'static str> {
    let mut argument_iter = argument.into_iter();
    let mut output = Vec::new();
    let mut file_paths = Vec::new();

    while let Some(chunk) = argument_iter.next() {
        match chunk.as_str() {
            ">" | "1>" => match argument_iter.next() {
                // In case >> double redireciton happens
                Some(file_name) if !matches!(file_name.as_str(), ">" | "1>") => {
                    file_paths.push(file_name);
                }
                _ => {
                    return Err("Missing filename after >");
                }
            },
            _ => {
                output.push(chunk);
            }
        }
    }
    Ok(Redirect { output, file_paths })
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
                // DEBUG! SHOULD DELETE LATER! println!("enters the opening single quote!");
                current_state = SpecialCharacter::SingleQuote;
                started = true;
            }
            // This handles the closing single quote
            (SpecialCharacter::SingleQuote, '\'') => {
                // DEBUG! SHOULD DELETE LATER! println!("time to close the single quote!");
                current_state = SpecialCharacter::Normal;
            }
            // This handles the opening double quote
            (SpecialCharacter::Normal, '"') => {
                // DEBUG! SHOULD DELETE LATER! println!("time to enter the double quote!");
                current_state = SpecialCharacter::DoubleQuote;
                started = true;
            }
            // This handles the closing double quote
            (SpecialCharacter::DoubleQuote, '"') => {
                // DEBUG! SHOULD DELETE LATER! println!("time to enter the closing quote!");
                current_state = SpecialCharacter::Normal;
            }
            // This handles the backslash
            (SpecialCharacter::Normal, '\\') => {
                // DEBUG! SHOULD DELETE LATER! println!("enter the backslash mode");
                current_state = SpecialCharacter::BackSlash;
            }
            // This handles the single quote after the backslash
            (SpecialCharacter::BackSlash, c) => {
                current_state = SpecialCharacter::Normal;
                chunk.push(c);
                started = true;
                // DEBUG! SHOULD DELETE LATER! println!("backslash push this element : {}", c);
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
                // DEBUG! SHOULD DELETE LATER! println!("This char is getting pushed {}", c);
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
    let has_redirector = command.iter().any(|c| matches!(c.as_str(), ">" | "1>"));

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
