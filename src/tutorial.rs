//! First-start tutorial pages, in the same order as the original's tutorial
//! (welcome, math, variables, conversions, sum, avg, count, list, timer, "/", breathe, shortcuts).
//! The wording is new. The welcome page sits in front; "[←]" pages lie behind it.

pub const DE: [&str; 12] = [
    "Willkommen bei Anti Sun!\n\nAm besten benutzt du Anti Sun so: Notizen nie benennen, nie löschen, nie sortieren und dir keine Gedanken um sie machen.\n\nAlles ist vergänglich (Tippfehler auch).\n\n[←] Alt+← oder Strg+Ü zeigt die vorherige Notiz.",
    "math\n\nFunktionen schaltest du mit einem Schlüsselwort in der ersten Zeile ein.\n\nHier sorgt „math“ dafür, dass jede Zeile, die mit = endet, ausgerechnet wird.\n\n240 + (23 / 8) * 6 =\n\n4,25 € für Litschis + 21 € für Mondkuchen =\n\nDa geht noch mehr.\n\n[←] weiter",
    "math\n\nVariablen gehen auch: Name, Doppelpunkt, Zahl.\n\ngäste: 5\nkosten pro gast: 34 €\n\ngäste * kosten pro gast =\n\nVariablen dürfen selbst Rechnungen sein:\n\nstundenlohn: 23,75\ntagesverdienst: stundenlohn * 8 =\nmonatsgehalt: tagesverdienst * 20 =\n\nÄndere den Stundenlohn – alles rechnet sich neu.\n\n[←] weiter",
    "math\n\nUmrechnen klappt mit „to“:\n\n89 miles to km =\n32 oz to lbs =\n20 c to f =\n\n$32 USD to EUR =\n\n€23 =\n(rechnet von deiner Haupt- in die Zweitwährung, einstellbar unter Einstellungen → Schlüsselwörter)\n\n[←] weiter",
    "sum\n\nAddiert alle Zahlen im Text:\n\n2 € für Äpfel, 25 € für Bustickets, 6 € für Kaffee und 4,25 € für eine Brezel.\n\n[←] weiter",
    "avg\n\nDasselbe, nur als Durchschnitt:\n\n2 € für Äpfel, 25 € für Bustickets, 6 € für Kaffee und 4,25 € für eine Brezel.\n\n[←] weiter",
    "count\nTed\nSadie\nCarl\nAndrea\nConnie\n\nZählt die Einträge, Wörter und Zeichen.\n\n[←] weiter",
    "list: Einkauf\n- [ ] Jede Zeile wird automatisch ein Eintrag.\n\n# Mit Überschriften teilst du Listen auf\n- [ ] Abhaken fühlt sich gut an\n- [ ] klick die Box oder schreib /x ans Ende\n- [x] so wie hier\n\n[←] weiter",
    "Probier das: Schreib „timer 5“ in die leere Zeile unten und drück Enter.\n\n\n^^^ genau hier!\n\n„timer“ ist eine Stoppuhr\n„timer 5“ ist ein Countdown\n„timer 3:30“ ist ein Countdown\n„timer pomo“ ist ein Pomodoro\n„timer 52 17“ ist ein eigener Pomodoro\n\n„timer p“ pausiert / setzt fort\n„timer r“ startet neu\n„timer s“ oder Esc stoppt\n\n[←] noch 2!",
    "Und wenn ich was vergesse?\n\nTipp einfach „/help“ oder „/“ in eine leere Zeile. <3\n\n\n^^^ hier probieren\n\n[←] noch 1!",
    "Einatmen.\n\nAusatmen.\n\nSchön.\n\n(„timer breathe“ macht das mit dir zusammen.)\n\n[←]",
    "Geschafft!\n\nStrg+F : Notizen suchen\nStrg+P : Anti Sun im Vordergrund halten\nStrg+D : Notiz löschen\nStrg+1 : zur neuesten Notiz\nStrg+Umschalt+1 : Notiz nach vorne holen\nAlt+← / Alt+→ : vorherige / nächste Notiz\nStrg+H : alle Tastenkürzel\n\nOder fahr mit der Maus an den oberen Rand für die Knöpfe.\n\nIn den Einstellungen (Strg+,) findest du Themes, Schlüsselwörter, Autostart, Sprache und mehr.\n\nJetzt fang mit Strg+N deine erste Notiz an.\n\nBis zur Unendlichkeit und noch viel weiter!",
];

