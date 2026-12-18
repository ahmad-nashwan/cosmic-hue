//! `cosmic-hue setup`: interactive one-time opt-in for terminal theming.
//!
//! Detects installed terminals (COSMIC Terminal, Ghostty, kitty), skips any that
//! are already configured, asks `[y/N]` before touching anything, and keeps a
//! `.cosmic-hue.bak` backup before appending to an existing text config file.

use std::io::{self, Write};
use std::path::{Path, PathBuf};

use cosmic_config::{Config, ConfigGet, ConfigSet};

use crate::targets::{config_dir, write_atomic};

const COSMIC_TERM_APP_ID: &str = "com.system76.CosmicTerm";
const COSMIC_TERM_VERSION: u64 = 1;
const KEY_SYNTAX_THEME_DARK: &str = "syntax_theme_dark";
const SCHEME_NAME: &str = "cosmic-hue";
const GHOSTTY_LINE: &str = "theme = cosmic-hue";
const KITTY_LINE: &str = "include cosmic-hue.conf";

/// Runs interactive terminal setup. Returns `true` if all chosen updates succeeded.
pub fn run() -> bool {
    let mut found_any = false;
    let mut ok = true;

    if is_cosmic_term_present() {
        found_any = true;
        if let Err(e) = setup_cosmic_term() {
            eprintln!("cosmic-term: failed: {e}");
            ok = false;
        }
    }

    let ghostty_cfg = config_dir().join("ghostty/config");
    if is_terminal_present("ghostty", &ghostty_cfg) {
        found_any = true;
        if let Err(e) = setup_text_config("ghostty", &ghostty_cfg, GHOSTTY_LINE, has_ghostty_theme)
        {
            eprintln!("ghostty: failed: {e}");
            ok = false;
        }
    }

    let kitty_cfg = config_dir().join("kitty/kitty.conf");
    if is_terminal_present("kitty", &kitty_cfg) {
        found_any = true;
        if let Err(e) = setup_text_config("kitty", &kitty_cfg, KITTY_LINE, has_kitty_include) {
            eprintln!("kitty: failed: {e}");
            ok = false;
        }
    }

    if !found_any {
        println!("No supported terminals detected (COSMIC Terminal, Ghostty, kitty).");
        println!("If you install one later, run `cosmic-hue setup` again.");
    }

    ok
}

fn is_cosmic_term_present() -> bool {
    is_terminal_present(
        "cosmic-term",
        &config_dir()
            .join("cosmic")
            .join(COSMIC_TERM_APP_ID)
            .join("v1")
            .join(KEY_SYNTAX_THEME_DARK),
    )
}

/// Checks for the terminal binary in `$PATH` or an existing user config file.
/// We intentionally check the config *file* rather than the parent folder, since
/// `cosmic-hue apply` creates `~/.config/kitty/` and `~/.config/ghostty/themes/`.
fn is_terminal_present(binary: &str, user_config_file: &Path) -> bool {
    command_exists(binary) || user_config_file.is_file()
}

fn command_exists(name: &str) -> bool {
    let Some(paths) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&paths).any(|dir| dir.join(name).is_file())
}

fn setup_cosmic_term() -> Result<(), Box<dyn std::error::Error>> {
    let cfg = Config::new(COSMIC_TERM_APP_ID, COSMIC_TERM_VERSION)?;
    let current = current_cosmic_term_theme(&cfg)?;
    if current == SCHEME_NAME {
        println!("cosmic-term: already using \"{SCHEME_NAME}\"");
        return Ok(());
    }

    let prompt = format!(
        "cosmic-term: change dark color scheme from \"{current}\" to \"{SCHEME_NAME}\"? [y/N] "
    );
    if ask_yes_no(&prompt)? {
        set_cosmic_term_theme(&cfg)?;
        println!(
            "cosmic-term: set dark color scheme to \"{SCHEME_NAME}\" (was \"{current}\"; change back anytime in View -> Settings -> Appearance)"
        );
    } else {
        println!("cosmic-term: skipped");
    }
    Ok(())
}

fn current_cosmic_term_theme(cfg: &Config) -> Result<String, cosmic_config::Error> {
    match cfg.get::<String>(KEY_SYNTAX_THEME_DARK) {
        Ok(name) => Ok(name),
        Err(e) if !e.is_err() => Ok("COSMIC Dark".to_string()),
        Err(e) => Err(e),
    }
}

fn set_cosmic_term_theme(cfg: &Config) -> Result<(), cosmic_config::Error> {
    cfg.set(KEY_SYNTAX_THEME_DARK, SCHEME_NAME)
}

fn setup_text_config(
    name: &str,
    path: &Path,
    line: &str,
    already_set: fn(&str) -> bool,
) -> io::Result<()> {
    let existing = match std::fs::read_to_string(path) {
        Ok(text) => Some(text),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(e),
    };

    if existing.as_deref().is_some_and(already_set) {
        println!("{name}: already configured in {}", path.display());
        return Ok(());
    }

    let action = if existing.is_some() {
        format!("append `{line}` to {}", path.display())
    } else {
        format!("create {} with `{line}`", path.display())
    };
    if ask_yes_no(&format!("{name}: {action}? [y/N] "))? {
        let backup = apply_text_config(path, line, already_set)?;
        match backup {
            Some(bak) => println!(
                "{name}: updated {} (backup saved to {})",
                path.display(),
                bak.display()
            ),
            None => println!("{name}: created {}", path.display()),
        }
    } else {
        println!("{name}: skipped");
    }
    Ok(())
}

