# Contributing to cosmic-hue

Contributions are welcome — especially new app targets (terminals, editors, launchers, etc.), bug fixes, and packaging!

## Development setup

You'll need a recent Rust toolchain (`edition = "2024"`).

```sh
git clone https://github.com/ahmad-nashwan/cosmic-hue.git
cd cosmic-hue
cargo test
```

Before opening a pull request, make sure formatting, lints, and tests all pass:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

You can preview color extraction on any image without touching your desktop or terminals:

```sh
cargo run -- show /path/to/wallpaper.jpg
```

## Adding a new target

`cosmic-hue` is structured as **sources → palette → targets**, so supporting a new app takes just a few small changes:

1. **Create `src/targets/<app>.rs`** with a struct implementing the `Target` trait:
   - `name(&self) -> &'static str` — lowercase kebab-case name (e.g. `"alacritty"`).
   - `apply(&self, palette: &Palette) -> Result<(), Box<dyn Error>>` — format the palette into the app's theme format, write it atomically with `super::write_atomic`, and signal the app to reload (ignoring "not running" exit codes).
   - Read colors only from `crate::palette::Palette` (never depend on `material-colors` directly inside a target).
   - Add at least one unit test covering the generated output (and config preservation, if updating an existing file).
2. **Register it in `src/targets/mod.rs`** — add `mod <app>;` and append it to `all()`.
3. **Add a toggle in `src/config.rs`** — add the field to `TargetsConfig` (defaulting to `true`), handle it in `TargetsConfig::is_enabled`, and add it to `TEMPLATE`.
4. **Document it in `README.md`** — add the one-time setup line under *Terminal setup* (or *Install*) and update the `[targets]` snippet.

Look at [`src/targets/kitty.rs`](src/targets/kitty.rs) or [`src/targets/ghostty.rs`](src/targets/ghostty.rs) for minimal examples, and [`src/targets/cosmic_term.rs`](src/targets/cosmic_term.rs) for an example using `cosmic-config`.

## Design guidelines

- **Never overwrite a user's main config file.** Write a separate generated theme file (or a dedicated `"cosmic-hue"` scheme entry) that users opt into once, so reverting is effortless.
- **Write atomically** (`write_atomic` or `cosmic-config` transactions) so running apps never read a half-written file.
- **One failing target must not break others.** Return a clear `Err` from `Target::apply` and let `main.rs` log it and continue.
- **Keep settings minimal and obvious.** Every option in `config.toml` should have a sensible default and a plain-English comment in `config::TEMPLATE`.

## Opening a PR

- Keep PRs focused on one change (e.g. one new target or one bug fix).
- Describe how you tested the change (including which app version and COSMIC version you tested on, if applicable).
