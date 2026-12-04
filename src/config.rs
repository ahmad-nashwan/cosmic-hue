//! User settings, read from `~/.config/cosmic-hue/config.toml`.
//!
//! The file is optional: anything missing uses the default. Example:
//!
//! ```toml
//! # Which wallpaper color the shell prompt uses:
//! #   "second": the main color goes to folders, the prompt gets a contrasting color (default)
//! #   "main":   the prompt gets the wallpaper's main color, folders get the second one
//! prompt = "main"
//! ```

use std::path::PathBuf;

use serde::Deserialize;

use crate::targets::config_dir;

#[derive(Deserialize, Default, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum PromptColor {
    Main,
    #[default]
    Second,
}

/// `#[serde(default)]` fills in any setting the file leaves out.
/// `deny_unknown_fields` turns a typo like `promt = ...` into a clear error.
#[derive(Deserialize, Default, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub prompt: PromptColor,
}

/// Folder holding the settings file. The watcher also watches it, so edits apply live.
pub fn dir() -> PathBuf {
    config_dir().join("cosmic-hue")
}

/// Loads the settings. A missing file means defaults; a broken file prints why and
/// also uses defaults, so a typo never stops the theming.
pub fn load() -> Config {
    let path = dir().join("config.toml");
    let Ok(text) = std::fs::read_to_string(&path) else {
        return Config::default();
    };
    parse(&text).unwrap_or_else(|e| {
        eprintln!("{}: {e}\nusing default settings", path.display());
        Config::default()
    })
}

fn parse(text: &str) -> Result<Config, toml::de::Error> {
    toml::from_str(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_file_gives_defaults() {
        assert_eq!(parse("").unwrap().prompt, PromptColor::Second);
    }

    #[test]
    fn reads_prompt_setting() {
        assert_eq!(
            parse("prompt = \"main\"").unwrap().prompt,
            PromptColor::Main
        );
    }

    #[test]
    fn typos_are_errors() {
        assert!(parse("promt = \"main\"").is_err());
        assert!(parse("prompt = \"mian\"").is_err());
    }
}
