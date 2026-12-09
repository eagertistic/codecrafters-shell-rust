use std::collections::HashMap;

// Input parsing
#[derive(PartialEq)]
pub enum SpecialCharacter {
    SingleQuote,
    DoubleQuote,
    Normal,
}

// Initial parsing of the user input
pub fn parse_input(
    input: &str,
    variables: &HashMap<String, String>,
) -> Result<Vec<String>, &'static str> {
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
            // This swaps the variable inside the double quote
            (SpecialCharacter::DoubleQuote | SpecialCharacter::Normal, '$') => {
                let mut variable = String::new();

                while let Some(&next_ch) = input_iter.peek() {
                    if next_ch.is_ascii_alphanumeric() || next_ch == '_' {
                        variable.push(next_ch);
                        input_iter.next();
                    } else if next_ch == '{' {
                        input_iter.next();
                    } else if next_ch == '}' {
                        input_iter.next();
                        break;
                    } else {
                        break;
                    }
                }

                // If the variable is still empty after the loop above, it means there is only a '$'.
                if variable.is_empty() {
                    chunk.push('$');
                }

                if let Some(value) = variables.get(&variable) {
                    chunk.push_str(value);
                }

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
                Some(char @ ('\\' | '"' | '$')) => {
                    input_iter.next();
                    chunk.push(char);
                }
                _ => {
                    // In case there's only one backslash inside the quotation marks
                    chunk.push('\\');
                }
            },
            (SpecialCharacter::Normal, ' ') => {
                if started && !chunk.is_empty() {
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
    if started && !chunk.is_empty() {
        tokens.push(chunk);
    }
    Ok(tokens)
}
