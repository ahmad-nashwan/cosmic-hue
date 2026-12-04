//! Turns an image into a `Palette`: the colors every target (Ghostty, COSMIC, ...) reads from.
//!
//! Targets only ever see our own `Palette` type, never the color library directly.
//! That way we can swap the color engine later without touching any target.

use image::imageops::FilterType;

use crate::config::{Background, Config, PromptColor};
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
pub fn from_image(path: &std::path::Path, config: &Config) -> Result<Palette, image::ImageError> {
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
        ansi: terminal_colors(&s, &ranked, config),
        primary: s.primary,
        secondary: s.secondary,
        tertiary: s.tertiary,
        primary_container: s.primary_container,
        background: background(config.background, Hct::new(s.primary).get_hue()),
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
fn terminal_colors(
    s: &material_colors::scheme::Scheme,
    ranked: &[Rgb],
    config: &Config,
) -> [Rgb; 16] {
    let [main, second, yellow, magenta, cyan] =
        pick_distinct(ranked, Hct::new(s.primary).get_hue());
    // Bash's prompt uses "green", `ls` shows folders in "blue". The setting decides which
    // of the two gets the wallpaper's main color.
    let (blue, green) = match config.prompt {
        PromptColor::Second => (main, second),
        PromptColor::Main => (second, main),
    };

    // Colors close to the error red get toned down, so errors stay the loudest red.
    let error_hue = Hct::new(s.error).get_hue();
    let normal = |c| apart_from_error(soften(c, 72.0), error_hue);
    let bright = |c| apart_from_error(soften(c, 82.0), error_hue);
    [
        neutral(20.0),         // 0 black: dark grey, visible on the background
        soften(s.error, 72.0), // 1 red: errors keep their full red
        normal(green),         // 2 green (bash prompt)
        normal(yellow),        // 3 yellow
        normal(blue),          // 4 blue (folders)
        normal(magenta),       // 5 magenta
        normal(cyan),          // 6 cyan
        s.on_surface_variant,  // 7 white
        neutral(55.0),         // 8 bright black: comments / hints
        soften(s.error, 82.0), // 9
        bright(green),         // 10
        bright(yellow),        // 11
        bright(blue),          // 12
        bright(magenta),       // 13
        bright(cyan),          // 14
        s.on_surface,          // 15 bright white
    ]
}

/// Chooses 5 picture colors for the terminal slots: blue (folders), green (bash prompt),
/// yellow, magenta, cyan, in that order.
///
/// Rules, learned from real wallpapers:
/// - near-grey colors are skipped: their "hue" is noise, softening them made random pastels
/// - the prompt must clearly differ from the folders (mostly-blue pictures made both blue)
/// - every other color must differ a bit from the ones already chosen
/// - if the picture runs out of colors, fill in by rotating the main hue around the wheel
fn pick_distinct(ranked: &[Rgb], main_hue: f64) -> [Rgb; 5] {
    const MIN_CHROMA: f64 = 8.0; // below this, a color is basically grey
    const PROMPT_GAP: f64 = 60.0; // degrees between folders and prompt
    const OTHER_GAP: f64 = 35.0; // degrees between any other two colors

    let far_enough = |hue: f64, chosen: &[Hct], gap: f64| {
        chosen.iter().all(|c| hue_distance(hue, c.get_hue()) >= gap)
    };

    let mut candidates: Vec<Hct> = ranked
        .iter()
        .map(|c| Hct::new(*c))
        .filter(|c| c.get_chroma() >= MIN_CHROMA)
        .collect();
    // Fallbacks: the main hue and rotations of it, in case the picture has too few colors.
    for offset in [0.0, 150.0, -150.0, 90.0, -90.0, 180.0, 45.0, -45.0] {
        candidates.push(Hct::from((main_hue + offset).rem_euclid(360.0), 35.0, 70.0));
    }

    let mut chosen: Vec<Hct> = Vec::new();
    for slot in 0..5 {
        let gap = if slot == 1 { PROMPT_GAP } else { OTHER_GAP };
        // First candidate that's far enough; if none is, take the next unused one anyway.
        let i = candidates
            .iter()
            .position(|c| far_enough(c.get_hue(), &chosen, gap))
            .unwrap_or(0);
        chosen.push(candidates.remove(i));
    }
    [0, 1, 2, 3, 4].map(|i| chosen[i].into())
}

/// Distance between two hues on the color wheel, 0-180 degrees.
fn hue_distance(a: f64, b: f64) -> f64 {
    let d = (a - b).rem_euclid(360.0);
    d.min(360.0 - d)
}

/// Keeps the hue of `c`, sets its lightness (tone 0-100), and keeps colorfulness
/// (chroma) in a calm range: dull colors get a bit more, loud ones are toned down.
/// Yellows and oranges look louder than other colors at the same chroma, so they get
/// a lower ceiling.
fn soften(c: Rgb, tone: f64) -> Rgb {
    let hct = Hct::new(c);
    let hue = hct.get_hue();
    let max = if (55.0..115.0).contains(&hue) {
        30.0
    } else {
        40.0
    };
    let chroma = (hct.get_chroma() * 1.4).clamp(26.0, max);
    Hct::from(hue, chroma, tone).into()
}
/// If `c` is within 30 degrees of the error color's hue, make it a dusty, less colorful
/// version (e.g. pink folders on a red wallpaper become dusty rose instead of error-red).
fn apart_from_error(c: Rgb, error_hue: f64) -> Rgb {
    let hct = Hct::new(c);
    if hue_distance(hct.get_hue(), error_hue) < 30.0 {
        Hct::from(hct.get_hue(), hct.get_chroma().min(22.0), hct.get_tone()).into()
    } else {
        c
    }
}

/// The terminal background for the chosen setting. All three are near-black so text
/// stays readable; they differ in how much of the wallpaper's hue shows.
fn background(setting: Background, hue: f64) -> Rgb {
    match setting {
        Background::Dark => neutral(5.0),
        Background::Tinted => Hct::from(hue, 6.0, 7.0).into(),
        Background::TintedStrong => Hct::from(hue, 12.0, 8.0).into(),
    }
}

/// A near-grey at the given tone, so the background stays dark whatever the wallpaper.
fn neutral(tone: f64) -> Rgb {
    Hct::from(0.0, 0.0, tone).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hue_distance_wraps_around() {
        assert_eq!(hue_distance(10.0, 350.0), 20.0);
        assert_eq!(hue_distance(90.0, 270.0), 180.0);
    }

    #[test]
    fn prompt_differs_from_folders_on_a_mostly_blue_picture() {
        // two blues and two greys, like the cloud wallpaper
        let blue1: Rgb = Hct::from(265.0, 20.0, 40.0).into();
        let blue2: Rgb = Hct::from(225.0, 20.0, 40.0).into();
        let grey: Rgb = Hct::from(120.0, 2.0, 40.0).into();
        let picked = pick_distinct(&[blue1, blue2, grey, grey], 265.0);
        let (folders, prompt) = (Hct::new(picked[0]), Hct::new(picked[1]));
        assert!(hue_distance(folders.get_hue(), prompt.get_hue()) >= 60.0);
    }
}