pub const EN: [&str; 12] = [
    "Welcome to Anti Sun!\n\nThe best way to use Anti Sun: never title a note, never delete one, never organise them, never worry about them.\n\nEmbrace impermanence (and typos).\n\n[←] Alt+← (or Ctrl+[) shows the previous note.",
    "math\n\nTurn on features by typing a keyword on the first line.\n\nHere \"math\" makes every line that ends with = get calculated.\n\n240 + (23 / 8) * 6 =\n\n$4.25 for lychees + $21 for moon cakes =\n\nThere is more.\n\n[←] next",
    "math\n\nVariables work too: a name, a colon, a number.\n\nguests: 5\ncost per guest: $34\n\nguests * cost per guest =\n\nVariables can be calculations:\n\nhourly rate: 23.75\ndaily pay: hourly rate * 8 =\nmonthly pay: daily pay * 20 =\n\nChange the hourly rate and everything updates.\n\n[←] next",
    "math\n\nConvert with \"to\":\n\n89 miles to km =\n32 oz to lbs =\n20 c to f =\n\n$32 USD to EUR =\n\n$23 =\n(converts your primary into your secondary currency, see Settings → Keywords)\n\n[←] next",
    "sum\n\nAdds every number in the text:\n\n$2 for apples, $25 for bus tickets, $6 for coffee and $4.25 for a bagel.\n\n[←] next",
    "avg\n\nSame, but the average:\n\n$2 for apples, $25 for bus tickets, $6 for coffee and $4.25 for a bagel.\n\n[←] next",
    "count\nTed\nSadie\nCarl\nAndrea\nConnie\n\nCounts items, words and characters.\n\n[←] next",
    "list: Groceries\n- [ ] Every line becomes an item automatically.\n\n# Split lists with headings\n- [ ] Checking things off feels good\n- [ ] click the box or type /x at the end\n- [x] like this\n\n[←] next",
    "Try this: type \"timer 5\" on the empty line below and press Enter.\n\n\n^^^ right here!\n\n\"timer\" is a stopwatch\n\"timer 5\" is a countdown\n\"timer 3:30\" is a countdown\n\"timer pomo\" is a pomodoro\n\"timer 52 17\" is a custom pomodoro\n\n\"timer p\" pauses / resumes\n\"timer r\" restarts\n\"timer s\" or Esc stops\n\n[←] 2 more!",
    "What if I forget?\n\nJust type \"/help\" or \"/\" on an empty line. <3\n\n\n^^^ try it here\n\n[←] 1 more!",
    "Breathe in.\n\nBreathe out.\n\nNice.\n\n(\"timer breathe\" does it with you.)\n\n[←]",
    "Done!\n\nCtrl+F : search notes\nCtrl+P : keep Anti Sun on top\nCtrl+D : delete note\nCtrl+1 : latest note\nCtrl+Shift+1 : bring note to front\nAlt+← / Alt+→ : previous / next note\nCtrl+H : all shortcuts\n\nOr move the mouse to the top edge for the buttons.\n\nSettings (Ctrl+,) has themes, keywords, autostart, language and more.\n\nNow start your first note with Ctrl+N.\n\nTo infinity and beyond!",
];

pub const ES: [&str; 12] = [
    "¡Bienvenido a Anti Sun!\n\nLa mejor forma de usar Anti Sun: no pongas títulos, no borres, no ordenes y no te preocupes por tus notas.\n\nAcepta lo efímero (y las erratas).\n\n[←] Alt+← muestra la nota anterior.",
    "math\n\nActiva funciones escribiendo una palabra clave en la primera línea.\n\nAquí \"math\" hace que se calcule cada línea que termina en =.\n\n240 + (23 / 8) * 6 =\n\n4,25 € de lichis + 21 € de pasteles de luna =\n\nHay más.\n\n[←] siguiente",
    "math\n\nTambién hay variables: nombre, dos puntos, número.\n\ninvitados: 5\ncoste por invitado: 34 €\n\ninvitados * coste por invitado =\n\nLas variables pueden ser cálculos:\n\ntarifa: 23,75\npor dia: tarifa * 8 =\npor mes: por dia * 20 =\n\nCambia la tarifa y todo se recalcula.\n\n[←] siguiente",
    "math\n\nConvierte con \"to\":\n\n89 miles to km =\n32 oz to lbs =\n20 c to f =\n\n$32 USD to EUR =\n\n€23 =\n(de tu moneda principal a la secundaria, ver Ajustes → Palabras clave)\n\n[←] siguiente",
    "sum\n\nSuma todos los números del texto:\n\n2 € de manzanas, 25 € de billetes, 6 € de café y 4,25 € de un bollo.\n\n[←] siguiente",
    "avg\n\nLo mismo, pero el promedio:\n\n2 € de manzanas, 25 € de billetes, 6 € de café y 4,25 € de un bollo.\n\n[←] siguiente",
    "count\nTed\nSadie\nCarl\nAndrea\nConnie\n\nCuenta elementos, palabras y caracteres.\n\n[←] siguiente",
    "list: Compra\n- [ ] Cada línea se convierte en un elemento.\n\n# Separa listas con títulos\n- [ ] Tachar cosas sienta bien\n- [ ] haz clic en la casilla o escribe /x al final\n- [x] así\n\n[←] siguiente",
    "Prueba esto: escribe \"timer 5\" en la línea vacía de abajo y pulsa Enter.\n\n\n^^^ ¡aquí!\n\n\"timer\" es un cronómetro\n\"timer 5\" es una cuenta atrás\n\"timer 3:30\" es una cuenta atrás\n\"timer pomo\" es un pomodoro\n\"timer 52 17\" es un pomodoro propio\n\n\"timer p\" pausa / continúa\n\"timer r\" reinicia\n\"timer s\" o Esc detiene\n\n[←] ¡2 más!",
    "¿Y si se me olvida?\n\nEscribe \"/help\" o \"/\" en una línea vacía. <3\n\n\n^^^ pruébalo aquí\n\n[←] ¡1 más!",
    "Inspira.\n\nEspira.\n\nGenial.\n\n(\"timer breathe\" lo hace contigo.)\n\n[←]",
    "¡Listo!\n\nCtrl+F : buscar notas\nCtrl+P : Anti Sun siempre visible\nCtrl+D : borrar nota\nCtrl+1 : nota más reciente\nCtrl+Mayús+1 : traer nota al frente\nAlt+← / Alt+→ : nota anterior / siguiente\nCtrl+H : todos los atajos\n\nO lleva el ratón al borde superior para ver los botones.\n\nEn Ajustes (Ctrl+,) hay temas, palabras clave, inicio automático, idioma y más.\n\nAhora empieza tu primera nota con Ctrl+N.\n\n¡Hasta el infinito y más allá!",
];

