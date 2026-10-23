use std::io;
use std::path::PathBuf;
pub enum UserCommand {
    Builtin(BuiltinCommand),
    Unknown(Vec<String>),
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
// Initial parsing of the user input
pub fn parse_input(input: String) -> Result<Vec<String>, &'static str> {
    let input_iter = input.chars();
    let mut tokens = Vec::new();
    let mut chunk = String::new();
    let mut current_state = SpecialCharacter::Normal; // In quote or not 
    let mut started = false; // This handles whitespace inside a quoted string and empty string input 

    for c in input_iter {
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
                current_state = SpecialCharacter::BackSlash;
                started = false; // The next element will get pushed into the chuck as (specialCharacter::backslash, _) is not defined 
            }
            // This handles the single quote after the backslash
            (SpecialCharacter::BackSlash, '\'') => {
                current_state = SpecialCharacter::SingleQuote;
                chunk.push('\'');
                started = true;
            }
            // This handles the closing single quote when there's backslash present
            (SpecialCharacter::SingleQuote, '\\') => {
                current_state = SpecialCharacter::BackSlash;
            }
            // This handles the double quote after the backslash
            (SpecialCharacter::BackSlash, '"') => {
                current_state = SpecialCharacter::DoubleQuote;
                chunk.push('"');
                started = true;
            }
            // This handles the closing double quote when there's backslash present
            (SpecialCharacter::DoubleQuote, '\\') => {
                current_state = SpecialCharacter::BackSlash;
            }
            (SpecialCharacter::BackSlash, ' ') => {
                current_state = SpecialCharacter::Normal;
                if !started {
                    chunk.push(' ');
                    started = true; // This collapses the subsequent whitespaces 
                } else {
                    tokens.push(std::mem::take(&mut chunk));
                }
            }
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
    // if current_state == SpecialCharacter::SingleQuote
    //     || current_state == SpecialCharacter::DoubleQuote
    // {
    //     let quote_mark = get_user_input();
    //     println!("[quote> {}", quote_mark);
    // }
    // Final push at the end of the Iterator
    if started {
        tokens.push(chunk);
    }
    Ok(tokens)
}

// Parse the first keyword to check if it is a command
pub fn parse_command(command: Vec<String>) -> UserCommand {
    let mut input = command.iter().map(String::as_str);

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
    // #[test]
    // fn unclosed_quote() {
    //     assert_eq!(
    //         parse_input("echo 'hello world".to_string()),
    //         Err("Unclosed quote mark")
    //     );
    // }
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
            ["echo", r#"'"literal quotes"'"#]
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
    }
}
