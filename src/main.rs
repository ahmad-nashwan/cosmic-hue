mod config;
mod palette;
mod setup;
mod targets;
mod watch;

use std::io::IsTerminal;
use std::path::Path;

use material_colors::color::Rgb;

const USAGE: &str = "usage:
  cosmic-hue watch           follow your COSMIC wallpaper and re-theme when it changes
  cosmic-hue apply <image>   theme your apps from an image (for other wallpaper pickers)
  cosmic-hue show <image>    just print the colors it would pick
  cosmic-hue setup           interactively enable theming in your installed terminals
  cosmic-hue config          open the settings file (creates it the first time)
  cosmic-hue --version       print the version
  cosmic-hue --help          show this help

settings: ~/.config/cosmic-hue/config.toml (run `cosmic-hue config` to create/edit)
  accent, prompt, background, [targets] (cosmic, ghostty, cosmic-term, kitty)";

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let arg_refs: Vec<&str> = args.iter().skip(1).map(String::as_str).collect();

    let ok = match arg_refs.as_slice() {
        ["-h" | "--help"] => {
            println!("{USAGE}");
            true
        }
        ["-V" | "--version"] => {
            println!("cosmic-hue {}", env!("CARGO_PKG_VERSION"));
            true
        }
        ["watch"] => match watch::run(apply) {
            Ok(()) => true,
            Err(e) => {
                eprintln!("could not watch the COSMIC wallpaper: {e}");
                false
            }
        },
        ["setup"] => setup::run(),
        ["config"] => edit_config(),
        ["apply", path] => apply(Path::new(path)),
        ["show", path] => show_colors(Path::new(path)),
        _ => {
            eprintln!("{USAGE}");
            false
        }
    };
    if !ok {
        std::process::exit(1);
    }
}

/// Creates the settings file if needed, then opens it in the user's editor:
/// $VISUAL or $EDITOR if set (e.g. nano, runs in this terminal), else the desktop's
/// default app for text files.
fn edit_config() -> bool {
    let path = config::path();
    if !path.exists() {
        let created = std::fs::create_dir_all(config::dir())
            .and_then(|_| std::fs::write(&path, config::TEMPLATE));
        if let Err(e) = created {
            eprintln!("could not create {}: {e}", path.display());
            return false;
        }
        println!("created {}", path.display());
    }

    let editor = ["VISUAL", "EDITOR"]
        .iter()
        .filter_map(|var| std::env::var(var).ok())
        .find(|v| !v.trim().is_empty());
    // An editor variable may include flags, like "code --wait": first word is the program.
    let status = match &editor {
        Some(cmd) => {
            let mut words = cmd.split_whitespace();
            let program = words.next().unwrap_or_default();
            std::process::Command::new(program)
                .args(words)
                .arg(&path)
                .status()
        }
        None => std::process::Command::new("xdg-open").arg(&path).status(),
    };
    match status {
        Ok(s) if s.success() => true,
        _ => {
            eprintln!(
                "could not open an editor; edit this file by hand: {}",
                path.display()
            );
            false
        }
    }
}

/// Picks colors from the image and runs every enabled target. Returns false if anything failed.
/// One target failing doesn't stop the others.
fn apply(path: &Path) -> bool {
    let cfg = config::load();
    let Some(palette) = load(path, &cfg) else {
        return false;
    };
    let mut ok = true;
    for target in targets::all() {
        if !cfg.targets.is_enabled(target.name()) {
            continue;
        }
        if let Err(e) = target.apply(&palette) {
            eprintln!("{}: failed: {e}", target.name());
            ok = false;
        }
    }
    ok
}

fn show_colors(path: &Path) -> bool {
    let cfg = config::load();
    let Some(palette) = load(path, &cfg) else {
        return false;
    };
    print_palette(&path.display().to_string(), &palette);
    true
}

/// Builds the palette, printing a friendly message if the image can't be read.
fn load(path: &Path, cfg: &config::Config) -> Option<palette::Palette> {
    match palette::from_image(path, cfg) {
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
    show("primary_light", p.primary_light);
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
