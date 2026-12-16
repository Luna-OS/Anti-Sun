# Anti Sun – mechanics sheet

Source: `Antinote_2.1.3.dmg` (UDIF, LZFSE chunks → APFS volume → `Antinote.app`).
Main program: `Contents/MacOS/Antinote` (universal Mach-O; addresses below are the arm64 slice).
Anything marked *estimated* was looked for in the program and not found.

## Themes (`src/theme_data.rs`)

| What | Value | Source |
|---|---|---|
| Colour slots per theme | 24: background, backgroundFade, typeMain, typeSubtle, typeSubtlePlus, typeHighlight, typeLight, typeSuperlight, typeHyperLight, typeReverse, accent1Main, accent1Secondary, accent1Tertiary, accent2Main, accent2Secondary, accent3Main, accent3Secondary, accent4Main, accent4Secondary, accent5Main, accent5Secondary, gridSuperlight, gridClear, gridBold | Swift field names in `__swift5_reflstr` at 0x10058fd4c..0x10058fe70 (ColorTheme) |
| Built-in themes | 13 (Vancouver 0x10039d528, Tokyo Drift 0x10039dab0, Gundam Wing 0x10039e068, Vendetta 0x10039e5ac, Totoro 0x10039eb10, Mononoke 0x10039f08c, Agrabah 0x10039fb94, Knight 0x1003a00dc, Shadow Moses 0x1003a0624, Piccolo 0x1003a0be0, Tartan 0x1003a113c, Muad'Dib 0x1003a16b4, Sanrio 0x1003a1c60) | Theme constructor functions: each builds 24 `NSColor colorWithRed:green:blue:alpha:` values from double constants and stores them after the name + isDark flag |
| Colour values | exact RGBA from the double constants | same functions; decoded by emulating the constant loads |
| Vancouver backgroundFade | #E4E4E4 | **estimated** – that one slot is built by a call our decoder could not read |
| Pop-culture theme names | renamed (Tokyo Drift→Nachtfahrt, Gundam Wing→Mecha, Vendetta→Rotmaske, Totoro→Waldgeist, Mononoke→Urwald, Agrabah→Wüstennacht, Shadow Moses→Schneebasis, Piccolo→Grünling, Muad'Dib→Düne, Sanrio→Bonbon) | brand names are not copied |
| Light/dark pairs | separate light and dark theme, plus optional own pair for slotted notes | strings `selectedLightTheme`, `selectedDarkTheme`, `selectedSlottedLightTheme`, `selectedSlottedDarkTheme`, "Use the Ephemeral themes in Slotted too" (refs 0x10021eae8, 0x1000e0c0c) |
| Custom themes | JSON files in a Themes folder | strings "Created Themes directory at", "Failed to decode theme from", "Create your own at antinote.io/theme-maker" (function 0x1003a21cc) |
| Default theme | Tokyo Drift (dark) / Vancouver (light) | **estimated** (default not found) |

## Notes

| What | Value | Source |
|---|---|---|
| Slotted notes | 9 | tutorial string "first of nine slotted notes"; predicate `slotIndex >= 1 AND slotIndex <= %d` |
| Slot icons | planets Mercury … Pluto | asset catalog facets `PlanetsMercury` … `PlanetsPluto` |
| Toolbar buttons | previous, next, new, delete, front, promote, pin, search, settings, export | asset facets `IconPrevious`, `IconNext`, `IconNew`, `IconDelete`, `IconFront`, `IconPromote`, `IconPin`, `IconSearch`, `IconSettings`, `IconExport` |
| Toolbar shows on hover | yes ("mouse over the top part … to click cool sci-fi buttons") | tutorial string |
| Delete | moves to "The Void", recoverable, auto-empty after a period | strings "Send to The Void", "Auto-empty The Void after", "Recover Notes…" |
| Auto-empty default | 30 days | **estimated** |
| Archive | hidden from stack and search; search "archived" shows them | "Archived notes are always hidden from search — type \"archived\" in search" |
| New note after being away | setting, "Timer starts whenever the window loses focus" | settings strings |
| Copy whole note when nothing selected | setting | "⌘C with no selection copies the whole note." |
| Skip keyword when copying | setting | "Skip keyword when copying a whole note" |
| Checked items to bottom | setting | "When an item is checked … Moves to the bottom" |

## Shortcuts (Mac → Windows)

⌘ becomes Ctrl. ⌘F search, ⌘P pin on top, ⌘D delete, ⌘1 latest note, ⌘⇧1 promote, ⌘N new, ⌘[ previous, ⌘, settings — all from the tutorial strings. Slot jumps use Alt+1…9 (the original offers ⌘1–⌘9 as an option, which would collide with Ctrl+1). Global hotkey Ctrl+Shift+Space: **estimated** (the original's default key was not found).

## Keywords (first line)

From the tutorial and help strings: `math`, `sum`, `avg`, `count`, `list` (with optional title "list: …"), `code: <lang>`, `paste` (AutoPaste, `paste(, )` sets the delimiter), keyword list string `math,convert,model`.

### math
* A line ending in `=` is calculated; the result is shown after it and can't be edited ("Calculated results can't be edited.").
* `name: value` defines a variable; values can be calculations; defining one twice is an error ("Variables cannot be defined multiple times").
* Free words in a line are ignored ("$4.25 for lychee + $21 for moon cakes =" = 25.25).
* Decimal comma accepted ("4,25", "23,75" in the localized tutorial).
* Conversions with "to" (`89 miles to km`, `32 oz to lbs`, `4" 2' to cm`), currency `$32 USD to JPY`, `$23 =` primary → secondary, `$5 BTC =` → primary. Number regex at the conversion parser: `\$?(-?[0-9]*\.?[0-9]+)\s*([°a-zA-Z²]+…)` and `^\$([0-9]*\.?[0-9]+)\s*(to\s*[a-zA-Z]*)?$` (Antinote/ConversionRequestParser.swift).
* Default currencies in the original: USD primary, CAD secondary (tutorial). Anti Sun defaults to EUR/USD because the person is in Germany; both can be changed.
* Exchange rates: the original fetches them online; Anti Sun uses a fixed offline table – **estimated** values.

### sum / avg / count
* sum/avg: every number in the text. Number regex in AnalyzeText.swift: `(?<=^|[\s,;:|/\-+*()\[\]{}])[-]?[$€£]?(?:\d+\.\d+|\.\d+|\d+)(?=$|[…])`.
* count: every non-empty line is an item, plus words / characters / sentences and "Flesch Reading Ease Score" / "Flesch-Kincaid Grade Level" (strings). Standard formulas: 206.835 − 1.015·(words/sentences) − 84.6·(syllables/words) and 0.39·(w/s) + 11.8·(syl/w) − 15.59.

### list
* "Every line is automatically a new item", headers `#` break up lists, `/x` at the end checks an item, `- [ ]` / `[]` start a checkbox anywhere (tutorial + settings strings).

### timer (any line + Enter)
| Command | Meaning | Source |
|---|---|---|
| `timer` | stopwatch | help string |
| `timer 5` | 5-minute countdown | help string |
| `timer 3:30` / `timer 5:30 : laundry` | countdown m:ss, optional name | help string |
| `timer pomo` | pomodoro 25 min / 5 min | "25/5 Pomodoro started" |
| `timer 52 17` | custom pomodoro | help string; "Timer only accepts 2 numbers." |
| `timer p` / `r` / `s`, Esc | pause-resume / restart / stop | help string |
| `timer breathe` | breathing exercise | help string; 4 s in / 4 s hold / 6 s out is **estimated** |
| Click timer = pause, double-click = stop | | "Click to pause / Double-click to stop" |
| Arg regex | `(?:[0-9]+(?:\.[0-9]+)?|\.[0-9]+|[0-9]*:[0-5]?[0-9])` up to 2 | string near 0x…3238 |
| Alerts | notification or full-screen alert, sound | "Show a full-screen alert", "Affects both countdown and pomodoro alert sounds." |

## Slash commands

"/" on a line shows the commands; a command at the end of a line runs on Enter. Command list = the bundled extensions' `extension.json` (date, dice, random, line_format, text_format, line_sort, list_tools, filter_lines, clean_line, checklists, regex, templates, json_tools, finance, business). Types insert / replaceLine / replaceAll / openURL and the `name(arg, arg)` call form come from `antinote-extensions-base-v0.0.1.js` and the dice tutorials (`roll(4d6)`).
Left out on request: the AI extensions (`ai_process`, `ai_providers`, `llm`).
Template texts, quotes and outputs are written new (not copied).

## Not rebuilt
* iCloud sync, Setapp/licence, Sparkle updater (Mac-only or paid parts; Anti Sun is free).
* OCR from dropped screenshots (Mac Vision framework) – not included.
* Touch ID locked notes – replaced by a read-only toggle.
* Vim mode, link shortening ("Antilinks"), right-to-left layout – not included.
