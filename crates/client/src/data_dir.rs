//! Where the client keeps its config and saves.
//!
//! Every path in the client (`config/client.toml`, `saves/...`) is relative to the working
//! directory. That's handy in a source checkout, but a downloaded game can be started from
//! anywhere (a double-click on macOS starts it in the home folder). So unless there's a
//! `config/client.toml` right here, or `--config` was given, we move to a per-user folder first:
//!
//! - macOS: `~/Library/Application Support/Millennium`
//! - Windows: `%APPDATA%\Millennium`
//! - Linux: `$XDG_DATA_HOME/millennium`, or `~/.local/share/millennium`
//!
//! `MILLENNIUM_DATA_DIR` overrides the per-user folder.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

pub const CONFIG_FILE: &str = "config/client.toml";

/// Moves to the per-user folder, if needed. Call it before reading the config.
pub fn enter(explicit_config: bool) -> Result<(), String> {
    if explicit_config || Path::new(CONFIG_FILE).exists() {
        return Ok(());
    }
    let dir = user_dir(std::env::consts::OS, |key| std::env::var_os(key).filter(|v| !v.is_empty()))
        .ok_or("can't find your user folder; set MILLENNIUM_DATA_DIR")?;
    std::fs::create_dir_all(&dir)
        .and_then(|_| std::env::set_current_dir(&dir))
        .map_err(|e| format!("can't use the data folder {}: {e}", dir.display()))
}

fn user_dir(os: &str, var: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let path = |key: &str| var(key).map(PathBuf::from);
    if let Some(dir) = path("MILLENNIUM_DATA_DIR") {
        return Some(dir);
    }
    match os {
        "macos" => Some(path("HOME")?.join("Library/Application Support/Millennium")),
        "windows" => Some(path("APPDATA")?.join("Millennium")),
        _ => {
            let data = path("XDG_DATA_HOME").or_else(|| Some(path("HOME")?.join(".local/share")))?;
            Some(data.join("millennium"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(os: &str, vars: &[(&str, &str)]) -> Option<PathBuf> {
        user_dir(os, |key| vars.iter().find(|(k, _)| *k == key).map(|(_, v)| OsString::from(v)))
    }

    #[test]
    fn per_user_folders() {
        assert_eq!(dir("macos", &[("HOME", "/u/a")]), Some("/u/a/Library/Application Support/Millennium".into()));
        assert_eq!(dir("windows", &[("APPDATA", "appdata")]), Some(Path::new("appdata").join("Millennium")));
        assert_eq!(dir("linux", &[("HOME", "/h/a")]), Some("/h/a/.local/share/millennium".into()));
        assert_eq!(dir("linux", &[("HOME", "/h/a"), ("XDG_DATA_HOME", "/data")]), Some("/data/millennium".into()));
        assert_eq!(dir("linux", &[]), None);
    }

    #[test]
    fn the_override_wins() {
        for os in ["macos", "windows", "linux"] {
            assert_eq!(dir(os, &[("HOME", "/h"), ("MILLENNIUM_DATA_DIR", "/elsewhere")]), Some("/elsewhere".into()));
        }
    }
}
