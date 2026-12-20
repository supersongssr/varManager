//! Non-Windows fallback for `winfs`.
//!
//! The real implementation lives in `winfs.rs` and uses Win32 APIs. On
//! non-Windows platforms (only used for local development/tests) the symlink
//! helpers report an error, while `read_link_target` delegates to the standard
//! library just like the Windows version does.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub fn create_symlink_file(_link: &Path, _target: &Path) -> Result<(), String> {
    Err("symlink creation is only supported on Windows.".to_string())
}

pub fn create_symlink_dir(_link: &Path, _target: &Path) -> Result<(), String> {
    Err("symlink creation is only supported on Windows.".to_string())
}

pub fn read_link_target(path: &Path) -> Result<PathBuf, String> {
    std::fs::read_link(path).map_err(|err| format!("read_link failed: {}", err))
}

pub fn set_symlink_file_times(
    _path: &Path,
    _created: SystemTime,
    _modified: SystemTime,
) -> Result<(), String> {
    Err("setting symlink file times is only supported on Windows.".to_string())
}
