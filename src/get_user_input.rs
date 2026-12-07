use crate::ShellState;
use crate::command::BUILTINS;
use crate::helper::{completion, find_target_files, has_execute_permission};
use crossterm::cursor::{self, MoveToColumn};
use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers, read};
use crossterm::execute;
use crossterm::terminal::{Clear, ClearType, disable_raw_mode, enable_raw_mode};
use std::collections::HashMap;
use std::fs::OpenOptions;
use std::io::{self, BufWriter, Write};
use std::path::PathBuf;
use std::{char, env};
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

fn autocomplete(input: &str, completions: &HashMap<String, PathBuf>) -> Vec<String> {
    let mut matches: Vec<String> = Vec::new();

    if let Some((program, rest)) = input.split_once(" ")
        && completions.contains_key(program)
    {
        let script = completions.get(program).unwrap();
        let (previous, current) = rest.split_once(" ").unwrap_or((program, rest));
        let args = [program, current, previous];

        if has_execute_permission(script) {
            let result = completion(script, args, input, input.len()).unwrap();
            matches.extend(result);
        }
    // Because split_once returns None if there's no matched delimiter
    } else if let Some((_, rest)) = input.rsplit_once(' ') {
        matches.extend(
            find_target_files(rest).expect("Should be able to find files under target dir"),
        );
    } else {
        for cmd in BUILTINS.iter() {
            if cmd.starts_with(input) {
                let mut completion = cmd.to_string();
                completion.push(' ');
                matches.push(completion);
            }
        }

        if let Some(paths) = env::var_os("PATH") {
            for path in env::split_paths(&paths) {
                if let Ok(entrys) = std::fs::read_dir(path) {
                    for entry in entrys.flatten() {
                        if let Some(name) = entry.file_name().to_str()
                            && name.starts_with(input)
                            && has_execute_permission(&entry.path())
                        {
                            let mut completion = name.to_string();
                            completion.push(' ');
                            matches.push(completion);
                        }
                    }
                }
            }
        }
    }

    matches.sort();
    matches.dedup();

    matches
}

// Longest common prefix for autocomplete options
fn lcp(matches: &[String]) -> String {
    let mut matches_iters = matches.iter();

    let first = matches_iters
        .next()
        .expect("LCP requires at least one match");

    let mut common_prefix = first.to_string();

    for option in matches_iters {
        while !option.starts_with(&common_prefix) {
            common_prefix.pop();
        }
    }

    common_prefix
}

pub fn get_user_input(shellstate: &mut ShellState) -> io::Result<String> {
    let _guard = RawModeGuard::new()?;
    let mut input = String::new();
    let mut stdout = io::stdout();
    let mut has_pressed = false; // This checks if user pressed tab 
    let history = &mut shellstate.history;
    let completions = &shellstate.completions;
    let histfile = &shellstate.history_file;
    let mut history_index = history.len(); // Default at 0 since the history is empty 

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
                    let command = input.trim().to_string();
                    if !command.is_empty() {
                        history.push_back(input);

                        if !histfile.as_os_str().is_empty() {
                            let mut writer = BufWriter::new(
                                OpenOptions::new()
                                    .append(true)
                                    .open(histfile)?,
                            );

                            writeln!(writer, "{command}")?;
                            writer.flush()?;
                        }
                    }
                    return Ok(command);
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
                        redraw(&mut stdout, &input)?;
                    }
                }

                KeyCode::Up => {
                    if history_index != 0 {
                        history_index = history_index.saturating_sub(1);
                        if let Some(entry) = history.get(history_index) {
                            input.clear();
                            input.push_str(entry);
                            redraw(&mut stdout, &input)?;
                        }
                    } else {
                        write!(stdout, "\x07")?;
                        stdout.flush()?;
                    }
                }

                KeyCode::Down => {
                    if history_index < history.len() {
                        history_index = history_index.saturating_add(1);
                        if let Some(entry) = history.get(history_index) {
                            input.clear();
                            input.push_str(entry);
                            redraw(&mut stdout, &input)?;
                        } else {
                            input.clear();
                            redraw(&mut stdout, &input)?;
                        }
                    } else {
                        write!(stdout, "\x07")?;
                        stdout.flush()?;
                    }
                }
                KeyCode::Tab => {
                    if input.chars().all(char::is_whitespace) {
                        input.push('\t');
                        write!(stdout, "{input}")?;
                    } else {
                        let mut matches = autocomplete(&input, completions);

                        match matches.len() {
                            // Rings the bell regardless of tab pressed
                            0 => {
                                write!(stdout, "\x07")?;
                            }
                            // This handles the case where there is only one match
                            1 => {
                                let completion = matches.remove(0);

                                // Handle the input with whitespaces
                                let (_, mut input_slice) =
                                    input.rsplit_once(" ").unwrap_or(("", &input));

                                if input_slice.contains("/") {
                                    input_slice = input_slice.rsplit("/").next().unwrap();
                                }

                                if let Some(suffix) = completion.strip_prefix(input_slice) {
                                    write!(stdout, "{suffix}")?;
                                    input.push_str(suffix);
                                }

                                has_pressed = true;
                            }
                            // The first tab
                            _ if !has_pressed => {
                                let common_prefix = lcp(&matches);

                                let (_, mut common_prefix_slice) =
                                    input.rsplit_once(" ").unwrap_or(("", &input));

                                if common_prefix_slice.contains("/") {
                                    common_prefix_slice =
                                        common_prefix_slice.rsplit("/").next().unwrap();
                                }
                                if let Some(suffix) =
                                    common_prefix.strip_prefix(common_prefix_slice)
                                {
                                    write!(stdout, "{suffix}\x07")?;
                                    input.push_str(suffix);
                                }
                                has_pressed = true;
                            }
                            // This handles multiple options
                            _ => {
                                write!(stdout, "\r\n{}\r\n$ {input}", matches.join("  "))?;
                            }
                        }
                    }

                    stdout.flush()?;
                }

                _ => {}
            }
        }
    }
}

// For handling tab key creates up to 8 unequal cursor position
fn redraw(stdout: &mut io::Stdout, input: &str) -> io::Result<()> {
    execute!(stdout, MoveToColumn(0), Clear(ClearType::CurrentLine))?;

    write!(stdout, "$ {input}")?;
    stdout.flush()
}