/// Appends `line` to `path` (creating it if missing), saving a `.cosmic-hue.bak` copy
/// first when `path` already exists. Returns the backup path if a backup was created.
fn apply_text_config(
    path: &Path,
    line: &str,
    already_set: fn(&str) -> bool,
) -> io::Result<Option<PathBuf>> {
    let existing = match std::fs::read_to_string(path) {
        Ok(text) => Some(text),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(e),
    };

    if existing.as_deref().is_some_and(already_set) {
        return Ok(None);
    }

    let (backup, new_contents) = match existing {
        Some(text) => {
            let bak = backup_path(path);
            std::fs::copy(path, &bak)?;
            let mut out = text;
            if !out.is_empty() && !out.ends_with('\n') {
                out.push('\n');
            }
            if !out.is_empty() {
                out.push('\n');
            }
            out.push_str("# Added by cosmic-hue\n");
            out.push_str(line);
            out.push('\n');
            (Some(bak), out)
        }
        None => (None, format!("# Added by cosmic-hue\n{line}\n")),
    };

    write_atomic(path, &new_contents)?;
    Ok(backup)
}

fn backup_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(".cosmic-hue.bak");
    PathBuf::from(name)
}

fn has_ghostty_theme(text: &str) -> bool {
    text.lines().any(|line| {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            return false;
        }
        let Some((key, val)) = trimmed.split_once('=') else {
            return false;
        };
        key.trim() == "theme" && val.trim() == "cosmic-hue"
    })
}

fn has_kitty_include(text: &str) -> bool {
    text.lines().any(|line| {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            return false;
        }
        let mut parts = trimmed.split_whitespace();
        matches!(
            (parts.next(), parts.next(), parts.next()),
            (Some("include"), Some("cosmic-hue.conf"), None)
        )
    })
}

fn ask_yes_no(prompt: &str) -> io::Result<bool> {
    print!("{prompt}");
    io::stdout().flush()?;
    let mut answer = String::new();
    io::stdin().read_line(&mut answer)?;
    Ok(matches!(
        answer.trim().to_ascii_lowercase().as_str(),
        "y" | "yes"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unique_temp_dir(label: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "cosmic-hue-setup-test-{label}-{}-{nanos}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn ghostty_detection_matches_only_active_cosmic_hue_theme() {
        assert!(has_ghostty_theme("font-size = 12\ntheme = cosmic-hue\n"));
        assert!(has_ghostty_theme("theme=cosmic-hue"));
        assert!(!has_ghostty_theme("# theme = cosmic-hue\n"));
        assert!(!has_ghostty_theme("theme = catppuccin-mocha\n"));
    }

    #[test]
    fn kitty_detection_matches_include_with_flexible_spacing() {
        assert!(has_kitty_include("include cosmic-hue.conf\n"));
        assert!(has_kitty_include("  include   cosmic-hue.conf  "));
        assert!(!has_kitty_include("# include cosmic-hue.conf\n"));
        assert!(!has_kitty_include("include other.conf\n"));
    }

    #[test]
    fn append_creates_new_config_when_missing() {
        let dir = unique_temp_dir("create");
        let path = dir.join("ghostty/config");

        let bak = apply_text_config(&path, GHOSTTY_LINE, has_ghostty_theme).unwrap();
        assert!(bak.is_none());
        let contents = std::fs::read_to_string(&path).unwrap();
        assert!(has_ghostty_theme(&contents));

        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn append_backs_up_existing_file_and_is_idempotent() {
        let dir = unique_temp_dir("backup");
        let path = dir.join("kitty.conf");
        std::fs::write(&path, "font_size 12").unwrap();

        let bak = apply_text_config(&path, KITTY_LINE, has_kitty_include)
            .unwrap()
            .expect("should create backup");
        assert_eq!(bak, dir.join("kitty.conf.cosmic-hue.bak"));
        assert_eq!(std::fs::read_to_string(&bak).unwrap(), "font_size 12");

        let updated = std::fs::read_to_string(&path).unwrap();
        assert!(updated.starts_with("font_size 12\n\n# Added by cosmic-hue\n"));
        assert!(has_kitty_include(&updated));

        // Running a second time is a no-op.
        let second = apply_text_config(&path, KITTY_LINE, has_kitty_include).unwrap();
        assert!(second.is_none());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), updated);

        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn cosmic_term_setup_sets_dark_scheme() {
        let dir = unique_temp_dir("cosmic-term");
        let cfg =
            Config::with_custom_path(COSMIC_TERM_APP_ID, COSMIC_TERM_VERSION, dir.clone()).unwrap();

        assert_eq!(current_cosmic_term_theme(&cfg).unwrap(), "COSMIC Dark");
        set_cosmic_term_theme(&cfg).unwrap();
        assert_eq!(current_cosmic_term_theme(&cfg).unwrap(), "cosmic-hue");

        let _ = std::fs::remove_dir_all(dir);
    }
}
