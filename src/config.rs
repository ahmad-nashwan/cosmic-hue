//! User settings, read from `~/.config/cosmic-hue/config.toml`.
//! `cosmic-hue config` creates the file (from `TEMPLATE`) and opens it.
//!
//! The file is optional: anything missing uses the default. Example:
//!
//! ```toml
//! # Which wallpaper color the shell prompt uses:
//! #   "second": the main color goes to folders, the prompt gets a contrasting color (default)
//! #   "main":   the prompt gets the wallpaper's main color, folders get the second one
//! prompt = "main"
//! background = "tinted"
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

#[derive(Deserialize, Default, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "kebab-case")]
pub enum Background {
    #[default]
    Dark,
    Tinted,
    TintedStrong,
}

/// `#[serde(default)]` fills in any setting the file leaves out.
/// `deny_unknown_fields` turns a typo like `promt = ...` into a clear error.
#[derive(Deserialize, Default, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub prompt: PromptColor,
    pub background: Background,
}

/// What `cosmic-hue config` writes when there's no settings file yet: every option,
/// explained, set to its default. Keep this in sync with `Config`.
pub const TEMPLATE: &str = r#"# cosmic-hue settings. Save the file and your terminal updates right away
# (while `cosmic-hue watch` is running).

# Which wallpaper color the shell prompt uses:
#   "second": folders get the wallpaper's main color, the prompt a contrasting one
#   "main":   the prompt gets the wallpaper's main color, folders the second one
prompt = "second"

# Terminal background:
#   "dark":          neutral near-black, works with every wallpaper
#   "tinted":        near-black with a hint of the wallpaper's color
#   "tinted-strong": a clearly colored dark background (navy, wine, ...)
background = "dark"
"#;

/// Folder holding the settings file. The watcher also watches it, so edits apply live.
pub fn dir() -> PathBuf {
    config_dir().join("cosmic-hue")
}

/// Loads the settings. A missing file means defaults; a broken file prints why and
/// also uses defaults, so a typo never stops the theming.
pub fn path() -> PathBuf {
    dir().join("config.toml")
}

pub fn load() -> Config {
    let path = path();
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
    fn template_is_valid_and_matches_defaults() {
        let parsed = parse(TEMPLATE).expect("TEMPLATE must parse");
        assert_eq!(parsed.prompt, Config::default().prompt);
        assert_eq!(parsed.background, Config::default().background);
    }

    #[test]
    fn reads_background_setting() {
        let c = parse("background = \"tinted-strong\"").unwrap();
        assert_eq!(c.background, Background::TintedStrong);
    }

    #[test]
    fn typos_are_errors() {
        assert!(parse("promt = \"main\"").is_err());
        assert!(parse("prompt = \"mian\"").is_err());
    }
}
