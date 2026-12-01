mod palette;

use std::io::IsTerminal;

use material_colors::color::Rgb;

fn main() {
    // For now: `cosmic-hue <image>`. A proper `apply` command comes next.
    let Some(path) = std::env::args().nth(1) else {
        eprintln!("usage: cosmic-hue <image>");
        std::process::exit(1);
    };

    let palette = match palette::from_image(&path) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("could not read {path}: {e}");
            std::process::exit(1);
        }
    };

    println!("colors picked from {path}:\n");
    show("primary", palette.primary);
    show("secondary", palette.secondary);
    show("tertiary", palette.tertiary);
    show("primary_container", palette.primary_container);
    show("background", palette.background);
    show("foreground", palette.foreground);
    show("muted", palette.muted);
    show("error", palette.error);
}

/// Prints a colored block using "truecolor" escape codes, then the name and hex value.
/// The block is skipped when output isn't a terminal (piped into a file, another program, ...).
fn show(name: &str, c: Rgb) {
    let block = if std::io::stdout().is_terminal() {
        format!("\x1b[48;2;{};{};{}m      \x1b[0m", c.red, c.green, c.blue)
    } else {
        "-".repeat(6)
    };
    println!("  {block}  {name:<18} #{:02x}{:02x}{:02x}", c.red, c.green, c.blue);
}
