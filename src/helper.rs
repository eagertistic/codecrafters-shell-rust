use std::env;
use std::ffi::OsString;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

// This function checks if the file has execute permissions.
pub fn check_permission(dir: &Path) -> bool {
    let metadata = dir.metadata().expect("metadata call failed");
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
