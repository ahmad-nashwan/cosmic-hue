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
}

/// Reads the image at `path` and builds a dark-mode palette from it.
pub fn from_image(path: &str) -> Result<Palette, image::ImageError> {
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
