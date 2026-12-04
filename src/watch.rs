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

use notify::{RecursiveMode, Watcher};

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

/// Finds `source: Path("...")` in COSMIC's settings text and returns the path inside.
fn parse_source(text: &str) -> Option<PathBuf> {
    let start = text.find("source: Path(\"")? + "source: Path(\"".len();
    let len = text[start..].find("\")")?;
    Some(PathBuf::from(&text[start..start + len]))
}

/// Runs forever: applies the current wallpaper once, then again every time it changes.
/// `apply` is the function that themes all targets (it lives in main.rs).
pub fn run(apply: impl Fn(&Path)) -> Result<(), notify::Error> {
    let mut last: Option<PathBuf> = None;
    let mut check = || match current_wallpaper() {
        // Only re-theme when the wallpaper really changed: COSMIC often writes the
        // file several times in a row, and we don't want to do the work each time.
        Some(path) if last.as_ref() != Some(&path) => {
            println!("wallpaper: {}", path.display());
            apply(&path);
            last = Some(path);
        }
        Some(_) => {}
        None => eprintln!("wallpaper is not a single image file, skipping"),
    };

    check();

    // The watcher sends events into this channel; we read them in the loop below.
    let (tx, rx) = mpsc::channel();
    let mut watcher = notify::recommended_watcher(tx)?;
    // Watch the folder, not the file: COSMIC replaces the file (write + rename),
    // and a watch on the old file would stop working after the first change.
    watcher.watch(&background_dir(), RecursiveMode::NonRecursive)?;
    println!("watching for wallpaper changes (Ctrl+C to stop)");

    while rx.recv().is_ok() {
        // Wait a moment and swallow the burst of events from one save, then check once.
        std::thread::sleep(Duration::from_millis(200));
        while rx.try_recv().is_ok() {}
        check();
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
}
