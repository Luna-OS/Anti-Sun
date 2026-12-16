<img src="assets/logo.png" width="64" alt="Anti Sun Logo">

# Anti Sun

Ein kostenloser, schneller Notizblock für Windows: eine Notiz nach der anderen, nichts benennen, nichts sortieren – einfach schreiben. Schlüsselwörter in der ersten Zeile machen aus einer Notiz einen Rechner, eine Checkliste oder einen Timer.

## Funktionen

- **Notizstapel** – Strg+N neu, Alt+← / Alt+→ blättern (auch Strg+Ü / Strg++ auf deutscher Tastatur oder mit zwei Fingern wischen), Strg+D löschen (landet in „der Leere“ und lässt sich zurückholen), Strg+1 zur neuesten, Strg+Umschalt+1 nach vorne holen.
- **9 feste Plätze** (Merkur … Pluto) – Alt+1…9 springt hin, Alt+Umschalt+Zahl steckt die aktuelle Notiz hinein.
- **Schlüsselwörter** in der ersten Zeile:
  - `math` – Zeilen mit `=` werden berechnet, `name: wert` definiert Variablen, Einheiten und Währungen umrechnen (`89 miles to km =`, `$32 USD to EUR =`).
  - `sum`, `avg`, `count` – addieren, mitteln, zählen.
  - `list: Titel` – jede Zeile wird eine Checkbox, `/x` hakt ab.
  - `code: py` – Syntax-Hervorhebung.
  - `paste` – AutoPaste: alles, was du kopierst, wird gesammelt.
- **Timer** in jeder Zeile: `timer`, `timer 5`, `timer 3:30`, `timer pomo`, `timer 52 17`, `timer breathe`, `timer p/r/s`.
- **Über 100 Befehle** mit `/` am Zeilenende: Datum, Würfel, Zufall, Groß/klein, Sortieren, Filtern, Regex, JSON, Finanzen, Business, Vorlagen.
- **13 Themes** (Farben aus dem Original) plus eigene Themes als JSON-Datei, getrennt für hell/dunkel und für die festen Plätze.
- Suche (Strg+F), immer im Vordergrund (Strg+P), Export (Strg+E), globales Tastenkürzel Strg+Umschalt+Leertaste, Strg+H für Hilfe; ein kurzes Tutorial erscheint beim ersten Start (Einstellungen → Allgemein → Tutorial nochmal zeigen).
- Tray-Icon im Infobereich: Linksklick/„Öffnen“ zeigt das Fenster, „Beenden“ schließt Anti Sun; X verbirgt das Fenster.
- Alles wird automatisch gespeichert unter `%APPDATA%\AntiSun`.
- **Post-Quanten-sicher verschlüsselt:** Notizen liegen nur verschlüsselt auf der Platte (`notes.enc`, XChaCha20-Poly1305 mit 256-Bit-Schlüssel, neue Nonce bei jedem Speichern). Es gibt keinen Public-Key-Schritt, den ein Quantencomputer (Shor) brechen könnte; gegen Grover bleiben 128 Bit Sicherheit. Der Schlüssel (`key.bin`) ist per Windows-DPAPI an dein Benutzerkonto gebunden – kein Passwort nötig. Keine Netzwerkverbindungen, keine Konten.

## Auf GitHub hochladen

Für das Repository den gesamten Inhalt dieses Ordners hinzufügen: `src/`, `Cargo.toml`, `Cargo.lock`, `README.md`, `CLAUDE.md`, `MECHANICS.md`, `mechanics.json` und `LICENSE`. Der Eintrag `.gitignore` schließt `target/` (Build-Dateien), `shots/` (Screenshots) und temporäre Dateien automatisch aus. Persönliche Notizen aus `%APPDATA%\\AntiSun` liegen außerhalb dieses Ordners und gehören nicht ins Repository.

## Bauen

Voraussetzung: [Rust](https://rustup.rs) (stable).

```bash
cargo build --release
```

Die fertige Datei liegt dann unter `target/release/anti-sun.exe` – einfach starten, keine Installation nötig.

Tests: `cargo test`

## Projektaufbau

| Datei | Inhalt |
|---|---|
| `src/main.rs` | Start, Fenster, `--screenshot <datei.png>` |
| `src/app.rs` | Fenster, Werkzeugleiste, Editor, Suche, Einstellungen, Plätze, Timer-Anzeige |
| `src/style.rs` | Schlüsselwörter erkennen, Text einfärben (Überschriften, Checkboxen, Links, Code) |
| `src/calc.rs` | `math`, `sum`, `avg`, `count`, Einheiten, Währungen |
| `src/timer.rs` | Stoppuhr, Countdown, Pomodoro, Atmen |
| `src/commands.rs` | alle `/`-Befehle |
| `src/theme.rs`, `src/theme_data.rs` | Themes und Theme-Dateien |
| `src/store.rs` | Notizen und Einstellungen speichern |
| `src/hotkey.rs` | globales Tastenkürzel |
| `MECHANICS.md` | woher die Werte stammen |

## Lizenz

MIT – siehe `LICENSE`.
