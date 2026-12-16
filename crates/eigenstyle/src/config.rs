//! XDG config file: `$XDG_CONFIG_HOME/eigenstyle/eigenstyle.toml`
//! (env-first; `~/.config` fallback when XDG_CONFIG_HOME is
//! unset or empty).
//!
//! One setting: `home`, the store directory. Precedence is
//! `--home` flag > `EIGENSTYLE_HOME` env > this file >
//! `Store::default_dir()`. A missing file is not an error;
//! a malformed file or an unknown key is a startup refusal.

use std::path::PathBuf;

use serde::Deserialize;

/// The config file's settings.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileConfig {
    pub home: Option<String>,
}

impl FileConfig {
    /// Parse config-file TOML strictly.
    pub fn from_toml(text: &str) -> Result<FileConfig, String> {
        toml::from_str(text).map_err(|e| e.to_string())
    }

    /// Load the XDG config file if it exists.
    pub fn load() -> Result<FileConfig, String> {
        let path = config_file_path(
            std::env::var("XDG_CONFIG_HOME").ok().as_deref(),
            std::env::var("HOME").ok().as_deref(),
        );
        let Some(path) = path else {
            return Ok(FileConfig::default());
        };
        if !path.exists() {
            return Ok(FileConfig::default());
        }
        let text = std::fs::read_to_string(&path)
            .map_err(|e| format!("read {}: {e}", path.display()))?;
        FileConfig::from_toml(&text).map_err(|e| format!("{}: {e}", path.display()))
    }
}

/// Resolve the config file path: XDG_CONFIG_HOME first,
/// else `$HOME/.config`. None when neither is available.
pub fn config_file_path(xdg: Option<&str>, home: Option<&str>) -> Option<PathBuf> {
    let base = match xdg {
        Some(x) if !x.is_empty() => PathBuf::from(x),
        _ => PathBuf::from(home?).join(".config"),
    };
    Some(base.join("eigenstyle").join("eigenstyle.toml"))
}

/// Pick the store directory: flag > env > file > None
/// (the caller falls back to `Store::default_dir()` on None;
/// env is consulted here, not by the fallback, so the file
/// cannot outrank it).
pub fn resolve_home(
    flag: Option<String>,
    env_value: Option<&str>,
    file: &FileConfig,
) -> Option<PathBuf> {
    if let Some(dir) = flag {
        return Some(PathBuf::from(dir));
    }
    if let Some(dir) = env_value
        && !dir.is_empty()
    {
        return Some(PathBuf::from(dir));
    }
    file.home
        .as_deref()
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_config_parses_and_refuses_unknown() {
        let fc = FileConfig::from_toml("home = \"/tmp/store\"\n").expect("valid");
        assert_eq!(fc.home.as_deref(), Some("/tmp/store"));
        assert!(FileConfig::from_toml("bogus = 1\n").is_err());
        assert!(FileConfig::from_toml("not toml = =").is_err());
        assert_eq!(FileConfig::from_toml("").expect("empty"), FileConfig::default());
    }

    #[test]
    fn precedence_flag_env_file() {
        let fc = FileConfig { home: Some("/file".to_string()) };
        assert_eq!(
            resolve_home(Some("/flag".to_string()), Some("/env"), &fc),
            Some(PathBuf::from("/flag"))
        );
        assert_eq!(resolve_home(None, Some("/env"), &fc), Some(PathBuf::from("/env")));
        assert_eq!(resolve_home(None, None, &fc), Some(PathBuf::from("/file")));
        assert_eq!(resolve_home(None, Some(""), &fc), Some(PathBuf::from("/file")));
        assert_eq!(resolve_home(None, None, &FileConfig::default()), None);
    }

    #[test]
    fn config_path_is_xdg_first() {
        assert_eq!(
            config_file_path(Some("/xdg"), Some("/home/u")),
            Some(PathBuf::from("/xdg/eigenstyle/eigenstyle.toml"))
        );
        assert_eq!(
            config_file_path(None, Some("/home/u")),
            Some(PathBuf::from("/home/u/.config/eigenstyle/eigenstyle.toml"))
        );
    }
}
