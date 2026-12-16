<div align="center">

<img src="assets/logo.png" width="96" alt="Anti Sun Logo">

# Anti Sun

**Der schnelle, kostenlose Notizblock für Windows.**<br>
Nichts benennen, nichts sortieren – einfach schreiben.

[![Lizenz: MIT](https://img.shields.io/badge/Lizenz-MIT-6e56cf?style=flat-square)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-stable-orange?style=flat-square&logo=rust)](https://rustup.rs)
![Plattform](https://img.shields.io/badge/Plattform-Windows-0078d4?style=flat-square&logo=windows)
[![Version](https://img.shields.io/badge/Version-1.0.1-2ea44f?style=flat-square)](Cargo.toml)

**Deutsch** · [English](docs/README.en.md) · [Español](docs/README.es.md) · [Français](docs/README.fr.md)

<img src="docs/screenshot-de.png" width="340" alt="Anti Sun Screenshot">

</div>

---

## ✨ Was ist Anti Sun?

Eine Notiz nach der anderen, wie ein Stapel Zettel. Ein Schlüsselwort in der ersten Zeile macht aus einer Notiz einen **Rechner**, eine **Checkliste** oder einen **Timer**. Alles wird automatisch und verschlüsselt gespeichert – ohne Konto, ohne Cloud, ohne Kosten.

## 🔑 Schlüsselwörter

Schreib eines davon in die erste Zeile einer Notiz:

| Schlüsselwort | Was passiert | Beispiel |
|---|---|---|
| `math` | Zeilen mit `=` werden berechnet, `name: wert` legt Variablen an, Einheiten & Währungen werden umgerechnet | `89 miles to km =` |
| `sum` · `avg` · `count` | addieren, mitteln, zählen | `sum` |
| `list: Titel` | jede Zeile wird eine Checkbox, `/x` hakt ab | `list: Einkauf` |
| `code: py` | Syntax-Hervorhebung | `code: rs` |
| `paste` | AutoPaste – alles, was du kopierst, landet hier | `paste` |

**Timer** gehen in jeder Zeile: `timer`, `timer 5`, `timer 3:30`, `timer pomo`, `timer 52 17`, `timer breathe`.

## 🧰 Funktionen

- 📚 **Notizstapel** – blättern, löschen (landet in „der Leere“ und lässt sich zurückholen), nach vorne holen.
- 🪐 **9 feste Plätze** (Merkur … Pluto) – `Alt+1…9` springt hin, `Alt+Umschalt+Zahl` legt die Notiz ab.
- ⚡ **Über 100 `/`-Befehle** am Zeilenende: Datum, Würfel, Zufall, Groß/klein, Sortieren, Filtern, Regex, JSON, Finanzen, Vorlagen …
- 🎨 **13 Themes** plus eigene Themes als JSON – getrennt für hell/dunkel und für die festen Plätze.
- 🌍 **4 Sprachen** – Deutsch, English, Español, Français (wird automatisch erkannt, umstellbar in den Einstellungen).
- 🔎 Suche, Export, immer im Vordergrund, Tray-Icon, globales Tastenkürzel und ein kurzes Tutorial beim ersten Start.

## ⌨️ Tastenkürzel

| Kürzel | Aktion |
|---|---|
| `Strg+N` | Neue Notiz |
| `Alt+←` / `Alt+→` | Vorherige / nächste Notiz (auch `Strg+Ü` / `Strg++` oder wischen) |
| `Strg+D` | Notiz löschen |
| `Strg+F` | Suchen |
| `Strg+P` | Immer im Vordergrund |
| `Strg+1` | Zur neuesten Notiz |
| `Strg+Umschalt+1` | Notiz nach vorne holen |
| `Strg+E` | Notiz exportieren |
| `Strg+,` | Einstellungen |
| `Strg+Umschalt+Leertaste` | Anti Sun von überall zeigen / verstecken |
| `Strg+H` / `F1` | Hilfe |

## 🔒 Privatsphäre & Sicherheit

- **Keine Netzwerkverbindungen, keine Konten, keine KI** – alles bleibt auf deinem Rechner.
- Notizen liegen nur verschlüsselt auf der Platte (`notes.enc`, **XChaCha20-Poly1305**, 256-Bit-Schlüssel, neue Nonce bei jedem Speichern).
- **Post-Quanten-sicher:** Es gibt keinen Public-Key-Schritt, den ein Quantencomputer (Shor) brechen könnte; gegen Grover bleiben 128 Bit Sicherheit.
- Der Schlüssel (`key.bin`) ist per **Windows-DPAPI** an dein Benutzerkonto gebunden – kein Passwort nötig.
- Speicherort: `%APPDATA%\AntiSun`

## 💿 Installieren

Lade **`Anti-Sun-Setup.exe`** unter [Releases](https://github.com/Luna-OS/Anti-Sun/releases) herunter und starte sie. Kein Admin nötig, keine Werbung, kein Weiter-Weiter-Fertig – der Installer ist eine kleine Sonnenfinsternis: Beim Installieren schiebt sich der Mond vor die Sonne.

<div align="center"><img src="docs/setup-de.png" width="720" alt="Anti Sun Setup"></div>

- Installiert nach `%LOCALAPPDATA%\Programs\Anti Sun`, mit Startmenü-Eintrag und (optional) Desktop-Verknüpfung.
- **Entfernen:** Windows-Einstellungen → Apps → Anti Sun. Dann geht die Sonne wieder auf; deine Notizen bleiben, außer du willst sie mitlöschen.
- Ohne Fenster: `Anti-Sun-Setup.exe --silent` (dazu `--no-desktop`), entfernen mit `uninstall.exe --uninstall --silent`.

## 🛠️ Selbst bauen

Voraussetzung: [Rust](https://rustup.rs) (stable).

```bash
cargo build --release
```

Die fertige Datei liegt unter `target/release/anti-sun.exe` – einfach starten, keine Installation nötig.

```bash
cargo test
```

Setup bauen (packt die App mit ein):

```bash
cargo build --release -p anti-sun
cargo build --release -p anti-sun-setup
```

→ `target/release/anti-sun-setup.exe`. Bei jedem Push baut und testet GitHub Actions beides auf Windows; bei einem Tag (`1.0.2` oder `v1.0.2`) landet das Setup automatisch im Release.

<details>
<summary><b>📁 Projektaufbau</b></summary>

| Datei | Inhalt |
|---|---|
| `src/main.rs` | Start, Fenster, `--screenshot <datei.png>` |
| `src/app.rs` | Fenster, Werkzeugleiste, Editor, Suche, Einstellungen, Plätze, Timer-Anzeige |
| `src/style.rs` | Schlüsselwörter erkennen, Text einfärben |
| `src/calc.rs` | `math`, `sum`, `avg`, `count`, Einheiten, Währungen |
| `src/timer.rs` | Stoppuhr, Countdown, Pomodoro, Atmen |
| `src/commands.rs` | alle `/`-Befehle |
| `src/i18n.rs`, `src/tutorial.rs` | Übersetzungen und Tutorial |
| `src/theme.rs`, `src/theme_data.rs` | Themes und Theme-Dateien |
| `src/store.rs`, `src/crypto.rs` | Speichern und Verschlüsselung |
| `src/hotkey.rs`, `src/tray.rs` | globales Tastenkürzel, Tray-Icon |
| `installer/` | der Installer (Sonnenfinsternis-Oberfläche, Installieren/Entfernen) |
| `MECHANICS.md` | woher die Werte stammen |

</details>

## 📄 Lizenz

[MIT](LICENSE) – mach damit, was du willst.
