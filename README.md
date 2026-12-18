# cosmic-hue

Wallpaper-based theming for the COSMIC desktop.

cosmic-hue follows your COSMIC wallpaper and applies matching colors to the COSMIC accent and to your terminals. Changes apply live, without logging out.

## What it does

cosmic-hue watches COSMIC's wallpaper setting. When it changes, it reads the image, picks a color palette from it, and applies that palette to:

- the COSMIC accent color (both dark and light mode)
- your terminal (COSMIC Terminal, Ghostty, kitty)

You can turn any of these off in the config file.

## How it works

1. It watches COSMIC's config folder for changes (using inotify) and reads the new wallpaper path when it changes.
2. It builds a palette from the image with the [material-colors](https://github.com/Aiving/material-colors) library. The terminal colors are picked from colors that actually appear in the wallpaper, softened so they stay readable.
3. It applies the palette to each enabled app. If one app fails, the others still get themed.

For the COSMIC accent, it loads your existing theme settings, changes only the accent, and rebuilds the theme the same way COSMIC Settings does. Your frosted glass, corner radii, gaps and spacing stay exactly as you set them.

## What it leaves alone

cosmic-hue never edits your main terminal config without asking. It writes its own separate theme files, and `cosmic-hue setup` only changes a terminal config if you say yes — saving a `.cosmic-hue.bak` backup first. If you don't like it, remove that one line (or restore the backup) and everything is back to normal.

| App | What cosmic-hue writes |
| --- | --- |
| COSMIC Terminal | a color scheme named `cosmic-hue`, added next to your existing schemes |
| Ghostty | `~/.config/ghostty/themes/cosmic-hue` |
| kitty | `~/.config/kitty/cosmic-hue.conf` |

Files are written atomically, so a terminal that reloads at the wrong moment never sees a half-written file.

## Requirements

- COSMIC desktop
- Linux on x86_64 or aarch64
- systemd, if you want it to start on login (without it you can run `cosmic-hue watch` yourself)
- Ghostty 1.2 or newer if you use Ghostty

## Install

```sh
curl -fsSL https://raw.githubusercontent.com/ahmad-nashwan/cosmic-hue/main/install.sh | bash
```

This puts `cosmic-hue` in `~/.local/bin`, sets up a systemd user service, starts it now and on every login, and asks if you want to set up terminal theming right away. Make sure `~/.local/bin` is in your `PATH`.

To build from source instead:

```sh
cargo install --path . --locked
cp contrib/cosmic-hue.service ~/.config/systemd/user/
systemctl --user enable --now cosmic-hue
```

## Terminal setup

The installer asks if you want to set this up right away. If you skipped it (or built from source), run:

```sh
cosmic-hue setup
```

It detects which terminals you have installed (COSMIC Terminal, Ghostty, kitty), shows the exact change for each one, asks `[y/N]`, and backs up any existing config file (`*.cosmic-hue.bak`) before editing it.

Or set it up by hand:

- COSMIC Terminal: View, Settings, Appearance, then set the dark color scheme to `cosmic-hue`
- Ghostty: add `theme = cosmic-hue` to `~/.config/ghostty/config`
- kitty: add `include cosmic-hue.conf` to `~/.config/kitty/kitty.conf`

After that, running terminals pick up every wallpaper change on their own.

## Usage

```sh
cosmic-hue watch           # follow your COSMIC wallpaper and settings live
cosmic-hue apply <image>   # theme everything from any image
cosmic-hue show <image>    # preview the picked colors in your terminal, changes nothing
cosmic-hue setup           # interactively enable theming in your terminals
cosmic-hue config          # open the settings file
```

`show` is a good way to see what a wallpaper will look like before you commit to it.

### Other wallpaper pickers

`watch` only follows COSMIC's own wallpaper setting. If you change wallpapers some other way, call `apply` from your picker. With waypaper, for example, put this in `~/.config/waypaper/config.ini`:

```ini
post_command = cosmic-hue apply "$wallpaper"
```

Any script works too:

```sh
cosmic-hue apply /path/to/wallpaper.jpg
```

## Settings

Run `cosmic-hue config` to create and open `~/.config/cosmic-hue/config.toml`. While `watch` is running, changes apply as soon as you save.

```toml
# Which wallpaper color the COSMIC accent uses:
#   "primary":   the wallpaper's main color (harmonious)
#   "secondary": a contrasting second color from the wallpaper (pops more)
accent = "primary"

# Which wallpaper color the shell prompt uses:
#   "secondary": folders get the wallpaper's primary color, the prompt gets a contrasting one
#   "primary":   the prompt gets the wallpaper's primary color, folders get the secondary one
prompt = "secondary"

# Terminal background:
#   "dark":          neutral near-black, works with every wallpaper
#   "tinted":        near-black with a hint of the wallpaper's color
#   "tinted-strong": a clearly colored dark background (navy, wine, ...)
background = "dark"

# Which apps cosmic-hue updates (set any to false to skip it):
[targets]
cosmic = true
ghostty = true
cosmic-term = true
kitty = true
```

A typo in this file, like `promt = "primary"`, is reported and the defaults are used, so it never stops your theming from working.

## Uninstall

```sh
systemctl --user disable --now cosmic-hue
rm ~/.local/bin/cosmic-hue ~/.config/systemd/user/cosmic-hue.service
rm -r ~/.config/cosmic-hue
rm -f ~/.config/ghostty/themes/cosmic-hue ~/.config/kitty/cosmic-hue.conf
```

If you ran `cosmic-hue setup`, also remove the added line from your Ghostty or kitty config (or restore the `.cosmic-hue.bak` backup) and switch COSMIC Terminal back to another color scheme.

## Adding another app

Each app is a small module in [`src/targets/`](src/targets/mod.rs). If you'd like to add one, [CONTRIBUTING.md](CONTRIBUTING.md) walks through it.

## AI assistance

The code in this repository was written with AI tools, I made this because I wanted it to exist.

## License

[MIT](LICENSE)
