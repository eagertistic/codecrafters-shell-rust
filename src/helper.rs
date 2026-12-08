use regex::regex;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs::OpenOptions;
use std::io::{BufRead, BufReader};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, io};

use crate::{BackgroundJob, ShellState};

// This function checks if the file has execute permissions.
pub fn has_execute_permission(path: &Path) -> bool {
    let metadata = path.metadata().expect("metadata call failed");
    metadata.permissions().mode() & 0o111 != 0
}

pub fn get_env_var(key: &str) -> Result<OsString, String> {
    env::var_os(key).ok_or_else(|| format!("{} is not defined in the environment.", key))
}

pub fn find_executable(executable: &str) -> Option<PathBuf> {
    let paths = env::var_os("PATH")?;

    for path in env::split_paths(&paths) {
        let directory = path.join(executable);

        if directory.is_file() && has_execute_permission(&directory) {
            return Some(directory);
        }
    }
    None
}

pub fn find_target_files(input_slice: &str) -> io::Result<Vec<String>> {
    let mut matches = Vec::new();

    // only extract the slice after the rightmost / symbol
    let (path, word) = input_slice.rsplit_once('/').unwrap_or((".", input_slice));
    let mut path = path.to_string();
    // Because rsplit_once exclude the delimiter
    path.push('/');

    for entry in std::fs::read_dir(path)? {
        let entry = entry?;

        if let Some(name) = entry.file_name().to_str()
            && name.starts_with(word)
        {
            let mut completion = name.to_string();

            if entry.path().is_dir() {
                completion.push('/');
            } else {
                completion.push(' ');
            }

            matches.push(completion);
        }
    }
    Ok(matches)
}

pub fn completion(
    program: &PathBuf,
    args: [&str; 3],
    input_line: &str,
    pos: usize,
) -> io::Result<Vec<String>> {
    let mut matches = Vec::new();
    let mut command = Command::new(program);
    command.args(args);
    // This sets COMP_LINE and COMP_POINT Environment Variables
    command.env("COMP_LINE", input_line);
    command.env("COMP_POINT", pos.to_string());
    let outputs_u8 = command.output()?.stdout;
    let output = String::from_utf8(outputs_u8).unwrap();

    let output_iter = output.split_whitespace();

    for line in output_iter {
        let mut line = line.to_string();
        line.push(' ');
        matches.push(line);
    }
    Ok(matches)
}

pub fn update_background_jobs(background_jobs: &mut BTreeMap<u32, BackgroundJob>) {
    for (job_id, job) in background_jobs.iter_mut() {
        if let Ok(Some(_)) = job.child.try_wait() {
            job.status = "Done".to_string();
            println!("[{job_id}]+  {}  {}", job.status, job.command);
        }
    }
    background_jobs.retain(|_job_id, job| job.status != "Done");
}

pub fn update_histfile(shellstate: &mut ShellState) -> io::Result<()> {
    let history_list = &mut shellstate.history;
    let history_file = &mut shellstate.history_file;

    let raw_file = OpenOptions::new()
        .read(true)
        .append(true)
        .create(true)
        .open(history_file)?;

    let reader = BufReader::new(raw_file);

    for line_result in reader.lines() {
        let line = line_result?;
        history_list.push_back(line);
    }

    Ok(())
}

pub fn valid_identifier(haystack: &str) -> bool {
    regex!(r"^[a-zA-Z_][a-zA-Z0-9_]*$").is_match(haystack)
}
