//! Targets: one module per app that cosmic-hue can theme.
//!
//! To support a new app (kitty, COSMIC Terminal, ...):
//!   1. add a file here, e.g. `kitty.rs`, with a struct that implements `Target`
//!   2. add it to the list in `all()`
//!
//! Nothing else in cosmic-hue needs to change.

mod cosmic;
mod cosmic_term;
mod ghostty;
mod kitty;

use std::error::Error;
use std::path::PathBuf;

use crate::palette::Palette;

/// Something cosmic-hue can apply a palette to.
pub trait Target {
    /// Short name shown in messages, e.g. "ghostty".
    fn name(&self) -> &'static str;

    /// Write the palette into the app's config and ask the app to reload.
    /// `Box<dyn Error>` means "any kind of error": file errors, command errors, etc.
    fn apply(&self, palette: &Palette) -> Result<(), Box<dyn Error>>;
}

/// Every target cosmic-hue knows about.
pub fn all() -> Vec<Box<dyn Target>> {
    vec![
        Box::new(cosmic::Cosmic),
        Box::new(cosmic_term::CosmicTerm),
        Box::new(ghostty::Ghostty),
        Box::new(kitty::Kitty),
    ]
}

/// `~/.config`, or `$XDG_CONFIG_HOME` if the user set it.
pub fn config_dir() -> PathBuf {
    match std::env::var_os("XDG_CONFIG_HOME") {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config"),
    }
}

/// Writes a file "atomically": first to a temporary file, then renamed into place.
/// An app reloading at the same moment never sees a half-written file.
pub fn write_atomic(path: &std::path::Path, contents: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, contents)?;
    std::fs::rename(&tmp, path)
}
