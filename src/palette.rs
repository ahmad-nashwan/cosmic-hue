//! Turns an image into a `Palette`: the colors every target (Ghostty, COSMIC, ...) reads from.
//!
//! Targets only ever see our own `Palette` type, never the color library directly.
//! That way we can swap the color engine later without touching any target.

use image::imageops::FilterType;
use material_colors::{color::Rgb, hct::Hct, image::extract_color, theme::ThemeBuilder};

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
/// wallpaper. Material's accents are pale pastels at almost the same lightness as the
/// text, though, so the prompt, folders and text blended together. `rich` keeps each
/// accent's hue but makes it more colorful and a bit darker than the text.
/// (An earlier "classic" version with fixed red/green/blue hues is in git history.)
fn terminal_colors(s: &material_colors::scheme::Scheme) -> [Rgb; 16] {
    let normal = |c| rich(c, 74.0);
    let bright = |c| rich(c, 84.0);
    [
        s.surface_container_high,      // 0 black: a bit lighter than the background
        normal(s.error),               // 1 red
        normal(s.tertiary),            // 2 green
        normal(s.secondary),           // 3 yellow
        normal(s.primary),             // 4 blue
        normal(s.tertiary_fixed_dim),  // 5 magenta
        normal(s.secondary_fixed_dim), // 6 cyan
        s.on_surface_variant,          // 7 white
        s.outline,                     // 8 bright black: comments / hints
        bright(s.error),               // 9
        bright(s.tertiary),            // 10
        bright(s.secondary),           // 11
        bright(s.primary),             // 12
        bright(s.tertiary_fixed_dim),  // 13
        bright(s.secondary_fixed_dim), // 14
        s.on_surface,                  // 15 bright white
    ]
}

/// Same hue as `c`, but at least this colorful, at the given lightness (tone 0-100).
const MIN_CHROMA: f64 = 55.0;

fn rich(c: Rgb, tone: f64) -> Rgb {
    let hct = Hct::new(c);
    Hct::from(hct.get_hue(), hct.get_chroma().max(MIN_CHROMA), tone).into()
}
