//! Turns an image into a `Palette`: the colors every target (Ghostty, COSMIC, ...) reads from.
//!
//! Targets only ever see our own `Palette` type, never the color library directly.
//! That way we can swap the color engine later without touching any target.

use image::imageops::FilterType;
use material_colors::{color::Rgb, image::extract_color, theme::ThemeBuilder};

/// The colors cosmic-hue picked from a wallpaper.
pub struct Palette {
    pub primary: Rgb,           // main accent (COSMIC accent, cursor, prompt)
    pub secondary: Rgb,         // softer companion color
    pub tertiary: Rgb,          // contrasting highlight
    pub primary_container: Rgb, // darker accent, good for selections
    pub background: Rgb,        // terminal / window background
    pub foreground: Rgb,        // normal text
    pub muted: Rgb,             // comments, hints (Material calls it "outline")
    pub error: Rgb,             // errors, red-ish
    /// The 16 standard terminal colors (black, red, green, yellow, blue, magenta, cyan,
    /// white, then the "bright" version of each). Shared by every terminal target.
    pub ansi: [Rgb; 16],
}

/// Formats a color as `#rrggbb`, the format almost every config file uses.
pub fn hex(c: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", c.red, c.green, c.blue)
}

/// Reads the image at `path` and builds a dark-mode palette from it.
pub fn from_image(path: &std::path::Path) -> Result<Palette, image::ImageError> {
    // `?` means: if opening fails, stop here and return the error to the caller.
    let img = image::open(path)?;

    // Shrink to ~128px first. Fewer pixels = much faster, and the colors stay the same.
    let small = img.resize(128, 128, FilterType::Triangle).into_rgb8();

    // Turn the raw bytes into a list of colors the library understands.
    let pixels: Vec<Rgb> = small.pixels().map(|p| Rgb::new(p[0], p[1], p[2])).collect();

    // The Material You algorithm: find the best "source" color, then build a full scheme.
    let theme = ThemeBuilder::with_source(extract_color(&pixels)).build();
    let s = theme.schemes.dark;

    Ok(Palette {
        ansi: terminal_colors(&s),
        primary: s.primary,
        secondary: s.secondary,
        tertiary: s.tertiary,
        primary_container: s.primary_container,
        background: s.background,
        foreground: s.on_surface,
        muted: s.outline,
        error: s.error,
    })
}

/// Builds the 16 terminal colors.
///
/// Every color comes from the wallpaper's own scheme, so the terminal matches the
/// wallpaper completely. The trade-off: "green" is whatever soft color the wallpaper
/// suggests, not a true green. (An earlier "classic" version that kept real hues is in
/// git history, in case we bring it back as a setting.)
fn terminal_colors(s: &material_colors::scheme::Scheme) -> [Rgb; 16] {
    [
        // normal
        s.surface_container_high, // 0 black: a bit lighter than the background so it's visible
        s.error,                  // 1 red: errors stay red-ish, Material keeps it that way
        s.tertiary,               // 2 green
        s.secondary,              // 3 yellow
        s.primary,                // 4 blue
        s.tertiary_fixed_dim,     // 5 magenta
        s.secondary_fixed_dim,    // 6 cyan
        s.on_surface_variant,     // 7 white
        // bright: the same roles, one step lighter
        s.outline,                // 8 bright black: comments / hints
        s.on_error_container,     // 9
        s.tertiary_fixed,         // 10
        s.secondary_fixed,        // 11
        s.primary_fixed,          // 12
        s.on_tertiary_container,  // 13
        s.on_secondary_container, // 14
        s.on_surface,             // 15 bright white
    ]
}
