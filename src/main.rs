mod palette;
mod targets;

use std::io::IsTerminal;

use material_colors::color::Rgb;

const USAGE: &str = "usage:
  cosmic-hue apply <image>   theme your apps from an image
  cosmic-hue show <image>    just print the colors it would pick";

fn main() {
    let args: Vec<String> = std::env::args().collect();

    // Match on (command, image path) together. `cmd @ (...)` means "only these words, and call it cmd".
    let (command, path) = match (args.get(1).map(String::as_str), args.get(2)) {
        (Some(cmd @ ("apply" | "show")), Some(path)) => (cmd, path.as_str()),
        _ => {
            eprintln!("{USAGE}");
            std::process::exit(1);
        }
    };

    let palette = match palette::from_image(path) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("could not read {path}: {e}");
            std::process::exit(1);
        }
    };

    if command == "show" {
        print_palette(path, &palette);
        return;
    }

    // apply: run every target. One target failing doesn't stop the others.
    let mut failed = false;
    for target in targets::all() {
        if let Err(e) = target.apply(&palette) {
            eprintln!("{}: failed: {e}", target.name());
            failed = true;
        }
    }
    if failed {
        std::process::exit(1);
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
