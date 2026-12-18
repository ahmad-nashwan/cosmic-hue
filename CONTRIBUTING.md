# Contributing

Pull requests are welcome for new app targets, bug fixes, and packaging.

## Running locally

You'll need a recent Rust toolchain (`edition = "2024"`).

```sh
git clone https://github.com/ahmad-nashwan/cosmic-hue.git
cd cosmic-hue
cargo test
```

Before opening a PR, check that formatting, clippy, and tests pass:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

To test palette picking on an image without touching your desktop or terminals:

```sh
cargo run -- show /path/to/wallpaper.jpg
```

## Adding a new target

Each supported app lives in its own module under `src/targets/`. To add one:

1. Create `src/targets/<app>.rs` implementing the `Target` trait:
   - `name(&self)` returns a lowercase kebab-case name (like `"alacritty"`).
   - `apply(&self, palette: &Palette)` writes the theme file atomically with `super::write_atomic` and signals the app to reload (ignoring "not running" exit codes).
   - Read colors from `crate::palette::Palette` instead of using `material-colors` directly.
   - Add a unit test covering the generated theme output.
2. Register it in `src/targets/mod.rs` (`mod <app>;` and add it to `all()`).
3. Add a toggle in `src/config.rs` (`TargetsConfig`, `is_enabled`, and `TEMPLATE`).
4. If the app uses a one-line opt-in in its config, add it to `src/setup.rs` so `cosmic-hue setup` can configure it (detect via `$PATH` or existing config file, ask `[y/N]`, back up to `*.cosmic-hue.bak`, and skip if already present).
5. Update `README.md` (*What it leaves alone*, *Terminal setup*, and *Settings*).

[`src/targets/kitty.rs`](src/targets/kitty.rs) and [`src/targets/ghostty.rs`](src/targets/ghostty.rs) are small file-based examples; [`src/targets/cosmic_term.rs`](src/targets/cosmic_term.rs) shows how to write through `cosmic-config`.

## Rules to keep in mind

- During `apply` and `watch`, never edit a user's main config file. Write a separate theme file (or dedicated `cosmic-hue` scheme entry) instead. Only `cosmic-hue setup` edits a user's config, and only after asking and saving a `.cosmic-hue.bak` backup.
- Write files atomically (`write_atomic` or `cosmic-config` transactions) so reloading apps never read half-written files.
- Return errors cleanly from `Target::apply` so one failing app doesn't stop the rest.
- Keep settings in `config.toml` minimal, with sensible defaults and plain comments in `config::TEMPLATE`.

## Pull requests

Keep PRs focused on one change, and note how you tested it (including the app and COSMIC versions if relevant).
