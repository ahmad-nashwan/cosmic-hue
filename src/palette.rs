//! Turns an image into a `Palette`: the colors every target (Ghostty, COSMIC, ...) reads from.
//!
//! Targets only ever see our own `Palette` type, never the color library directly.
//! That way we can swap the color engine later without touching any target.

use image::imageops::FilterType;
use material_colors::{
    blend::harmonize, color::Rgb, hct::Hct, image::extract_color, theme::ThemeBuilder,
};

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
        ansi: terminal_colors(&s, s.primary),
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
/// Material You only gives us "accent" colors, but terminals need a red that still looks
/// red, a green that looks green, etc. So we start from fixed hues and then `harmonize`
/// each one: it nudges the hue a little toward the wallpaper's main color, so the reds
/// and greens fit the wallpaper's mood without stopping being red or green.
fn terminal_colors(s: &material_colors::scheme::Scheme, source: Rgb) -> [Rgb; 16] {
    // Hues are in degrees on the HCT color wheel (Material's color space).
    const HUES: [f64; 6] = [25.0, 140.0, 85.0, 265.0, 330.0, 195.0]; // red green yellow blue magenta cyan

    // chroma = how colorful, tone = how light (0 black .. 100 white).
    // Light-ish tones so they're readable on a dark background.
    let color = |hue: f64, tone: f64| harmonize(Rgb::from(Hct::from(hue, 50.0, tone)), source);

    let mut ansi = [s.background; 16];
    ansi[0] = s.surface_container_high; // black: a bit lighter than the background so it's visible
    ansi[8] = s.outline; // bright black: used for comments / hints
    ansi[7] = s.on_surface_variant; // white
    ansi[15] = s.on_surface; // bright white
    for (i, hue) in HUES.iter().enumerate() {
        ansi[i + 1] = color(*hue, 70.0); // normal
        ansi[i + 9] = color(*hue, 80.0); // bright
    }
    ansi
}
