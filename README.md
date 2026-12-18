# cosmic-hue

> Your COSMIC desktop, tinted by your wallpaper.

Change your wallpaper in COSMIC Settings, and **cosmic-hue** re-colors the rest of your
desktop to match — the COSMIC accent color and your terminal theme — live, with no logout.

## How it works

```
 wallpaper changes  ──►  pick colors  ──►  apply them everywhere
 (COSMIC settings)       (Material You)    • COSMIC accent (dark & light)
                                           • COSMIC Terminal
                                           • Ghostty
                                           • kitty
```

1. **Watch.** Notices when COSMIC's wallpaper setting changes by watching its config folder (`notify` / inotify).
2. **Pick.** Generates a Material You palette from the image with [material-colors](https://github.com/Aiving/material-colors) and builds distinct, readable ANSI terminal colors in HCT color space.
3. **Apply.**
   - **COSMIC desktop**: loads your existing theme builder (preserving frosted glass, corner radii, gaps, spacing, etc.), updates the accent color, and rebuilds the full theme with `cosmic-theme` — the same way COSMIC Settings does.
   - **COSMIC Terminal**: updates a `cosmic-hue` dark color scheme inside `com.system76.CosmicTerm` (reloads live, leaves all your other schemes untouched).
   - **Ghostty / kitty**: writes a separate theme file and signals running windows to reload.

## Install

### Prebuilt binary (recommended)

```sh
curl -fsSL https://raw.githubusercontent.com/ahmad-nashwan/cosmic-hue/main/install.sh | bash
```

This installs `cosmic-hue` to `~/.local/bin`, sets up and starts the systemd user service, and asks if you'd like to enable terminal theming right away.

### Build from source

```sh
cargo install --path . --locked
cp contrib/cosmic-hue.service ~/.config/systemd/user/
systemctl --user enable --now cosmic-hue
```

### Terminal setup (optional, one-time)

`cosmic-hue` never edits your terminal config without asking. Run:

```sh
cosmic-hue setup
```

It detects installed terminals (COSMIC Terminal, Ghostty, kitty), shows the exact change for each one, asks `[y/N]`, and saves a `.cosmic-hue.bak` backup before editing any existing config file.

Or set it up by hand:

- **COSMIC Terminal**: View → Settings → Appearance → Dark color scheme → `cosmic-hue`
- **Ghostty (1.2+ required)**: add `theme = cosmic-hue` to `~/.config/ghostty/config` *(live reload uses `SIGUSR2`, which older Ghostty versions do not handle — disable `ghostty = false` under `[targets]` if you run an older version)*
- **kitty**: add `include cosmic-hue.conf` to `~/.config/kitty/kitty.conf`

## Usage

```sh
cosmic-hue watch           # follow your COSMIC wallpaper and settings live
cosmic-hue apply <image>   # theme all enabled targets from any image
cosmic-hue show <image>    # preview the picked palette in your terminal
cosmic-hue setup           # interactively enable theming in your terminals
cosmic-hue config          # open ~/.config/cosmic-hue/config.toml
```

### Using with other wallpaper pickers

Any wallpaper picker or script that supports a post-change command can call `cosmic-hue apply`:

- **waypaper** (`~/.config/waypaper/config.ini`):
  ```ini
  post_command = cosmic-hue apply "$wallpaper"
  ```
- **Scripts / custom pickers**:
  ```sh
  cosmic-hue apply /path/to/wallpaper.jpg
  ```

## Settings

Run `cosmic-hue config` to create and open `~/.config/cosmic-hue/config.toml`. Changes apply immediately while `cosmic-hue watch` is running.

```toml
# Which wallpaper color the COSMIC desktop accent uses:
#   "primary":   the wallpaper's main color (default, harmonious)
#   "secondary": a contrasting second color from the wallpaper (pops more)
accent = "primary"

# Which wallpaper color the shell prompt uses:
#   "secondary": folders get the wallpaper's primary color, the prompt gets a contrasting one (default)
#   "primary":   the prompt gets the wallpaper's primary color, folders get the secondary one
prompt = "secondary"

# Terminal background:
#   "dark":          neutral near-black, works with every wallpaper (default)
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

## Design

cosmic-hue is structured as **sources → palette → targets**, so each side grows independently:

- **Sources**: COSMIC's wallpaper setting (`watch`) or any image path (`apply <image>`).
- **Palette**: Extracts a color-library-agnostic `Palette` so targets never depend on `material-colors` directly.
- **Targets**: One small module per app implementing the `Target` trait in [`src/targets/`](src/targets/mod.rs). See [CONTRIBUTING.md](CONTRIBUTING.md) if you'd like to add a new app.

## Why

Hyprland users have had wallpaper-based theming for a long time. COSMIC keeps its wallpaper settings clean and native, and **cosmic-hue** lets your accent color and terminals follow along automatically without replacing COSMIC Settings.

## Future ideas

- Per-monitor wallpapers and slideshows
- Distro packages: COPR (Fedora), AUR, `.deb` (Pop!_OS)
- Light mode for terminals
- Additional targets (editors and other apps)

## License

[MIT](LICENSE)
