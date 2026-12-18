//! COSMIC Terminal: writes a `cosmic-hue` color scheme into COSMIC Terminal's config.
//!
//! COSMIC Terminal stores custom dark schemes in:
//!   ~/.config/cosmic/com.system76.CosmicTerm/v1/color_schemes_dark
//!
//! We update (or add) an entry named `"cosmic-hue"` while leaving all other user schemes
//! untouched. Select `cosmic-hue` once in COSMIC Terminal (View → Settings → Appearance →
//! Color scheme), and running windows pick up future updates live via `cosmic-config`.

use std::collections::BTreeMap;
use std::error::Error;

use cosmic_config::{Config, ConfigGet, ConfigSet};
use serde::{Deserialize, Serialize};

use super::Target;
use crate::palette::{Palette, hex};

const APP_ID: &str = "com.system76.CosmicTerm";
const CONFIG_VERSION: u64 = 1;
const KEY_DARK_SCHEMES: &str = "color_schemes_dark";
const SCHEME_NAME: &str = "cosmic-hue";

pub struct CosmicTerm;

impl Target for CosmicTerm {
    fn name(&self) -> &'static str {
        "cosmic-term"
    }

    fn apply(&self, p: &Palette) -> Result<(), Box<dyn Error>> {
        let cfg = Config::new(APP_ID, CONFIG_VERSION)?;
        apply_to_config(&cfg, p)?;
        println!("cosmic-term: updated \"{SCHEME_NAME}\" color scheme");
        Ok(())
    }
}

/// Inserts or updates the `"cosmic-hue"` scheme inside `color_schemes_dark`.
fn apply_to_config(cfg: &Config, p: &Palette) -> Result<(), cosmic_config::Error> {
    // When neither a user file nor a `/usr/share/cosmic` default exists yet, `cosmic-config`
    // returns `NotFound` or `NoConfigDirectory` (i.e. `!e.is_err()`). Start with an empty map.
    let mut schemes: BTreeMap<u64, ColorScheme> = match cfg.get(KEY_DARK_SCHEMES) {
        Ok(map) => map,
        Err(e) if !e.is_err() => BTreeMap::new(),
        Err(e) => return Err(e),
    };

    // Reuse the existing slot if `"cosmic-hue"` is already present; otherwise pick the next free id.
    let id = schemes
        .iter()
        .find(|(_, s)| s.name == SCHEME_NAME)
        .map(|(id, _)| *id)
        .unwrap_or_else(|| schemes.keys().next_back().map_or(1, |max| max + 1));

    schemes.insert(id, build_scheme(p));
    cfg.set(KEY_DARK_SCHEMES, schemes)?;
    Ok(())
}

fn build_scheme(p: &Palette) -> ColorScheme {
    ColorScheme {
        name: SCHEME_NAME.to_string(),
        foreground: Some(hex(p.foreground)),
        background: Some(hex(p.background)),
        cursor: Some(hex(p.primary)),
        bright_foreground: Some(hex(p.ansi[15])),
        dim_foreground: Some(hex(p.muted)),
        normal: ColorSchemeAnsi {
            black: Some(hex(p.ansi[0])),
            red: Some(hex(p.ansi[1])),
            green: Some(hex(p.ansi[2])),
            yellow: Some(hex(p.ansi[3])),
            blue: Some(hex(p.ansi[4])),
            magenta: Some(hex(p.ansi[5])),
            cyan: Some(hex(p.ansi[6])),
            white: Some(hex(p.ansi[7])),
        },
        bright: ColorSchemeAnsi {
            black: Some(hex(p.ansi[8])),
            red: Some(hex(p.ansi[9])),
            green: Some(hex(p.ansi[10])),
            yellow: Some(hex(p.ansi[11])),
            blue: Some(hex(p.ansi[12])),
            magenta: Some(hex(p.ansi[13])),
            cyan: Some(hex(p.ansi[14])),
            white: Some(hex(p.ansi[15])),
        },
        dim: ColorSchemeAnsi::default(),
    }
}

/// COSMIC Terminal serializes `Option<HexColor>` directly as `"#rrggbb"` (without `Some(...)`),
/// omitting fields that are `None`. These helpers match `pop-os/cosmic-term`'s exact schema.
fn de_color_opt<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    String::deserialize(deserializer).map(Some)
}

fn ser_color_opt<S>(value: &Option<String>, serializer: S) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    use serde::ser::Error as _;
    match value {
        Some(s) => s.serialize(serializer),
        None => Err(S::Error::custom("ser_color_opt called with None")),
    }
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
struct ColorSchemeAnsi {
    #[serde(
        deserialize_with = "de_color_opt",
        serialize_with = "ser_color_opt",
        skip_serializing_if = "Option::is_none"
    )]
    black: Option<String>,
    #[serde(
        deserialize_with = "de_color_opt",
        serialize_with = "ser_color_opt",
        skip_serializing_if = "Option::is_none"
    )]
    red: Option<String>,
    #[serde(
        deserialize_with = "de_color_opt",
        serialize_with = "ser_color_opt",
        skip_serializing_if = "Option::is_none"
    )]
    green: Option<String>,
    #[serde(
        deserialize_with = "de_color_opt",
        serialize_with = "ser_color_opt",
        skip_serializing_if = "Option::is_none"
    )]
    yellow: Option<String>,
    #[serde(
        deserialize_with = "de_color_opt",
        serialize_with = "ser_color_opt",
        skip_serializing_if = "Option::is_none"
    )]
    blue: Option<String>,
    #[serde(
        deserialize_with = "de_color_opt",
        serialize_with = "ser_color_opt",
        skip_serializing_if = "Option::is_none"
    )]
    magenta: Option<String>,
    #[serde(
        deserialize_with = "de_color_opt",
        serialize_with = "ser_color_opt",
        skip_serializing_if = "Option::is_none"
    )]
    cyan: Option<String>,
    #[serde(
        deserialize_with = "de_color_opt",
        serialize_with = "ser_color_opt",
        skip_serializing_if = "Option::is_none"
    )]
    white: Option<String>,
}

