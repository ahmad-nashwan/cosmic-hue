//! Turns an image into a `Palette`: the colors every target (Ghostty, COSMIC, ...) reads from.
//!
//! Targets only ever see our own `Palette` type, never the color library directly.
//! That way we can swap the color engine later without touching any target.

use image::imageops::FilterType;
use material_colors::{
    color::Rgb,
    hct::Hct,
    quantize::{Quantizer, QuantizerCelebi},
    score::Score,
    theme::ThemeBuilder,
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

    // Group the pixels into at most 128 colors, then rank them: colors that cover a lot
    // of the image and are distinct from each other come first.
    // `filter: false` keeps dark or dull colors too, since they're part of the picture.
    let quantized = QuantizerCelebi::quantize(&pixels, 128);
    let ranked = Score::score(&quantized.color_to_count, Some(6), None, Some(false));

    // The top color drives Material You's scheme (accent, text, selection...).
    let s = ThemeBuilder::with_source(ranked[0]).build().schemes.dark;

    Ok(Palette {
        ansi: terminal_colors(&s, &ranked),
        primary: s.primary,
        secondary: s.secondary,
        tertiary: s.tertiary,
        primary_container: s.primary_container,
        background: neutral(5.0),
        foreground: s.on_surface,
        muted: s.outline,
        error: s.error,
    })
}

/// Builds the 16 terminal colors from colors that really appear in the wallpaper.
///
/// History, so nobody repeats it: fixed red/green/blue hues clashed with strong
/// wallpapers; Material's own roles added a "contrast" hue (yellow on a red wallpaper);
/// forcing high colorfulness looked neon. Picture colors, softened, looked best.
fn terminal_colors(s: &material_colors::scheme::Scheme, ranked: &[Rgb]) -> [Rgb; 16] {
    // Ranked image colors, padded with neighbors of the main hue if the image has few colors.
    let main = Hct::new(s.primary);
    let pick = |i: usize| {
        ranked
            .get(i)
            .copied()
            .unwrap_or_else(|| Hct::from(main.get_hue() + 20.0 * i as f64, 35.0, 70.0).into())
    };
    // Which picture color goes to which terminal slot. Blue (folders) gets the main color.
    let [blue, green, yellow, magenta, cyan] = [pick(0), pick(1), pick(2), pick(3), pick(4)];

    let normal = |c| soften(c, 72.0);
    let bright = |c| soften(c, 82.0);
    [
        neutral(20.0),        // 0 black: dark grey, visible on the background
        normal(s.error),      // 1 red: errors stay red
        normal(green),        // 2 green (bash prompt)
        normal(yellow),       // 3 yellow
        normal(blue),         // 4 blue (folders)
        normal(magenta),      // 5 magenta
        normal(cyan),         // 6 cyan
        s.on_surface_variant, // 7 white
        neutral(55.0),        // 8 bright black: comments / hints
        bright(s.error),      // 9
        bright(green),        // 10
        bright(yellow),       // 11
        bright(blue),         // 12
        bright(magenta),      // 13
        bright(cyan),         // 14
        s.on_surface,         // 15 bright white
    ]
}

/// Keeps the hue of `c`, sets its lightness (tone 0-100), and keeps colorfulness
/// (chroma) in a calm range: dull colors get a bit more, loud ones are toned down.
fn soften(c: Rgb, tone: f64) -> Rgb {
    let hct = Hct::new(c);
    let chroma = (hct.get_chroma() * 1.4).clamp(30.0, 40.0);
    Hct::from(hct.get_hue(), chroma, tone).into()
}

/// A near-grey at the given tone, so the background stays dark whatever the wallpaper.
fn neutral(tone: f64) -> Rgb {
    Hct::from(0.0, 0.0, tone).into()
}
