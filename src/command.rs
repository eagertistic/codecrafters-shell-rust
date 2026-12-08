use crate::parser::command_parser::{
    BackgroundAction, CompleteAction, DeclareAction, HistoryAction, Subcommand,
};
use crate::{BackgroundJob, ShellState, helper::*, run_command};
use std::collections::{BTreeMap, HashMap};
use std::env;
use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command, Stdio};

pub const BUILTINS: [&str; 9] = [
    "exit", "echo", "type", "pwd", "cd", "complete", "jobs", "history", "declare",
];

// This function implement logic for type Direction
pub fn redirect_command(buffer: Vec<String>, targets: Vec<String>, orders: Vec<String>) {
    let program = &buffer[0];

    let args = &buffer[1..];

    let mut command = Command::new(program);
    command.args(args);

    for (target, order) in targets.iter().zip(orders.iter()) {
        match order.as_str() {
            "1>" | ">" => {
                let file = File::create(target).expect("Failed to create file");
                command.stdout(file);
            }
            "2>" => {
                let file = File::create(target).expect("Failed to create file");
                command.stderr(file);
            }
            ">>" | "1>>" => {
                let file = OpenOptions::new().append(true).create(true).open(target);
                command.stdout(file.expect("Failed to double redirect to a file"));
            }
            "2>>" => {
                let file = OpenOptions::new().append(true).create(true).open(target);
                command
                    .stderr(file.expect("Failed to double redirect to a file with error message"));
            }
            _ => {
                // This does nothing
            }
        }
    }
    command
        .status()
        .expect("process should execute successfully");
}

// This function implements the logic for type builtin
pub fn type_command(argument: &str) {
    if BUILTINS.contains(&argument) {
        println!("{} is a shell builtin", argument);
        return;
    }

    match find_executable(argument) {
        Some(path) => {
            println!("{} is {}", argument, path.display());
        }
        None => {
            println!("{}: not found", argument);
        }
    }
}

// This function implements the logic for cd builtin
pub fn move_command(path: PathBuf) {
    let home_path = get_env_var("HOME").unwrap();
    let tilde = Path::new("~");
    if path != tilde {
        match env::set_current_dir(&path) {
            Ok(_) => {}
            Err(_) => eprintln!("cd: {}: No such file or directory", path.display()),
        }
    } else {
        env::set_current_dir(home_path).unwrap()
    }
}

// This function executes the file and It's mostly implemented for other executiables
pub fn execute(argument: Vec<String>) {
    let mut argument_iter = argument.into_iter();
    // split at redirect operator if it exists

    let Some(executable) = argument_iter.next() else {
        return;
    };

    match find_executable(&executable) {
        Some(_) => {
            let output = Command::new(&executable)
                .args(argument_iter)
                .output()
                .expect("The command should start");

            io::stdout().write_all(&output.stdout).unwrap();
            io::stderr().write_all(&output.stderr).unwrap();
        }
        None => println!("{}: command not found", executable),
    }
}

// This function implements the logic for complete Builtin
pub fn complete_command(completer: CompleteAction, completions: &mut HashMap<String, PathBuf>) {
    match completer {
        CompleteAction::Register { target, script } => {
            completions.insert(target, script);
        }
        CompleteAction::Access { target } => {
            if let Some(value) = completions.get(&target) {
                println!("complete -C '{}' {target}", value.display())
            } else {
                println!("complete: {target}: no completion specification")
            }
        }
        CompleteAction::Remove { target } => {
            completions.remove(&target);
        }
    }
}

