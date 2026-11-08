use std::ffi::OsString;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::{env, io};

// This function checks if the file has execute permissions.
pub fn check_permission(path: &Path) -> bool {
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

        if directory.is_file() && check_permission(&directory) {
            return Some(directory);
        }
    }
    None
}

pub fn find_current_files(input_slice: &str) -> io::Result<Vec<String>> {
    let mut matches = Vec::new();
    // convert the input so that only the command after whitespace is used
    let word = input_slice.rsplit(char::is_whitespace).next().unwrap_or("");
    // This functions check the current dir and fetch the file
    for entry in std::fs::read_dir(".")? {
        let entry = entry?;
        let file_name = entry.file_name();

        if let Some(name) = file_name.to_str()
            && name.starts_with(word)
        {
            matches.push(name.to_string());
        }
    }

    Ok(matches)
}
