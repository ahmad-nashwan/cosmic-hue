//! `cosmic-hue watch`: re-theme everything whenever the COSMIC wallpaper changes.
//!
//! COSMIC stores the wallpaper in a small text file:
//!   ~/.config/cosmic/com.system76.CosmicBackground/v1/all
//! which contains a line like:
//!   source: Path("/home/me/Pictures/cloud.jpg"),
//!
//! We ask Linux to tell us when that folder changes (inotify, through the `notify`
//! crate), read the new path, and run every target.
//!
//! Known limits (for later):
//! - only the "all monitors" wallpaper; per-monitor wallpapers are ignored
//! - a slideshow (a folder as wallpaper) is skipped, since we can't tell which image is showing

use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

use notify::{EventKind, RecursiveMode, Watcher};

use crate::targets::config_dir;

/// Folder COSMIC writes its wallpaper settings into.
fn background_dir() -> PathBuf {
    config_dir().join("cosmic/com.system76.CosmicBackground/v1")
}

/// Reads the current wallpaper path from COSMIC's settings, if it is a single image.
pub fn current_wallpaper() -> Option<PathBuf> {
    let text = std::fs::read_to_string(background_dir().join("all")).ok()?;
    let path = parse_source(&text)?;
    if path.is_file() { Some(path) } else { None }
}

/// Finds `source: Path("...")` in COSMIC's RON settings text and returns the unescaped path.
fn parse_source(text: &str) -> Option<PathBuf> {
    const PREFIX: &str = "source: Path(\"";
    let start = text.find(PREFIX)? + PREFIX.len();
    let mut path = String::new();
    let mut chars = text[start..].chars();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => return Some(PathBuf::from(path)),
            '\\' => match chars.next()? {
                'n' => path.push('\n'),
                'r' => path.push('\r'),
                't' => path.push('\t'),
                other => path.push(other),
            },
            other => path.push(other),
        }
    }
    None
}

/// Runs forever: applies the current wallpaper once, then again every time it changes.
/// `apply` returns `true` when every enabled target succeeded; failed runs are not
/// cached so a later event can retry them.
pub fn run(apply: impl Fn(&Path) -> bool) -> Result<(), notify::Error> {
    let mut last: Option<PathBuf> = None;
    let mut warned_non_image = false;
    // `force` re-themes even if the wallpaper didn't change (used when settings change).
    let mut check = |force: bool| match current_wallpaper() {
        // Only re-theme when the wallpaper really changed: COSMIC often writes the
        // file several times in a row, and we don't want to do the work each time.
        Some(path) if force || last.as_ref() != Some(&path) => {
            warned_non_image = false;
            println!("wallpaper: {}", path.display());
            if apply(&path) {
                last = Some(path);
            } else {
                last = None;
            }
        }
        Some(_) => {
            warned_non_image = false;
        }
        None => {
            last = None;
            if !warned_non_image {
                eprintln!("wallpaper is not a single image file, skipping");
                warned_non_image = true;
            }
        }
    };

    check(false);

    // The watcher sends events into this channel; we read them in the loop below.
    let (tx, rx) = mpsc::channel();
    let mut watcher = notify::recommended_watcher(tx)?;
    // Watch the folder, not the file: COSMIC replaces the file (write + rename),
    // and a watch on the old file would stop working after the first change.
    let bg_dir = background_dir();
    std::fs::create_dir_all(&bg_dir).ok();
    watcher.watch(&bg_dir, RecursiveMode::NonRecursive)?;
    // Also watch our own settings folder, so editing config.toml applies right away.
    let settings = crate::config::dir();
    std::fs::create_dir_all(&settings).ok();
    watcher.watch(&settings, RecursiveMode::NonRecursive)?;
    println!("watching for wallpaper and settings changes (Ctrl+C to stop)");

    // Each message is a `Result<Event>`. Linux also reports plain *reads* of a file
    // ("access" events); we read these files ourselves, so reacting to reads would loop
    // forever. Only real changes count.
    let is_change = |msg: &notify::Result<notify::Event>| {
        msg.as_ref()
            .is_ok_and(|e| !matches!(e.kind, EventKind::Access(_)))
    };
    let is_settings = |msg: &notify::Result<notify::Event>| {
        msg.as_ref()
            .is_ok_and(|e| e.paths.iter().any(|p| p.starts_with(&settings)))
    };
    while let Ok(msg) = rx.recv() {
        if !is_change(&msg) {
            continue;
        }
        // Wait a moment and swallow the burst of events from one save, then check once.
        std::thread::sleep(Duration::from_millis(200));
        let mut force = is_settings(&msg);
        while let Ok(more) = rx.try_recv() {
            force |= is_change(&more) && is_settings(&more);
        }
        check(force);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_path_from_cosmic_settings() {
        let text = "(\n    output: \"all\",\n    source: Path(\"/home/me/cloud.jpg\"),\n)";
        assert_eq!(
            parse_source(text),
            Some(PathBuf::from("/home/me/cloud.jpg"))
        );
    }

    #[test]
    fn ignores_solid_colors() {
        let text = "(\n    source: Color(Single((0.1, 0.2, 0.3))),\n)";
        assert_eq!(parse_source(text), None);
    }

    #[test]
    fn handles_escaped_quotes_and_backslashes_in_path() {
        let text = r#"source: Path("/home/me/\"quoted\"\\pic.jpg"),"#;
        assert_eq!(
            parse_source(text),
            Some(PathBuf::from("/home/me/\"quoted\"\\pic.jpg"))
        );
    }
}
