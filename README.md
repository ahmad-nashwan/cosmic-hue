# cosmic-hue

> Your COSMIC desktop, tinted by your wallpaper.

Change your wallpaper in COSMIC Settings, and **cosmic-hue** re-colors the rest of your
desktop to match: the COSMIC accent color and your terminal theme, live, with no logout.

🚧 **Early work in progress.** Ghostty theming works; COSMIC accent is next.

## The idea

```
 wallpaper changes  ──►  pick colors  ──►  apply them everywhere
 (COSMIC settings)       (Material You)    • COSMIC accent
                                           • Ghostty theme
```

1. **Watch.** Notice when COSMIC's wallpaper setting changes (by watching its config folder).
2. **Pick.** Generate a Material You palette from the image with [material-colors](https://github.com/Aiving/material-colors), the same color engine [matugen](https://github.com/InioX/matugen) uses.
3. **Apply.**
   - COSMIC: build a full theme from the new accent with `cosmic-theme`, the same way COSMIC Settings does.
   - Ghostty: write a theme file, then tell Ghostty to reload.

## Design

cosmic-hue is built as **sources → palette → targets**, so each side can grow on its own.

- **Sources** decide which image to use:
  - the COSMIC wallpaper setting (default)
  - `cosmic-hue apply <image>`, which any other wallpaper picker or script can call
- **Targets** apply the palette to one app each. Every target does the same three things:
  turn the palette into that app's config format, write it, and ask the app to reload.
  Supporting a new app means adding one target.

## Install

```sh
cargo install --path .
# start it now and on every login:
cp contrib/cosmic-hue.service ~/.config/systemd/user/
systemctl --user enable --now cosmic-hue
```

Then add `theme = cosmic-hue` to your Ghostty config.

## Settings

Run `cosmic-hue config` to open the settings file (it is created, with every option explained, the first time). It lives at `~/.config/cosmic-hue/config.toml`, and changes apply right away while `cosmic-hue watch` runs.

```toml
# Which wallpaper color the shell prompt uses:
#   "second": folders get the wallpaper's main color, the prompt a contrasting one (default)
#   "main":   the prompt gets the wallpaper's main color, folders the second one
prompt = "second"

# Terminal background:
#   "dark":          neutral near-black, works with every wallpaper (default)
#   "tinted":        near-black with a hint of the wallpaper's color
#   "tinted-strong": a clearly colored dark background (navy, wine, ...)
background = "dark"
```

## Why

Hyprland users have had wallpaper-based theming for a long time. COSMIC doesn't yet.
cosmic-hue keeps COSMIC's normal wallpaper settings and makes everything else follow them.

## Roadmap

- [x] v0.1: `cosmic-hue apply <image>` themes Ghostty
- [x] v0.2: `cosmic-hue watch` follows the COSMIC wallpaper and re-themes on change
- [ ] v0.3: also set the COSMIC accent
- [x] Start automatically on login (systemd user service)
- [ ] Per-monitor wallpapers and slideshows
- [ ] More terminals: kitty, COSMIC Terminal
- [ ] Docs for using cosmic-hue with other wallpaper pickers (waypaper, Papyrus, …)
- [x] Settings file (`prompt` color, `background` style)
- [ ] First public release: GitHub repo, license, screenshot/GIF, release binaries
- [ ] Installer: one-line `install.sh` (prebuilt binary + autostart), then COPR (Fedora), AUR, .deb (Pop!_OS), crates.io
- [ ] Later: editors and other apps, light mode, more settings (which targets are on, color style)

## License

TBD
