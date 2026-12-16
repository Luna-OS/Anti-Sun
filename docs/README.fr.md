<div align="center">

<img src="../assets/logo.png" width="96" alt="Logo d'Anti Sun">

# Anti Sun

**Le bloc-notes rapide et gratuit pour Windows.**<br>
Ne rien nommer, ne rien trier – juste écrire.

[![Licence : MIT](https://img.shields.io/badge/Licence-MIT-6e56cf?style=flat-square)](../LICENSE)
[![Rust](https://img.shields.io/badge/Rust-stable-orange?style=flat-square&logo=rust)](https://rustup.rs)
![Plateforme](https://img.shields.io/badge/Plateforme-Windows-0078d4?style=flat-square&logo=windows)
[![Version](https://img.shields.io/badge/Version-1.0.1-2ea44f?style=flat-square)](../Cargo.toml)

[Deutsch](../README.md) · [English](README.en.md) · [Español](README.es.md) · **Français**

<img src="screenshot-fr.png" width="340" alt="Capture d'écran d'Anti Sun">

</div>

---

## ✨ Qu'est-ce qu'Anti Sun ?

Une note après l'autre, comme une pile de feuilles. Un mot-clé sur la première ligne transforme une note en **calculatrice**, en **liste de tâches** ou en **minuteur**. Tout est enregistré automatiquement et chiffré – sans compte, sans cloud, sans frais.

## 🔑 Mots-clés

Écrivez l'un d'eux sur la première ligne d'une note :

| Mot-clé | Effet | Exemple |
|---|---|---|
| `math` | les lignes avec `=` sont calculées, `nom: valeur` définit des variables, unités et devises sont converties | `89 miles to km =` |
| `sum` · `avg` · `count` | additionner, faire la moyenne, compter | `sum` |
| `list: Titre` | chaque ligne devient une case à cocher, `/x` la coche | `list: Courses` |
| `code: py` | coloration syntaxique | `code: rs` |
| `paste` | AutoPaste – tout ce que vous copiez est rassemblé ici | `paste` |

Les **minuteurs** fonctionnent sur n'importe quelle ligne : `timer`, `timer 5`, `timer 3:30`, `timer pomo`, `timer 52 17`, `timer breathe`.

## 🧰 Fonctionnalités

- 📚 **Pile de notes** – feuilleter, supprimer (part dans « le vide » et peut être récupérée), ramener devant.
- 🪐 **9 emplacements fixes** (Mercure … Pluton) – `Alt+1…9` y saute, `Alt+Maj+chiffre` y range la note actuelle.
- ⚡ **Plus de 100 commandes `/`** en fin de ligne : date, dés, hasard, majuscules/minuscules, tri, filtre, regex, JSON, finance, modèles …
- 🎨 **13 thèmes** et thèmes personnalisés en JSON – séparés pour clair/sombre et pour les emplacements fixes.
- 🌍 **4 langues** – Deutsch, English, Español, Français (détectée automatiquement, modifiable dans les Réglages).
- 🔎 Recherche, export, toujours au premier plan, icône dans la zone de notification, raccourci global et un court tutoriel au premier lancement.

## ⌨️ Raccourcis clavier

| Raccourci | Action |
|---|---|
| `Ctrl+N` | Nouvelle note |
| `Alt+←` / `Alt+→` | Note précédente / suivante (ou balayer) |
| `Ctrl+D` | Supprimer la note |
| `Ctrl+F` | Rechercher |
| `Ctrl+P` | Toujours au premier plan |
| `Ctrl+1` | Note la plus récente |
| `Ctrl+Maj+1` | Ramener la note devant |
| `Ctrl+E` | Exporter la note |
| `Ctrl+,` | Réglages |
| `Ctrl+Maj+Espace` | Afficher / masquer Anti Sun depuis n'importe où |
| `Ctrl+H` / `F1` | Aide |

## 🔒 Confidentialité et sécurité

- **Aucune connexion réseau, aucun compte, aucune IA** – tout reste sur votre ordinateur.
- Les notes ne sont stockées que chiffrées sur le disque (`notes.enc`, **XChaCha20-Poly1305**, clé de 256 bits, nouveau nonce à chaque enregistrement).
- **Résistant au quantique :** aucune étape à clé publique qu'un ordinateur quantique (Shor) pourrait casser ; face à Grover, il reste 128 bits de sécurité.
- La clé (`key.bin`) est liée à votre compte Windows via **DPAPI** – aucun mot de passe nécessaire.
- Emplacement : `%APPDATA%\AntiSun`

## 💿 Installer

Téléchargez **`Anti-Sun-Setup.exe`** depuis les [Releases](https://github.com/Luna-OS/Anti-Sun/releases) et lancez-le. Pas de droits administrateur, pas de pub, pas de suivant-suivant-terminer – l'installateur est une petite éclipse : pendant l'installation, la lune glisse devant le soleil.

<div align="center"><img src="setup-fr.png" width="720" alt="Anti Sun Setup"></div>

- S'installe dans `%LOCALAPPDATA%\Programs\Anti Sun`, avec une entrée dans le menu Démarrer et un raccourci sur le bureau (facultatif).
- **Supprimer :** Paramètres Windows → Applications → Anti Sun. Le soleil se lève à nouveau ; vos notes restent, sauf si vous choisissez de les supprimer aussi.
- Sans fenêtre : `Anti-Sun-Setup.exe --silent` (et `--no-desktop`), supprimer avec `uninstall.exe --uninstall --silent`.

## 🛠️ Compiler soi-même

Prérequis : [Rust](https://rustup.rs) (stable).

```bash
cargo build --release
```

Le fichier final se trouve dans `target/release/anti-sun.exe` – il suffit de le lancer, aucune installation.

```bash
cargo test
```

Compiler l'installateur (il embarque l'application) :

```bash
cargo build --release -p anti-sun
cargo build --release -p anti-sun-setup
```

→ `target/release/anti-sun-setup.exe`. À chaque push, GitHub Actions compile et teste les deux sous Windows ; avec un tag (`1.0.2` ou `v1.0.2`), l'installateur est joint automatiquement à la release.

<details>
<summary><b>📁 Structure du projet</b></summary>

| Fichier | Contenu |
|---|---|
| `src/main.rs` | démarrage, fenêtre, `--screenshot <fichier.png>` |
| `src/app.rs` | fenêtre, barre d'outils, éditeur, recherche, réglages, emplacements, minuteur |
| `src/style.rs` | détection des mots-clés, coloration du texte |
| `src/calc.rs` | `math`, `sum`, `avg`, `count`, unités, devises |
| `src/timer.rs` | chronomètre, compte à rebours, Pomodoro, respiration |
| `src/commands.rs` | toutes les commandes `/` |
| `src/i18n.rs`, `src/tutorial.rs` | traductions et tutoriel |
| `src/theme.rs`, `src/theme_data.rs` | thèmes et fichiers de thème |
| `src/store.rs`, `src/crypto.rs` | enregistrement et chiffrement |
| `src/hotkey.rs`, `src/tray.rs` | raccourci global, icône de notification |
| `installer/` | l'installateur (interface éclipse, installer/supprimer) |
| `MECHANICS.md` | d'où viennent les valeurs |

</details>

## 📄 Licence

[MIT](../LICENSE) – faites-en ce que vous voulez.
