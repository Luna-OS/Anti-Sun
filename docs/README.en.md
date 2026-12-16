<div align="center">

<img src="../assets/logo.png" width="96" alt="Anti Sun logo">

# Anti Sun

**The fast, free scratchpad for Windows.**<br>
Never name, never sort – just write.

[![License: MIT](https://img.shields.io/badge/License-MIT-6e56cf?style=flat-square)](../LICENSE)
[![Rust](https://img.shields.io/badge/Rust-stable-orange?style=flat-square&logo=rust)](https://rustup.rs)
![Platform](https://img.shields.io/badge/Platform-Windows-0078d4?style=flat-square&logo=windows)
[![Version](https://img.shields.io/badge/Version-1.0.2-2ea44f?style=flat-square)](../Cargo.toml)

[Deutsch](../README.md) · **English** · [Español](README.es.md) · [Français](README.fr.md)

<img src="screenshot-en.png" width="340" alt="Anti Sun screenshot">

</div>

---

## ✨ What is Anti Sun?

One note after another, like a stack of paper. A keyword on the first line turns a note into a **calculator**, a **checklist** or a **timer**. Everything is saved automatically and encrypted – no account, no cloud, no cost.

## 🔑 Keywords

Put one of these on the first line of a note:

| Keyword | What it does | Example |
|---|---|---|
| `math` | lines with `=` are calculated, `name: value` defines variables, units & currencies are converted | `89 miles to km =` |
| `sum` · `avg` · `count` | add, average, count | `sum` |
| `list: Title` | every line becomes a checkbox, `/x` ticks it | `list: Groceries` |
| `code: py` | syntax highlighting | `code: rs` |
| `paste` | AutoPaste – everything you copy is collected here | `paste` |

**Timers** work on any line: `timer`, `timer 5`, `timer 3:30`, `timer pomo`, `timer 52 17`, `timer breathe`.

## 🧰 Features

- 📚 **Note stack** – flip through, delete (goes to “the void” and can be restored), bring to front.
- 🪐 **9 fixed slots** (Mercury … Pluto) – `Alt+1…9` jumps there, `Alt+Shift+number` stores the current note.
- ⚡ **Over 100 `/` commands** at the end of a line: date, dice, random, upper/lower case, sort, filter, regex, JSON, finance, templates …
- 🎨 **13 themes** plus custom themes as JSON – separate for light/dark and for the fixed slots.
- 🌍 **4 languages** – Deutsch, English, Español, Français (detected automatically, switchable in Settings).
- 🔎 Search, export, always on top, tray icon, global hotkey and a short tutorial on first start.

## ⌨️ Shortcuts

| Shortcut | Action |
|---|---|
| `Ctrl+N` | New note |
| `Alt+←` / `Alt+→` | Previous / next note (or swipe) |
| `Ctrl+D` | Delete note |
| `Ctrl+F` | Search |
| `Ctrl+P` | Always on top |
| `Ctrl+1` | Latest note |
| `Ctrl+Shift+1` | Bring note to front |
| `Ctrl+E` | Export note |
| `Ctrl+,` | Settings |
| `Ctrl+Shift+Space` | Show / hide Anti Sun from anywhere |
| `Ctrl+H` / `F1` | Help |

## 🔒 Privacy & security

- **No network connections, no accounts, no AI** – everything stays on your computer.
- Notes are only stored encrypted on disk (`notes.enc`, **XChaCha20-Poly1305**, 256-bit key, fresh nonce on every save).
- **Post-quantum safe:** there is no public-key step a quantum computer (Shor) could break; against Grover, 128 bits of security remain.
- The key (`key.bin`) is bound to your Windows user account via **DPAPI** – no password needed.
- Location: `%APPDATA%\AntiSun`

## 💿 Install

Download **`Anti-Sun-Setup.exe`** from [Releases](https://github.com/Luna-OS/Anti-Sun/releases) and run it. No admin rights, no ads, no next-next-finish – the installer is a tiny solar eclipse: while installing, the moon slides in front of the sun.

<div align="center"><img src="setup-en.png" width="720" alt="Anti Sun Setup"></div>

- Installs to `%LOCALAPPDATA%\Programs\Anti Sun`, with a Start menu entry and an (optional) desktop shortcut.
- **Remove:** Windows Settings → Apps → Anti Sun. The sun rises again; your notes stay unless you choose to delete them too.
- Without a window: `Anti-Sun-Setup.exe --silent` (plus `--no-desktop`), remove with `uninstall.exe --uninstall --silent`.

## 🛠️ Build it yourself

Requirement: [Rust](https://rustup.rs) (stable).

```bash
cargo build --release
```

The finished file is `target/release/anti-sun.exe` – just run it, no installation needed.

```bash
cargo test
```

Build the setup (it carries the app inside):

```bash
cargo build --release -p anti-sun
cargo build --release -p anti-sun-setup
```

→ `target/release/anti-sun-setup.exe`. On every push GitHub Actions builds and tests both on Windows; for a tag (`1.0.2` or `v1.0.2`) the setup is attached to the release automatically.

<details>
<summary><b>📁 Project layout</b></summary>

| File | Contents |
|---|---|
| `src/main.rs` | startup, window, `--screenshot <file.png>` |
| `src/app.rs` | window, toolbar, editor, search, settings, slots, timer display |
| `src/style.rs` | keyword detection, text colouring |
| `src/calc.rs` | `math`, `sum`, `avg`, `count`, units, currencies |
| `src/timer.rs` | stopwatch, countdown, Pomodoro, breathing |
| `src/commands.rs` | all `/` commands |
| `src/i18n.rs`, `src/tutorial.rs` | translations and tutorial |
| `src/theme.rs`, `src/theme_data.rs` | themes and theme files |
| `src/store.rs`, `src/crypto.rs` | saving and encryption |
| `src/hotkey.rs`, `src/tray.rs` | global hotkey, tray icon |
| `installer/` | the installer (eclipse interface, install/remove) |
| `MECHANICS.md` | where the values come from |

</details>

## 📄 License

[MIT](../LICENSE) – do whatever you like with it.
