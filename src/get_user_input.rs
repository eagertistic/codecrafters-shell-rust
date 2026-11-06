use crate::command::BUILTINS;
use crate::helper::check_permission;
use crossterm::cursor::{self, MoveLeft};
use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers, read};
use crossterm::execute;
use crossterm::terminal::{Clear, ClearType, disable_raw_mode, enable_raw_mode};
use std::env;
use std::io::{self, Write};
struct RawModeGuard;

impl RawModeGuard {
    fn new() -> io::Result<Self> {
        enable_raw_mode()?;
        Ok(Self)
    }
}

impl Drop for RawModeGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
    }
}

fn autocomplete(input: &str) -> Vec<String> {
    let mut matches: Vec<String> = Vec::new();

    for cmd in BUILTINS.iter() {
        if cmd.starts_with(input) {
            matches.push(cmd.to_string());
        }
    }

    if let Some(paths) = env::var_os("PATH") {
        for path in env::split_paths(&paths) {
            if let Ok(entrys) = std::fs::read_dir(path) {
                for entry in entrys.flatten() {
                    if let Some(name) = entry.file_name().to_str()
                        && name.starts_with(input)
                        && check_permission(&entry.path())
                    {
                        matches.push(name.to_string());
                    }
                }
            }
        }
    }

    matches.sort();
    matches.dedup();

    matches
}

pub fn get_user_input() -> io::Result<String> {
    let _guard = RawModeGuard::new()?;
    let mut input = String::new();
    let mut stdout = io::stdout();
    let mut has_pressed = false; // This checks if user pressed tab 

    execute!(stdout, cursor::Show)?;

    print!("$ ");
    stdout.flush()?;

    loop {
        if let Event::Key(event) = read()? {
            if event.kind != KeyEventKind::Press {
                continue;
            }

            match event.code {
                KeyCode::Enter | KeyCode::Char('j')
                    if event.code == KeyCode::Enter
                        || event.modifiers.contains(KeyModifiers::CONTROL) =>
                {
                    write!(stdout, "\r\n")?;
                    stdout.flush()?;
                    return Ok(input.trim().to_string());
                }

                KeyCode::Char(c) => {
                    has_pressed = false;
                    input.push(c);
                    write!(stdout, "{c}")?;
                    stdout.flush()?;
                }

                KeyCode::Backspace => {
                    if input.pop().is_some() {
                        has_pressed = false; // This handles the case when a user pressed tab once but change the input right after 
                        execute!(stdout, MoveLeft(1), Clear(ClearType::UntilNewLine))?;
                    }
                }

                KeyCode::Tab => {
                    let mut matches = autocomplete(&input);

                    // Rings the bell regardless of tab pressed
                    if matches.is_empty() || matches.len() > 1 && !has_pressed {
                        print!("\x07");
                        stdout.flush()?;
                        has_pressed = true;
                    }
                    // This handles the case where there is only one match
                    else if matches.len() == 1
                        && let Some(suffix) = matches[0].strip_prefix(&input)
                    // transform the string element within the vector
                    {
                        write!(stdout, "{suffix} ")?;
                        stdout.flush()?;
                        input = matches.remove(0);
                        input.push(' ');
                    }
                    // This handles multiple options
                    else {
                        let options = matches.join("  ");
                        write!(stdout, "\r\n{options}\r\n")?;
                        stdout.flush()?;
                        write!(stdout, "$ {input}")?;
                        stdout.flush()?;
                    }
                }

                _ => {}
            }
        }
    }
}
