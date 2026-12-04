mod config;
mod palette;
mod targets;
mod watch;

use std::io::IsTerminal;
use std::path::Path;

use material_colors::color::Rgb;

const USAGE: &str = "usage:
  cosmic-hue watch           follow your COSMIC wallpaper and re-theme when it changes
  cosmic-hue apply <image>   theme your apps from an image (for other wallpaper pickers)
  cosmic-hue show <image>    just print the colors it would pick

settings: ~/.config/cosmic-hue/config.toml (optional), e.g.
  prompt = \"main\"   # prompt gets the wallpaper's main color (default: \"second\")";

fn main() {
    let args: Vec<String> = std::env::args().collect();

    // Match on (command, image path) together. `cmd @ (...)` means "only these words, and call it cmd".
    let ok = match (args.get(1).map(String::as_str), args.get(2)) {
        (Some("watch"), None) => match watch::run(|path| {
            apply(path);
        }) {
            Ok(()) => true,
            Err(e) => {
                eprintln!("could not watch the COSMIC wallpaper: {e}");
                false
            }
        },
        (Some("apply"), Some(path)) => apply(Path::new(path)),
        (Some("show"), Some(path)) => show_colors(Path::new(path)),
        _ => {
            eprintln!("{USAGE}");
            false
        }
    };
    if !ok {
        std::process::exit(1);
    }
}

/// Picks colors from the image and runs every target. Returns false if anything failed.
/// One target failing doesn't stop the others.
fn apply(path: &Path) -> bool {
    let Some(palette) = load(path) else {
        return false;
    };
    let mut ok = true;
    for target in targets::all() {
        if let Err(e) = target.apply(&palette) {
            eprintln!("{}: failed: {e}", target.name());
            ok = false;
        }
    }
    ok
}

fn show_colors(path: &Path) -> bool {
    let Some(palette) = load(path) else {
        return false;
    };
    print_palette(&path.display().to_string(), &palette);
    true
}

/// Builds the palette, printing a friendly message if the image can't be read.
fn load(path: &Path) -> Option<palette::Palette> {
    match palette::from_image(path, &config::load()) {
        Ok(p) => Some(p),
        Err(e) => {
            eprintln!("could not read {}: {e}", path.display());
            None
        }
    }
}

fn print_palette(path: &str, p: &palette::Palette) {
    println!("colors picked from {path}:\n");
    show("primary", p.primary);
    show("secondary", p.secondary);
    show("tertiary", p.tertiary);
    show("primary_container", p.primary_container);
    show("background", p.background);
    show("foreground", p.foreground);
    show("muted", p.muted);
    show("error", p.error);
    println!("\nterminal colors (0-15):");
    for (i, c) in p.ansi.iter().enumerate() {
        show(&i.to_string(), *c);
    }
}

/// Prints a colored block using "truecolor" escape codes, then the name and hex value.
/// The block is skipped when output isn't a terminal (piped into a file, another program, ...).
fn show(name: &str, c: Rgb) {
    let block = if std::io::stdout().is_terminal() {
        format!("\x1b[48;2;{};{};{}m      \x1b[0m", c.red, c.green, c.blue)
    } else {
        "-".repeat(6)
    };
    println!("  {block}  {name:<18} {}", palette::hex(c));
}