pub const FR: [&str; 12] = [
    "Bienvenue dans Anti Sun !\n\nLa meilleure façon d'utiliser Anti Sun : ne jamais titrer, supprimer, ranger ou s'inquiéter de ses notes.\n\nAcceptez l'éphémère (et les fautes de frappe).\n\n[←] Alt+← affiche la note précédente.",
    "math\n\nActivez des fonctions avec un mot-clé sur la première ligne.\n\nIci, « math » calcule chaque ligne qui finit par =.\n\n240 + (23 / 8) * 6 =\n\n4,25 € de litchis + 21 € de gâteaux de lune =\n\nCe n'est pas tout.\n\n[←] suite",
    "math\n\nLes variables marchent aussi : un nom, deux-points, un nombre.\n\ninvites: 5\ncout par invite: 34 €\n\ninvites * cout par invite =\n\nUne variable peut être un calcul :\n\ntaux horaire: 23,75\npar jour: taux horaire * 8 =\npar mois: par jour * 20 =\n\nChangez le taux horaire : tout se recalcule.\n\n[←] suite",
    "math\n\nConvertissez avec « to » :\n\n89 miles to km =\n32 oz to lbs =\n20 c to f =\n\n$32 USD to EUR =\n\n€23 =\n(de votre devise principale vers la secondaire, voir Réglages → Mots-clés)\n\n[←] suite",
    "sum\n\nAdditionne tous les nombres du texte :\n\n2 € de pommes, 25 € de tickets de bus, 6 € de café et 4,25 € pour un croissant.\n\n[←] suite",
    "avg\n\nPareil, mais la moyenne :\n\n2 € de pommes, 25 € de tickets de bus, 6 € de café et 4,25 € pour un croissant.\n\n[←] suite",
    "count\nTed\nSadie\nCarl\nAndrea\nConnie\n\nCompte les éléments, mots et caractères.\n\n[←] suite",
    "list: Courses\n- [ ] Chaque ligne devient un élément.\n\n# Séparez les listes par des titres\n- [ ] Cocher fait du bien\n- [ ] cliquez la case ou tapez /x à la fin\n- [x] comme ça\n\n[←] suite",
    "Essayez : tapez « timer 5 » sur la ligne vide ci-dessous et appuyez sur Entrée.\n\n\n^^^ ici !\n\n« timer » est un chronomètre\n« timer 5 » est un compte à rebours\n« timer 3:30 » est un compte à rebours\n« timer pomo » est un pomodoro\n« timer 52 17 » est un pomodoro perso\n\n« timer p » met en pause / reprend\n« timer r » relance\n« timer s » ou Échap arrête\n\n[←] plus que 2 !",
    "Et si j'oublie ?\n\nTapez « /help » ou « / » sur une ligne vide. <3\n\n\n^^^ essayez ici\n\n[←] plus qu'1 !",
    "Inspirez.\n\nExpirez.\n\nParfait.\n\n(« timer breathe » le fait avec vous.)\n\n[←]",
    "Terminé !\n\nCtrl+F : rechercher\nCtrl+P : garder Anti Sun au premier plan\nCtrl+D : supprimer la note\nCtrl+1 : note la plus récente\nCtrl+Maj+1 : ramener la note devant\nAlt+← / Alt+→ : note précédente / suivante\nCtrl+H : tous les raccourcis\n\nOu approchez la souris du bord supérieur pour les boutons.\n\nLes Réglages (Ctrl+,) proposent thèmes, mots-clés, démarrage auto, langue et plus.\n\nCommencez votre première note avec Ctrl+N.\n\nVers l'infini et au-delà !",
];

pub fn pages() -> &'static [&'static str; 12] {
    match crate::i18n::lang() {
        1 => &EN,
        2 => &ES,
        3 => &FR,
        _ => &DE,
    }
}

/// True when the text is one of the tutorial pages in any language.
pub fn is_page(text: &str) -> bool {
    DE.iter().chain(EN.iter()).chain(ES.iter()).chain(FR.iter()).any(|p| *p == text)
}
