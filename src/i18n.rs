//! Interface languages: Deutsch, English, Español, Français.
//! `tr("German text")` returns the text in the chosen language (German is the key).

use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Mutex;

static LANG: AtomicU8 = AtomicU8::new(0);
static CACHE: Mutex<Option<HashMap<(u8, &'static str), &'static str>>> = Mutex::new(None);

pub const LANGUAGES: [(&str, &str); 4] = [("de", "Deutsch"), ("en", "English"), ("es", "Español"), ("fr", "Français")];

pub fn system_language() -> String {
    let l = sys_locale::get_locale().unwrap_or_default().to_lowercase();
    for (code, _) in LANGUAGES {
        if l.starts_with(code) {
            return code.to_string();
        }
    }
    "en".into()
}

pub fn set_language(code: &str) {
    let i = LANGUAGES.iter().position(|(c, _)| *c == code).unwrap_or(0) as u8;
    LANG.store(i, Ordering::Relaxed);
}

pub fn lang() -> u8 {
    LANG.load(Ordering::Relaxed)
}

/// Key names inside shortcut texts.
fn keys(s: &str, l: u8) -> String {
    let (ctrl, shift, space) = match l {
        2 => ("Ctrl", "Mayús", "Espacio"),
        3 => ("Ctrl", "Maj", "Espace"),
        _ => ("Ctrl", "Shift", "Space"),
    };
    s.replace("Strg", ctrl).replace("Umschalt", shift).replace("Leertaste", space)
}

pub fn tr(s: &'static str) -> &'static str {
    let l = lang();
    if l == 0 {
        return s;
    }
    let mut guard = CACHE.lock().unwrap();
    let cache = guard.get_or_insert_with(HashMap::new);
    if let Some(v) = cache.get(&(l, s)) {
        return v;
    }
    let found = TABLE.iter().find(|r| r.0 == s).map(|r| [r.1, r.2, r.3][l as usize - 1]);
    let out: &'static str = match found {
        Some(t) => t,
        None => Box::leak(keys(s, l).into_boxed_str()),
    };
    cache.insert((l, s), out);
    out
}

/// (Deutsch, English, Español, Français)
const TABLE: &[(&str, &str, &str, &str)] = &[
    ("In die Leere geschickt (Einstellungen → Leere zum Zurückholen)", "Sent to The Void (Settings → Notes to recover)", "Enviada al Vacío (Ajustes → Notas para recuperarla)", "Envoyée dans le Néant (Réglages → Notes pour la récupérer)"),
    ("Gesteckte Notizen bleiben in ihrem Platz", "Slotted notes stay in their slots", "Las notas fijas se quedan en su lugar", "Les notes épinglées restent à leur place"),
    ("Die Notiz ist schon vorne", "This note is already at the front", "La nota ya está delante", "La note est déjà devant"),
    ("Nach vorne geholt", "Moved to front", "Traída al frente", "Ramenée devant"),
    ("Zurück in den Stapel gelegt", "Put back into the stack", "Devuelta a la pila", "Remise dans la pile"),
    ("AutoPaste gestoppt", "AutoPaste stopped", "AutoPaste detenido", "AutoPaste arrêté"),
    ("Timer gestoppt", "Timer stopped", "Temporizador detenido", "Minuteur arrêté"),
    ("Exportiert", "Exported", "Exportado", "Exporté"),
    ("AutoPaste läuft – alles, was du kopierst, landet hier. ESC stoppt.", "AutoPaste is on – everything you copy lands here. ESC stops.", "AutoPaste activo: todo lo que copies llega aquí. ESC lo detiene.", "AutoPaste actif : tout ce que vous copiez arrive ici. Échap arrête."),
    ("Klicken: Pause · Doppelklick: Stopp", "Click: pause · Double-click: stop", "Clic: pausa · Doble clic: detener", "Clic : pause · Double-clic : arrêt"),
    ("Schließen", "Close", "Cerrar", "Fermer"),
    ("Vorherige Notiz (Alt+←)", "Previous note (Alt+←)", "Nota anterior (Alt+←)", "Note précédente (Alt+←)"),
    ("Nächste Notiz (Alt+→)", "Next note (Alt+→)", "Nota siguiente (Alt+→)", "Note suivante (Alt+→)"),
    ("Neue Notiz (Strg+N)", "New note (Ctrl+N)", "Nota nueva (Ctrl+N)", "Nouvelle note (Ctrl+N)"),
    ("Einstellungen (Strg+,)", "Settings (Ctrl+,)", "Ajustes (Ctrl+,)", "Réglages (Ctrl+,)"),
    ("Suchen (Strg+F)", "Search (Ctrl+F)", "Buscar (Ctrl+F)", "Rechercher (Ctrl+F)"),
    ("↩ Stapel", "↩ Stack", "↩ Pila", "↩ Pile"),
    ("Klicken zum Kopieren", "Click to copy", "Clic para copiar", "Cliquer pour copier"),
    ("Kopiert", "Copied", "Copiado", "Copié"),
    ("Ganze Notiz kopiert", "Whole note copied", "Nota completa copiada", "Note entière copiée"),
    ("Ergebnis kopiert", "Result copied", "Resultado copiado", "Résultat copié"),
    ("Schlüsselwörter (in die erste Zeile)", "Keywords (on the first line)", "Palabras clave (en la primera línea)", "Mots-clés (sur la première ligne)"),
    ("Befehle – Enter führt aus", "Commands – Enter runs them", "Comandos: Enter los ejecuta", "Commandes – Entrée les exécute"),
    ("Tab übernimmt den ersten Vorschlag", "Tab takes the first suggestion", "Tab usa la primera sugerencia", "Tab prend la première suggestion"),
    ("Notizen durchsuchen …  („archived“ zeigt das Archiv)", "Search notes …  (\"archived\" shows the archive)", "Buscar notas …  (\"archived\" muestra el archivo)", "Rechercher …  (« archived » affiche les archives)"),
    ("Nichts gefunden", "Nothing found", "No se encontró nada", "Rien trouvé"),
    ("Tastenkürzel", "Shortcuts", "Atajos", "Raccourcis"),
    ("Neue Notiz", "New note", "Nota nueva", "Nouvelle note"),
    ("Vorherige / nächste Notiz (auch Strg+Ü / Strg++ oder wischen)", "Previous / next note (also Ctrl+[ / Ctrl+] or swipe)", "Nota anterior / siguiente (también Ctrl+[ / Ctrl+] o deslizar)", "Note précédente / suivante (aussi Ctrl+[ / Ctrl+] ou glisser)"),
    ("Notiz löschen (landet in der Leere)", "Delete note (goes to The Void)", "Borrar nota (va al Vacío)", "Supprimer la note (va dans le Néant)"),
    ("Suchen", "Search", "Buscar", "Rechercher"),
    ("Immer im Vordergrund", "Always on top", "Siempre visible", "Toujours au premier plan"),
    ("Zur neuesten Notiz", "Go to latest note", "Ir a la nota más reciente", "Aller à la note la plus récente"),
    ("Notiz nach vorne holen", "Bring note to front", "Traer la nota al frente", "Ramener la note devant"),
    ("Gesteckte Notizen (Plätze)", "Slotted notes", "Notas fijas", "Notes épinglées"),
    ("Aktuelle Notiz in einen Platz stecken / zurücklegen", "Put the current note into a slot / back", "Poner la nota actual en un lugar / devolverla", "Mettre la note dans un emplacement / la retirer"),
    ("Notiz exportieren", "Export note", "Exportar nota", "Exporter la note"),
    ("Einstellungen", "Settings", "Ajustes", "Réglages"),
    ("Anti Sun von überall zeigen / verstecken", "Show / hide Anti Sun from anywhere", "Mostrar / ocultar Anti Sun desde cualquier lugar", "Afficher / masquer Anti Sun partout"),
    ("Schlüsselwörter (erste Zeile)", "Keywords (first line)", "Palabras clave (primera línea)", "Mots-clés (première ligne)"),
    ("Zeilen mit = am Ende werden berechnet · name: wert definiert Variablen · 89 miles to km = · $32 USD to JPY =", "Lines ending in = are calculated · name: value defines variables · 89 miles to km = · $32 USD to JPY =", "Las líneas que terminan en = se calculan · nombre: valor define variables · 89 miles to km = · $32 USD to JPY =", "Les lignes finissant par = sont calculées · nom: valeur définit une variable · 89 miles to km = · $32 USD to JPY ="),
    ("Addiert / mittelt alle Zahlen im Text", "Adds / averages every number in the text", "Suma / promedia todos los números del texto", "Additionne / fait la moyenne de tous les nombres"),
    ("Zählt Einträge, Wörter, Zeichen, Sätze", "Counts items, words, characters, sentences", "Cuenta elementos, palabras, caracteres, frases", "Compte éléments, mots, caractères, phrases"),
    ("list: Titel", "list: Title", "list: Título", "list: Titre"),
    ("Jede Zeile wird eine Checkbox · # Überschrift trennt · /x am Zeilenende hakt ab", "Every line becomes a checkbox · # heading splits · /x at the end checks it", "Cada línea es una casilla · # título separa · /x al final la marca", "Chaque ligne devient une case · # titre sépare · /x à la fin coche"),
    ("Syntax-Hervorhebung", "Syntax highlighting", "Resaltado de sintaxis", "Coloration syntaxique"),
    ("Enter startet AutoPaste, ESC stoppt · paste(, ) trennt mit Komma", "Enter starts AutoPaste, ESC stops · paste(, ) separates with a comma", "Enter inicia AutoPaste, ESC lo detiene · paste(, ) separa con coma", "Entrée lance AutoPaste, Échap l'arrête · paste(, ) sépare par une virgule"),
    ("Timer (in jeder Zeile + Enter)", "Timer (any line + Enter)", "Temporizador (cualquier línea + Enter)", "Minuteur (n'importe quelle ligne + Entrée)"),
    ("Stoppuhr", "Stopwatch", "Cronómetro", "Chronomètre"),
    ("Countdown (5 Min. / 3 Min. 30 s)", "Countdown (5 min / 3 min 30 s)", "Cuenta atrás (5 min / 3 min 30 s)", "Compte à rebours (5 min / 3 min 30 s)"),
    ("timer 5:30 : Wäsche", "timer 5:30 : laundry", "timer 5:30 : colada", "timer 5:30 : lessive"),
    ("Countdown mit Namen", "Named countdown", "Cuenta atrás con nombre", "Compte à rebours nommé"),
    ("Pomodoro 25/5 oder eigene Zeiten", "Pomodoro 25/5 or your own times", "Pomodoro 25/5 o tiempos propios", "Pomodoro 25/5 ou durées personnalisées"),
    ("Pause · Neustart · Stopp (oder ESC)", "Pause · restart · stop (or ESC)", "Pausa · reiniciar · detener (o ESC)", "Pause · relancer · arrêter (ou Échap)"),
    ("Atemübung", "Breathing exercise", "Ejercicio de respiración", "Exercice de respiration"),
    ("Befehle", "Commands", "Comandos", "Commandes"),
    ("Tippe / am Zeilenende für über 100 Befehle: Datum, Würfel, Sortieren, Filtern, JSON, Finanzen …", "Type / at the end of a line for 100+ commands: dates, dice, sorting, filters, JSON, finance …", "Escribe / al final de una línea para más de 100 comandos: fechas, dados, ordenar, filtrar, JSON, finanzas …", "Tapez / en fin de ligne pour plus de 100 commandes : dates, dés, tri, filtres, JSON, finances …"),
    ("Beim Windows-Start öffnen", "Open when Windows starts", "Abrir al iniciar Windows", "Ouvrir au démarrage de Windows"),
    ("Tutorial nochmal zeigen", "Show the tutorial again", "Mostrar el tutorial otra vez", "Revoir le tutoriel"),
    ("Tutorial-Seiten löschen", "Delete tutorial pages", "Borrar páginas del tutorial", "Supprimer les pages du tutoriel"),
    ("Tutorial-Seiten gelöscht", "Tutorial pages deleted", "Páginas del tutorial borradas", "Pages du tutoriel supprimées"),
    ("Sprache", "Language", "Idioma", "Langue"),
    ("Immer im Vordergrund (Strg+P)", "Always on top (Ctrl+P)", "Siempre visible (Ctrl+P)", "Toujours au premier plan (Ctrl+P)"),
    ("Anheften beim Start wiederherstellen", "Restore pin state on start", "Restaurar fijado al iniciar", "Restaurer l'épinglage au démarrage"),
    ("Mit neuer Notiz starten", "Start with a new note", "Empezar con una nota nueva", "Démarrer avec une nouvelle note"),
    ("Neue Notiz, wenn ich", "New note when I was away for", "Nota nueva si estuve fuera", "Nouvelle note après"),
    ("weg war (0 = aus)", "(0 = off)", "(0 = desactivado)", "d'absence (0 = désactivé)"),
    ("Hell/Dunkel wie Windows", "Light/dark like Windows", "Claro/oscuro como Windows", "Clair/sombre comme Windows"),
    ("Helles Theme", "Light theme", "Tema claro", "Thème clair"),
    ("Dunkles Theme", "Dark theme", "Tema oscuro", "Thème sombre"),
    ("Plätze hell", "Slots light", "Lugares claro", "Emplacements clair"),
    ("Plätze dunkel", "Slots dark", "Lugares oscuro", "Emplacements sombre"),
    ("Eigenes Theme für gesteckte Notizen", "Own theme for slotted notes", "Tema propio para notas fijas", "Thème propre aux notes épinglées"),
    ("Schriftgröße", "Font size", "Tamaño de letra", "Taille du texte"),
    ("Doppelte Schriftgröße", "Double font size", "Doble tamaño de letra", "Taille du texte doublée"),
    ("Theme importieren …", "Import theme …", "Importar tema …", "Importer un thème …"),
    ("Themes-Ordner öffnen", "Open themes folder", "Abrir carpeta de temas", "Ouvrir le dossier des thèmes"),
    ("Aktuelles Theme speichern …", "Save current theme …", "Guardar tema actual …", "Enregistrer le thème …"),
    ("Eigene Themes sind JSON-Dateien mit Farben wie \"background\": \"#202020\" (dieselben Namen wie im Antinote-Theme-Maker).", "Custom themes are JSON files with colours like \"background\": \"#202020\" (same names as the Antinote theme maker).", "Los temas propios son archivos JSON con colores como \"background\": \"#202020\" (los mismos nombres que el creador de temas de Antinote).", "Les thèmes perso sont des fichiers JSON avec des couleurs comme \"background\": \"#202020\" (mêmes noms que le créateur de thèmes d'Antinote)."),
    ("Strg+C ohne Auswahl kopiert die ganze Notiz", "Ctrl+C with no selection copies the whole note", "Ctrl+C sin selección copia toda la nota", "Ctrl+C sans sélection copie toute la note"),
    ("Schlüsselwort beim Kopieren der ganzen Notiz weglassen", "Skip the keyword when copying a whole note", "Omitir la palabra clave al copiar la nota", "Ignorer le mot-clé en copiant la note"),
    ("Links erkennen (Strg+Klick öffnet)", "Detect links (Ctrl+click opens)", "Detectar enlaces (Ctrl+clic abre)", "Détecter les liens (Ctrl+clic ouvre)"),
    ("Abgehakte Einträge nach unten schieben", "Move checked items to the bottom", "Mover elementos marcados abajo", "Déplacer les éléments cochés en bas"),
    ("Die Leere (gelöschte Notizen)", "The Void (deleted notes)", "El Vacío (notas borradas)", "Le Néant (notes supprimées)"),
    ("Schlüsselwörter aktivieren (math, sum, avg, count, list, code, paste)", "Enable keywords (math, sum, avg, count, list, code, paste)", "Activar palabras clave (math, sum, avg, count, list, code, paste)", "Activer les mots-clés (math, sum, avg, count, list, code, paste)"),
    ("Hauptwährung", "Primary currency", "Moneda principal", "Devise principale"),
    ("Zweitwährung", "Secondary currency", "Moneda secundaria", "Devise secondaire"),
    ("Kurse sind feste Näherungswerte (offline, ohne Konto).", "Rates are fixed estimates (offline, no account).", "Los tipos son aproximados y fijos (sin conexión, sin cuenta).", "Les taux sont des valeurs fixes approximatives (hors ligne, sans compte)."),
    ("Strg+Umschalt+Leertaste holt Anti Sun von überall (nach Neustart)", "Ctrl+Shift+Space brings Anti Sun up from anywhere (after restart)", "Ctrl+Mayús+Espacio abre Anti Sun desde cualquier lugar (tras reiniciar)", "Ctrl+Maj+Espace affiche Anti Sun partout (après redémarrage)"),
    ("Ton, wenn ein Countdown oder Pomodoro endet", "Sound when a countdown or pomodoro ends", "Sonido al terminar una cuenta atrás o pomodoro", "Son à la fin d'un compte à rebours ou pomodoro"),
    ("Großen Hinweis zeigen, wenn ein Timer endet", "Show a big alert when a timer ends", "Mostrar un aviso grande al terminar", "Afficher une grande alerte à la fin"),
    ("Datumsformat (/today …)", "Date format (/today …)", "Formato de fecha (/today …)", "Format de date (/today …)"),
    ("Eigene Vorlagen für /custom_template_1 … 10", "Your templates for /custom_template_1 … 10", "Tus plantillas para /custom_template_1 … 10", "Vos modèles pour /custom_template_1 … 10"),
    ("Anti Sun arbeitet komplett offline.", "Anti Sun works completely offline.", "Anti Sun funciona totalmente sin conexión.", "Anti Sun fonctionne entièrement hors ligne."),
    ("Deine Notizen bleiben auf diesem PC; nichts wird hochgeladen, es gibt keine KI-Funktionen und kein Konto.", "Your notes stay on this PC; nothing is uploaded, there are no AI features and no account.", "Tus notas se quedan en este PC; no se sube nada, no hay IA ni cuenta.", "Vos notes restent sur ce PC ; rien n'est envoyé, pas d'IA ni de compte."),
    ("Notizen sind verschlüsselt: XChaCha20-Poly1305 mit 256-Bit-Schlüssel (sicher auch gegen Quantencomputer), Schlüssel durch dein Windows-Konto geschützt.", "Notes are encrypted: XChaCha20-Poly1305 with a 256-bit key (safe against quantum computers too), key protected by your Windows account.", "Las notas están cifradas: XChaCha20-Poly1305 con clave de 256 bits (segura también frente a ordenadores cuánticos), clave protegida por tu cuenta de Windows.", "Les notes sont chiffrées : XChaCha20-Poly1305 avec une clé de 256 bits (sûre même face aux ordinateurs quantiques), clé protégée par votre compte Windows."),
    ("Kostenlos und quelloffen. Neue Versionen baust du aus dem Quellcode (siehe README).", "Free and open source. Build new versions from the source code (see README).", "Gratis y de código abierto. Compila nuevas versiones desde el código (ver README).", "Gratuit et open source. Compilez les nouvelles versions depuis le code (voir README)."),
    ("Aktionen für die aktuelle Notiz", "Actions for the current note", "Acciones para la nota actual", "Actions pour la note actuelle"),
    ("Löschen  (Strg+D)", "Delete  (Ctrl+D)", "Borrar  (Ctrl+D)", "Supprimer  (Ctrl+D)"),
    ("Nach vorne holen  (Strg+Umschalt+1)", "Bring to front  (Ctrl+Shift+1)", "Traer al frente  (Ctrl+Mayús+1)", "Ramener devant  (Ctrl+Maj+1)"),
    ("Zur neuesten  (Strg+1)", "Latest note  (Ctrl+1)", "Más reciente  (Ctrl+1)", "La plus récente  (Ctrl+1)"),
    ("Exportieren  (Strg+E)", "Export  (Ctrl+E)", "Exportar  (Ctrl+E)", "Exporter  (Ctrl+E)"),
    ("Ausblenden", "Hide", "Ocultar", "Masquer"),
    ("Hilfe  (F1)", "Help  (Ctrl+H)", "Ayuda  (Ctrl+H)", "Aide  (Ctrl+H)"),
    ("Hilfe", "Help", "Ayuda", "Aide"),
    ("Endgültig löschen nach", "Delete for good after", "Borrar definitivamente tras", "Supprimer définitivement après"),
    ("(0 = nie)", "(0 = never)", "(0 = nunca)", "(0 = jamais)"),
    ("Zurückholen", "Recover", "Recuperar", "Récupérer"),
    ("Endgültig löschen", "Delete for good", "Borrar definitivamente", "Supprimer définitivement"),
    ("Wirklich alles endgültig löschen?", "Really delete everything for good?", "¿Borrar todo definitivamente?", "Vraiment tout supprimer ?"),
    ("Ja", "Yes", "Sí", "Oui"),
    ("Nein", "No", "No", "Non"),
    ("Leere leeren", "Empty The Void", "Vaciar el Vacío", "Vider le Néant"),
    ("Jede Änderung wird sofort gespeichert; notes.backup.json hält den Stand davor.", "Every change is saved right away (encrypted); a backup keeps the previous state.", "Cada cambio se guarda al instante (cifrado); una copia guarda el estado anterior.", "Chaque modification est enregistrée aussitôt (chiffrée) ; une sauvegarde garde l'état précédent."),
    ("Ordner öffnen", "Open folder", "Abrir carpeta", "Ouvrir le dossier"),
    ("Alle Notizen exportieren …", "Export all notes …", "Exportar todas las notas …", "Exporter toutes les notes …"),
    ("Textdateien importieren …", "Import text files …", "Importar archivos de texto …", "Importer des fichiers texte …"),
    ("Aktuelle Notiz archivieren (Suche: „archived“)", "Archive current note (search \"archived\")", "Archivar nota actual (buscar \"archived\")", "Archiver la note (rechercher « archived »)"),
    ("Aktuelle Notiz schreibgeschützt", "Current note read-only", "Nota actual de solo lectura", "Note actuelle en lecture seule"),
    ("Allgemein", "General", "General", "Général"),
    ("Darstellung", "Appearance", "Apariencia", "Apparence"),
    ("Editor", "Editor", "Editor", "Éditeur"),
    ("Notizen", "Notes", "Notas", "Notes"),
    ("Schlüsselwörter", "Keywords", "Palabras clave", "Mots-clés"),
    ("Timer", "Timer", "Temporizador", "Minuteur"),
    ("Export", "Export", "Exportar", "Exporter"),
    ("Erweiterungen", "Extensions", "Extensiones", "Extensions"),
    ("Privatsphäre", "Privacy", "Privacidad", "Confidentialité"),
    ("Updates", "Updates", "Actualizaciones", "Mises à jour"),
    ("Theme", "Theme", "Tema", "Thème"),
    ("Einfach losschreiben …   ( / für Befehle · Strg+H für Hilfe )", "Just start typing …   ( / for commands · Ctrl+H for help )", "Empieza a escribir …   ( / para comandos · Ctrl+H ayuda )", "Commencez à écrire …   ( / pour les commandes · Ctrl+H aide )"),
    ("diese Notiz bleibt hier.", "this note stays here.", "esta nota se queda aquí.", "cette note reste ici."),
    ("Platz", "Slot", "Lugar", "Emplacement"),
    ("Summe", "Sum", "Suma", "Somme"),
    ("Durchschnitt", "Average", "Promedio", "Moyenne"),
    ("Zahlen", "numbers", "números", "nombres"),
    ("Einträge", "items", "elementos", "éléments"),
    ("Wörter", "words", "palabras", "mots"),
    ("Zeichen", "characters", "caracteres", "caractères"),
    ("Sätze", "sentences", "frases", "phrases"),
    ("Lesbarkeit", "Readability", "Legibilidad", "Lisibilité"),
    ("Klasse", "Grade", "Nivel", "Niveau"),
    ("erledigt", "done", "hechos", "faits"),
    ("von", "of", "de", "sur"),
    ("Alle Befehle", "All commands", "Todos los comandos", "Toutes les commandes"),
    ("Beispiel", "Example", "Ejemplo", "Exemple"),
    ("Rechnen: Zeilen mit = werden berechnet", "Math: lines with = are calculated", "Cálculo: se calculan las líneas con =", "Calcul : les lignes avec = sont calculées"),
    ("Alle Zahlen addieren", "Add all numbers", "Sumar todos los números", "Additionner tous les nombres"),
    ("Durchschnitt aller Zahlen", "Average of all numbers", "Promedio de todos los números", "Moyenne de tous les nombres"),
    ("Einträge, Wörter, Zeichen zählen", "Count items, words, characters", "Contar elementos, palabras, caracteres", "Compter éléments, mots, caractères"),
    ("Jede Zeile wird eine Checkbox", "Every line becomes a checkbox", "Cada línea es una casilla", "Chaque ligne devient une case"),
    ("Syntax-Hervorhebung (code: py)", "Syntax highlighting (code: py)", "Resaltado de sintaxis (code: py)", "Coloration syntaxique (code: py)"),
    ("AutoPaste: alles Kopierte sammeln", "AutoPaste: collect everything you copy", "AutoPaste: reunir todo lo copiado", "AutoPaste : rassembler tout ce qui est copié"),
    ("Stoppuhr, Countdown, Pomodoro", "Stopwatch, countdown, pomodoro", "Cronómetro, cuenta atrás, pomodoro", "Chronomètre, compte à rebours, pomodoro"),
    ("Dein Countdown ist abgelaufen.", "Your countdown is over.", "Tu cuenta atrás ha terminado.", "Votre compte à rebours est terminé."),
    ("Zeit für eine Pause ☕", "Time for a break ☕", "Hora de un descanso ☕", "C'est l'heure de la pause ☕"),
    ("Zurück an die Arbeit 🍅", "Back to work 🍅", "De vuelta al trabajo 🍅", "Retour au travail 🍅"),
    ("Fertig", "Done", "Listo", "Terminé"),
    ("Einatmen", "Breathe in", "Inspira", "Inspirez"),
    ("Halten", "Hold", "Mantén", "Retenez"),
    ("Ausatmen", "Breathe out", "Espira", "Expirez"),
];
