# Notes for Claude (and other helpers)

This folder is the complete source of **Anti Sun**, a Rust + eframe/egui desktop app for Windows.
Everything needed is here; there is nothing to search for elsewhere.

## Push to GitHub

The owner wants this folder on GitHub. Steps:

1. `git init` (if `.git` does not exist yet) and `git checkout -b main`.
2. `git add -A` – `.gitignore` already keeps out `target/` and `shots/`.
3. `git commit -m "Anti Sun"`.
4. Create the repo with `gh repo create anti-sun --public --source . --push` (ask the owner for the name and public/private first),
   or add an existing remote: `git remote add origin <url>` then `git push -u origin main`.

Never commit `target/`, `shots/` or anything from `%APPDATA%\AntiSun` (that is the owner's personal notes).

## Build / check

- `cargo build` (debug) or `cargo build --release` → `target/release/anti-sun.exe`.
- `cargo test` runs the calculator tests.
- Setup: `cargo build --release -p anti-sun` then `cargo build --release -p anti-sun-setup`. `.github/workflows/windows.yml` builds and smoke-tests it on Windows (`--silent` install + uninstall).
- Release: bump `version` in `Cargo.toml` and `installer/Cargo.toml`, merge, then run `.github/workflows/release.yml` (`gh api -X POST repos/Luna-OS/Anti-Sun/actions/workflows/release.yml/dispatches -f ref=main -f 'inputs[version]=X.Y.Z'`). It checks the version, builds, tests and creates the release with `Anti-Sun-Setup.exe`.
- `anti-sun.exe --screenshot out.png` draws ~120 frames with demo notes (no personal data is read or written) and saves a PNG.

## Where things live

- `src/app.rs` – the window, toolbar, editor overlay (checkboxes, math results), search, settings, slots, Enter handling (`on_enter`).
- `src/style.rs` – keyword detection (`keyword_of`) and text colouring (`layout_job`).
- `src/calc.rs` – math engine, units, offline currency table `RATES`.
- `src/commands.rs` – the `/` commands (`COMMANDS` list + `run`).
- `src/timer.rs` – timer grammar (`parse`) and state.
- `src/theme.rs` + `src/theme_data.rs` – 13 built-in themes (24 colour slots each) and the custom-theme JSON format.
- `installer/` – the setup (`anti-sun-setup`, workspace member): round eclipse UI in `main.rs`, file/shortcut/registry work in `install.rs`, texts in `text.rs`. `build.rs` packs `target/release/anti-sun.exe` (build that first). Preview: `anti-sun-setup --screenshot out.png --stage welcome|working|done --lang de`.
- `src/store.rs` – data model and saving to `%APPDATA%\AntiSun\notes.json` / `settings.json`.
- `MECHANICS.md` / `mechanics.json` – where each value came from (estimated values are marked).

## Rules for changes

- UI text is German; keywords and slash-command names stay English (they match the original app).
- No AI features (owner's choice: no token costs).
- Keep it free: no accounts, no network calls.
