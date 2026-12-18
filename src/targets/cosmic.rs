//! COSMIC desktop: updates the accent color in COSMIC's theme config.
//!
//! COSMIC stores two config folders per mode (dark and light):
//!   - `com.system76.CosmicTheme.{Dark,Light}.Builder`: the user's choices (accent,
//!     corner radii, spacing, frosted glass, gaps, ...)
//!   - `com.system76.CosmicTheme.{Dark,Light}`: the full derived theme built from
//!     those choices, which panels, windows, and COSMIC apps watch live.
//!
//! We load the user's existing builder so every customization stays intact, swap only
//! its `accent`, rebuild the full theme with `cosmic-theme` (the same way COSMIC
//! Settings does), and write both configs. Both dark and light themes are updated so
//! switching modes later already matches the current wallpaper.

use std::error::Error;

use cosmic_config::{Config, CosmicConfigEntry};
use cosmic_theme::{LIGHT_PALETTE, Theme, ThemeBuilder, palette::Srgb};
use material_colors::color::Rgb;

use super::Target;
use crate::palette::{Palette, hex};

pub struct Cosmic;

impl Target for Cosmic {
    fn name(&self) -> &'static str {
        "cosmic"
    }

    fn apply(&self, p: &Palette) -> Result<(), Box<dyn Error>> {
        let dark_builder = ThemeBuilder::dark_config()?;
        let dark_theme = Theme::dark_config()?;
        apply_mode(&dark_builder, &dark_theme, p.primary, true)?;

        let light_builder = ThemeBuilder::light_config()?;
        let light_theme = Theme::light_config()?;
        apply_mode(&light_builder, &light_theme, p.primary_light, false)?;

        println!(
            "cosmic: set accent to {} (light: {})",
            hex(p.primary),
            hex(p.primary_light)
        );
        Ok(())
    }
}

/// Updates `accent` in one COSMIC theme mode (dark or light), preserving all other
/// builder settings, then rebuilds and writes the derived `Theme`.
fn apply_mode(
    builder_cfg: &Config,
    theme_cfg: &Config,
    accent: Rgb,
    is_dark: bool,
) -> Result<(), cosmic_config::Error> {
    // `get_entry` returns `Err((errors, partial))` if any field fails to load; `partial`
    // still holds every readable user setting, so we keep it rather than resetting.
    let mut builder = ThemeBuilder::get_entry(builder_cfg).unwrap_or_else(|(_, b)| b);

    // `ThemeBuilder::default()` starts with the dark palette, so if no light palette
    // exists on disk yet, make sure the light theme stays light.
    if !is_dark && builder.palette.is_dark() {
        builder.palette = LIGHT_PALETTE.to_owned();
    }

    let srgb = to_srgb(accent);
    // Only write the `accent` key in the builder config so untouched keys stay as-is.
    builder.set_accent(builder_cfg, Some(srgb))?;

    let theme = builder.build();
    theme.write_entry(theme_cfg)?;
    Ok(())
}

/// Converts a 0–255 RGB color into `cosmic-theme`'s 0.0–1.0 `Srgb`.
fn to_srgb(c: Rgb) -> Srgb {
    Srgb::new(c.red, c.green, c.blue).into_format()
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmic_theme::{
        CornerRadii, DARK_THEME_BUILDER_ID, DARK_THEME_ID, LIGHT_THEME_BUILDER_ID, LIGHT_THEME_ID,
    };

    fn unique_temp_dir(label: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "cosmic-hue-test-{label}-{}-{nanos}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn dark_theme_updates_accent_and_preserves_builder_settings() {
        let root = unique_temp_dir("dark");
        let builder_cfg =
            Config::with_custom_path(DARK_THEME_BUILDER_ID, ThemeBuilder::VERSION, root.clone())
                .unwrap();
        let theme_cfg =
            Config::with_custom_path(DARK_THEME_ID, Theme::VERSION, root.clone()).unwrap();

        // Seed custom user settings in the builder before cosmic-hue runs.
        let mut initial = ThemeBuilder::dark();
        initial.gaps = (4, 12);
        initial.active_hint = 5;
        initial.frosted_panel = true;
        initial.corner_radii = CornerRadii::default();
        initial.write_entry(&builder_cfg).unwrap();

        let accent = Rgb::new(0x80, 0xc0, 0xff);
        apply_mode(&builder_cfg, &theme_cfg, accent, true).unwrap();

        let saved_builder = ThemeBuilder::get_entry(&builder_cfg).unwrap_or_else(|(_, b)| b);
        let saved_theme = Theme::get_entry(&theme_cfg).unwrap_or_else(|(_, t)| t);

        assert_eq!(saved_builder.gaps, (4, 12));
        assert_eq!(saved_builder.active_hint, 5);
        assert!(saved_builder.frosted_panel);
        assert_eq!(saved_builder.accent, Some(to_srgb(accent)));

        assert!(saved_theme.is_dark);
        assert_eq!(saved_theme.gaps, (4, 12));
        assert_eq!(saved_theme.active_hint, 5);
        assert!(saved_theme.frosted_panel);

        let actual_u8: Srgb<u8> = saved_theme.accent_color().color.into_format();
        assert_eq!(
            (actual_u8.red, actual_u8.green, actual_u8.blue),
            (0x80, 0xc0, 0xff)
        );

        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn light_theme_stays_light_from_empty_config() {
        let root = unique_temp_dir("light");
        let builder_cfg =
            Config::with_custom_path(LIGHT_THEME_BUILDER_ID, ThemeBuilder::VERSION, root.clone())
                .unwrap();
        let theme_cfg =
            Config::with_custom_path(LIGHT_THEME_ID, Theme::VERSION, root.clone()).unwrap();

        let accent = Rgb::new(0x20, 0x60, 0xa0);
        apply_mode(&builder_cfg, &theme_cfg, accent, false).unwrap();

        let saved_theme = Theme::get_entry(&theme_cfg).unwrap_or_else(|(_, t)| t);
        assert!(!saved_theme.is_dark);

        let actual_u8: Srgb<u8> = saved_theme.accent_color().color.into_format();
        assert_eq!(
            (actual_u8.red, actual_u8.green, actual_u8.blue),
            (0x20, 0x60, 0xa0)
        );

        let _ = std::fs::remove_dir_all(root);
    }
}