pub fn background_command(action: BackgroundAction, jobs: &mut BTreeMap<u32, BackgroundJob>) {
    match action {
        BackgroundAction::Register(command) => {
            let mut command_iter = command.iter();

            let Some(executable) = command_iter.next() else {
                return;
            };

            let child = Command::new(executable)
                .args(command_iter)
                .spawn()
                .expect("Should be able to run the program");

            let pid = child.id();
            let job_id = jobs.keys().next_back().copied().unwrap_or(0) + 1;
            let background_job = BackgroundJob {
                command: command.join(" "),
                status: "".to_string(),
                child,
            };
            jobs.insert(job_id, background_job);
            for job in jobs.values_mut() {
                match job.child.try_wait() {
                    Ok(Some(_)) => job.status = "Done".to_string(),
                    Ok(None) => job.status = "Running".to_string(),
                    Err(e) => {
                        eprintln!("error attempting to wait: {e}");
                    }
                }
            }
            println!("[{job_id}] {pid}");
        }
        BackgroundAction::Access => {
            // update the child processes when user types in jobs
            for job in jobs.values_mut() {
                match job.child.try_wait() {
                    Ok(Some(_)) => job.status = "Done".to_string(),
                    Ok(None) => job.status = "Running".to_string(),
                    Err(e) => {
                        eprintln!("error attempting to wait: {e}");
                    }
                };
            }
            let mut keys = jobs.keys().rev();

            let most_recent = keys.next();
            let second_most_recent = keys.next();

            for (job_id, job) in jobs.iter() {
                let marker = if Some(job_id) == most_recent {
                    "+"
                } else if Some(job_id) == second_most_recent {
                    "-"
                } else {
                    " "
                };
                println!("[{job_id}]{marker}  {}  {}", job.status, job.command);
            }
            // The second time when the user types in jobs the finished jobs will be removed
            jobs.retain(|_job_id, job| job.status != "Done");
        }
    }
}

pub fn pipeline_command(subcommands: &[Subcommand], shellstate: &mut ShellState) {
    let mut subcommands_iter = subcommands.iter().peekable();
    let mut prev_output: Option<ChildStdout> = None;
    let mut children: Vec<Child> = Vec::new();

    while let Some(subcommand) = subcommands_iter.next() {
        let is_last = subcommands_iter.peek().is_none();

        if is_last && BUILTINS.contains(&subcommand.program.trim()) {
            let mut command_vec = vec![subcommand.program.to_owned()];
            command_vec.extend(subcommand.args.to_owned());

            run_command(command_vec, shellstate);
        } else {
            let mut command = Command::new(&subcommand.program);
            command.args(&subcommand.args);

            if let Some(output) = prev_output.take() {
                command.stdin(output);
            }

            if !is_last {
                command.stdout(Stdio::piped());
            }

            let mut child = command.spawn().expect("Failed to spawn the process");

            prev_output = child.stdout.take();

            children.push(child);
        }
    }

    for mut child in children {
        child.wait().expect("The child process failed to wait");
    }
}

pub fn history_command(
    shellstate: &mut ShellState,
    history_action: HistoryAction,
) -> io::Result<()> {
    let history_list = &mut shellstate.history;
    let start_index = &mut shellstate.append_index;
    match history_action {
        HistoryAction::List { number } => {
            let start = if number == 0 {
                0
            } else {
                history_list.len().saturating_sub(number)
            };

            for (index, line) in history_list.iter().enumerate().skip(start) {
                println!("{:>5}  {}", index + 1, line);
            }
            Ok(())
        }
        HistoryAction::Read { file } => {
            let raw_file = File::open(file)?;
            let reader = BufReader::new(raw_file);

            for line_result in reader.lines() {
                let line = line_result?;
                history_list.push_back(line);
            }
            Ok(())
        }
        HistoryAction::Write { file } => {
            let raw_file = File::create(file)?;
            let mut writer = BufWriter::new(raw_file);

            for line in history_list {
                writeln!(writer, "{line}")?;
            }

            writer.flush()?;

            Ok(())
        }
        HistoryAction::Append { file } => {
            let raw_file = OpenOptions::new().append(true).open(file)?;

            let mut writer = BufWriter::new(raw_file);

            for line in history_list.iter().skip(*start_index) {
                writeln!(writer, "{line}")?;
            }

            writer.flush()?;

            *start_index = history_list.len();

            Ok(())
        }
    }
}

pub fn declare_command(
    declare_action: DeclareAction,
    variables: &mut HashMap<String, String>,
) -> io::Result<()> {
    match declare_action {
        DeclareAction::Register { key, value } => {
            variables.insert(key, value);
        }
        DeclareAction::Print { variable } => {
            let is_present = variables.contains_key(&variable);

            if !is_present {
                println!("declare: {variable}: not found")
            } else {
                let value = variables
                    .get(&variable)
                    .expect("It should contain the value");
                println!(r#"declare -- {variable}="{}""#, value);
            }
        }
    }

    Ok(())
}
