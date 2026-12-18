//! User settings, read from `~/.config/cosmic-hue/config.toml`.
//! `cosmic-hue config` creates the file (from `TEMPLATE`) and opens it.
//!
//! The file is optional: anything missing uses the default. Example:
//!
//! ```toml
//! accent = "secondary"
//! prompt = "primary"
//! background = "tinted"
//! ```

use std::path::PathBuf;

use serde::Deserialize;

use crate::targets::config_dir;

#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum ColorChoice {
    Primary,
    Secondary,
}

#[derive(Deserialize, Default, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "kebab-case")]
pub enum Background {
    #[default]
    Dark,
    Tinted,
    TintedStrong,
}

#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct TargetsConfig {
    pub cosmic: bool,
    pub ghostty: bool,
    pub cosmic_term: bool,
    pub kitty: bool,
}

impl Default for TargetsConfig {
    fn default() -> Self {
        Self {
            cosmic: true,
            ghostty: true,
            cosmic_term: true,
            kitty: true,
        }
    }
}

impl TargetsConfig {
    pub fn is_enabled(&self, name: &str) -> bool {
        match name {
            "cosmic" => self.cosmic,
            "ghostty" => self.ghostty,
            "cosmic-term" => self.cosmic_term,
            "kitty" => self.kitty,
            _ => true,
        }
    }
}

/// `#[serde(default)]` fills in any setting the file leaves out.
/// `deny_unknown_fields` turns a typo like `promt = ...` into a clear error.
#[derive(Deserialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub accent: ColorChoice,
    pub prompt: ColorChoice,
    pub background: Background,
    pub targets: TargetsConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            accent: ColorChoice::Primary,
            prompt: ColorChoice::Secondary,
            background: Background::Dark,
            targets: TargetsConfig::default(),
        }
    }
}

/// What `cosmic-hue config` writes when there's no settings file yet: every option,
/// explained, set to its default. Keep this in sync with `Config`.
pub const TEMPLATE: &str = r#"# cosmic-hue settings. Save the file and your desktop and terminal update right away
# (while `cosmic-hue watch` is running).

# Which wallpaper color the COSMIC desktop accent uses:
#   "primary":   the wallpaper's main color (harmonious)
#   "secondary": a contrasting second color from the wallpaper (pops more)
accent = "primary"

# Which wallpaper color the shell prompt uses:
#   "secondary": folders get the wallpaper's primary color, the prompt gets a contrasting one
#   "primary":   the prompt gets the wallpaper's primary color, folders get the secondary one
prompt = "secondary"

# Terminal background:
#   "dark":          neutral near-black, works with every wallpaper
#   "tinted":        near-black with a hint of the wallpaper's color
#   "tinted-strong": a clearly colored dark background (navy, wine, ...)
background = "dark"

# Which apps cosmic-hue updates (set any to false to skip it):
[targets]
cosmic = true
ghostty = true
cosmic-term = true
kitty = true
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
        let c = parse("").unwrap();
        assert_eq!(c.accent, ColorChoice::Primary);
        assert_eq!(c.prompt, ColorChoice::Secondary);
        assert_eq!(c.background, Background::Dark);
    }

    #[test]
    fn reads_accent_and_prompt_settings() {
        let c = parse("accent = \"secondary\"\nprompt = \"primary\"").unwrap();
        assert_eq!(c.accent, ColorChoice::Secondary);
        assert_eq!(c.prompt, ColorChoice::Primary);
    }

    #[test]
    fn template_is_valid_and_matches_defaults() {
        let parsed = parse(TEMPLATE).expect("TEMPLATE must parse");
        assert_eq!(parsed.accent, Config::default().accent);
        assert_eq!(parsed.prompt, Config::default().prompt);
        assert_eq!(parsed.background, Config::default().background);
        assert_eq!(parsed.targets, Config::default().targets);
    }

    #[test]
    fn reads_target_toggles() {
        let c = parse("[targets]\nkitty = false\ncosmic-term = false").unwrap();
        assert!(c.targets.cosmic);
        assert!(c.targets.ghostty);
        assert!(!c.targets.cosmic_term);
        assert!(!c.targets.kitty);
        assert!(!c.targets.is_enabled("kitty"));
        assert!(!c.targets.is_enabled("cosmic-term"));
        assert!(c.targets.is_enabled("cosmic"));
    }

    #[test]
    fn reads_background_setting() {
        let c = parse("background = \"tinted-strong\"").unwrap();
        assert_eq!(c.background, Background::TintedStrong);
    }

    #[test]
    fn typos_are_errors() {
        assert!(parse("promt = \"primary\"").is_err());
        assert!(parse("prompt = \"primry\"").is_err());
        assert!(parse("accent = \"main\"").is_err());
        assert!(parse("[targets]\ngostty = false").is_err());
    }
}
