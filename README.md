# cosmic-hue

> Your COSMIC desktop, tinted by your wallpaper.

Change your wallpaper in COSMIC Settings, and **cosmic-hue** re-colors the rest of your
desktop to match: the COSMIC accent color and your terminal theme, live, with no logout.

🚧 **Early work in progress.** Nothing works yet.

## The idea

```
 wallpaper changes  ──►  pick colors  ──►  apply them everywhere
 (COSMIC settings)       (matugen)         • COSMIC accent
                                           • Ghostty theme
```

1. **Watch.** Listen for wallpaper changes through COSMIC's own config system (`cosmic-config`).
2. **Pick.** Generate a Material You palette from the image with [matugen](https://github.com/InioX/matugen), used as a library.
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

## Why

Hyprland users have had wallpaper-based theming for a long time. COSMIC doesn't yet.
cosmic-hue keeps COSMIC's normal wallpaper settings and makes everything else follow them.

## Roadmap

- [ ] v0.1: one command, `cosmic-hue apply <image>`, that themes Ghostty
- [ ] v0.2: also set the COSMIC accent
- [ ] v0.3: run in the background and react to wallpaper changes
- [ ] More terminals: kitty, COSMIC Terminal
- [ ] Docs for using cosmic-hue with other wallpaper pickers (waypaper, Papyrus, …)
- [ ] Later: editors and other apps, light mode, a settings file (choose which targets are on)

## License

TBD