impl ColorSchemeAnsi {
    fn is_empty(&self) -> bool {
        self.black.is_none()
            && self.red.is_none()
            && self.green.is_none()
            && self.yellow.is_none()
            && self.blue.is_none()
            && self.magenta.is_none()
            && self.cyan.is_none()
            && self.white.is_none()
    }
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
struct ColorScheme {
    name: String,
    #[serde(
        deserialize_with = "de_color_opt",
        serialize_with = "ser_color_opt",
        skip_serializing_if = "Option::is_none"
    )]
    foreground: Option<String>,
    #[serde(
        deserialize_with = "de_color_opt",
        serialize_with = "ser_color_opt",
        skip_serializing_if = "Option::is_none"
    )]
    background: Option<String>,
    #[serde(
        deserialize_with = "de_color_opt",
        serialize_with = "ser_color_opt",
        skip_serializing_if = "Option::is_none"
    )]
    cursor: Option<String>,
    #[serde(
        deserialize_with = "de_color_opt",
        serialize_with = "ser_color_opt",
        skip_serializing_if = "Option::is_none"
    )]
    bright_foreground: Option<String>,
    #[serde(
        deserialize_with = "de_color_opt",
        serialize_with = "ser_color_opt",
        skip_serializing_if = "Option::is_none"
    )]
    dim_foreground: Option<String>,
    #[serde(skip_serializing_if = "ColorSchemeAnsi::is_empty")]
    normal: ColorSchemeAnsi,
    #[serde(skip_serializing_if = "ColorSchemeAnsi::is_empty")]
    bright: ColorSchemeAnsi,
    #[serde(skip_serializing_if = "ColorSchemeAnsi::is_empty")]
    dim: ColorSchemeAnsi,
}

#[cfg(test)]
mod tests {
    use super::*;
    use material_colors::color::Rgb;

    fn sample_palette(primary: Rgb) -> Palette {
        let c = |v: u8| Rgb::new(v, v, v);
        Palette {
            primary,
            primary_light: primary,
            secondary: c(0x40),
            tertiary: c(0x60),
            primary_container: c(0x30),
            background: Rgb::new(0x10, 0x11, 0x12),
            foreground: Rgb::new(0xee, 0xee, 0xee),
            muted: Rgb::new(0x77, 0x77, 0x77),
            error: Rgb::new(0xff, 0x55, 0x55),
            ansi: [
                c(0),
                c(1),
                c(2),
                c(3),
                c(4),
                c(5),
                c(6),
                c(7),
                c(8),
                c(9),
                c(10),
                c(11),
                c(12),
                c(13),
                c(14),
                c(15),
            ],
        }
    }

    fn unique_temp_dir(label: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "cosmic-hue-term-test-{label}-{}-{nanos}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn works_from_empty_config_dir() {
        let root = unique_temp_dir("empty");
        let cfg = Config::with_custom_path(APP_ID, CONFIG_VERSION, root.clone()).unwrap();

        apply_to_config(&cfg, &sample_palette(Rgb::new(0x11, 0x22, 0x33))).unwrap();

        let saved: BTreeMap<u64, ColorScheme> = cfg.get(KEY_DARK_SCHEMES).unwrap();
        assert_eq!(saved.len(), 1);
        assert_eq!(saved[&1].name, "cosmic-hue");
        assert_eq!(saved[&1].cursor.as_deref(), Some("#112233"));

        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn inserts_and_updates_without_clobbering_existing_schemes() {
        let root = unique_temp_dir("upsert");
        let cfg = Config::with_custom_path(APP_ID, CONFIG_VERSION, root.clone()).unwrap();

        // Seed an existing custom user scheme at id 1.
        let mut existing = BTreeMap::new();
        existing.insert(
            1u64,
            ColorScheme {
                name: "My Custom".to_string(),
                foreground: Some("#ffffff".to_string()),
                ..Default::default()
            },
        );
        cfg.set(KEY_DARK_SCHEMES, existing).unwrap();

        // First apply adds `"cosmic-hue"` as id 2.
        apply_to_config(&cfg, &sample_palette(Rgb::new(0x11, 0x22, 0x33))).unwrap();
        // Second apply updates id 2 in place rather than adding id 3.
        apply_to_config(&cfg, &sample_palette(Rgb::new(0xaa, 0xbb, 0xcc))).unwrap();

        let saved: BTreeMap<u64, ColorScheme> = cfg.get(KEY_DARK_SCHEMES).unwrap();
        assert_eq!(saved.len(), 2);
        assert_eq!(saved[&1].name, "My Custom");
        assert_eq!(saved[&2].name, "cosmic-hue");
        assert_eq!(saved[&2].cursor.as_deref(), Some("#aabbcc"));
        assert_eq!(saved[&2].background.as_deref(), Some("#101112"));
        assert_eq!(saved[&2].normal.red.as_deref(), Some("#010101"));
        assert_eq!(saved[&2].bright.white.as_deref(), Some("#0f0f0f"));

        // Verify the RON file uses plain hex strings (matching cosmic-term's schema, not `Some(...)`).
        let raw = std::fs::read_to_string(
            root.join("cosmic")
                .join(APP_ID)
                .join("v1")
                .join(KEY_DARK_SCHEMES),
        )
        .unwrap();
        assert!(raw.contains("cursor: \"#aabbcc\""));
        assert!(!raw.contains("Some("));

        let _ = std::fs::remove_dir_all(root);
    }
}
