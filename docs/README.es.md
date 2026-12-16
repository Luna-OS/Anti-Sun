<div align="center">

<img src="../assets/logo.png" width="96" alt="Logo de Anti Sun">

# Anti Sun

**El bloc de notas rápido y gratuito para Windows.**<br>
Sin nombres, sin ordenar – solo escribe.

[![Licencia: MIT](https://img.shields.io/badge/Licencia-MIT-6e56cf?style=flat-square)](../LICENSE)
[![Rust](https://img.shields.io/badge/Rust-stable-orange?style=flat-square&logo=rust)](https://rustup.rs)
![Plataforma](https://img.shields.io/badge/Plataforma-Windows-0078d4?style=flat-square&logo=windows)
[![Versión](https://img.shields.io/badge/Versi%C3%B3n-1.0.2-2ea44f?style=flat-square)](../Cargo.toml)

[Deutsch](../README.md) · [English](README.en.md) · **Español** · [Français](README.fr.md)

<img src="screenshot-es.png" width="340" alt="Captura de Anti Sun">

</div>

---

## ✨ ¿Qué es Anti Sun?

Una nota tras otra, como una pila de papeles. Una palabra clave en la primera línea convierte una nota en una **calculadora**, una **lista de tareas** o un **temporizador**. Todo se guarda automáticamente y cifrado – sin cuenta, sin nube, sin costes.

## 🔑 Palabras clave

Escribe una de ellas en la primera línea de una nota:

| Palabra clave | Qué hace | Ejemplo |
|---|---|---|
| `math` | las líneas con `=` se calculan, `nombre: valor` define variables, se convierten unidades y monedas | `89 miles to km =` |
| `sum` · `avg` · `count` | sumar, promediar, contar | `sum` |
| `list: Título` | cada línea se convierte en una casilla, `/x` la marca | `list: Compras` |
| `code: py` | resaltado de sintaxis | `code: rs` |
| `paste` | AutoPaste – todo lo que copies se recoge aquí | `paste` |

Los **temporizadores** funcionan en cualquier línea: `timer`, `timer 5`, `timer 3:30`, `timer pomo`, `timer 52 17`, `timer breathe`.

## 🧰 Funciones

- 📚 **Pila de notas** – hojear, borrar (va a «el vacío» y se puede recuperar), traer al frente.
- 🪐 **9 espacios fijos** (Mercurio … Plutón) – `Alt+1…9` salta allí, `Alt+Mayús+número` guarda la nota actual.
- ⚡ **Más de 100 comandos `/`** al final de una línea: fecha, dados, azar, mayúsculas/minúsculas, ordenar, filtrar, regex, JSON, finanzas, plantillas …
- 🎨 **13 temas** y temas propios en JSON – por separado para claro/oscuro y para los espacios fijos.
- 🌍 **4 idiomas** – Deutsch, English, Español, Français (se detecta automáticamente, se cambia en Ajustes).
- 🔎 Búsqueda, exportar, siempre visible, icono en la bandeja, atajo global y un breve tutorial al primer inicio.

## ⌨️ Atajos de teclado

| Atajo | Acción |
|---|---|
| `Ctrl+N` | Nueva nota |
| `Alt+←` / `Alt+→` | Nota anterior / siguiente (o deslizar) |
| `Ctrl+D` | Borrar nota |
| `Ctrl+F` | Buscar |
| `Ctrl+P` | Siempre visible |
| `Ctrl+1` | Nota más reciente |
| `Ctrl+Mayús+1` | Traer la nota al frente |
| `Ctrl+E` | Exportar nota |
| `Ctrl+,` | Ajustes |
| `Ctrl+Mayús+Espacio` | Mostrar / ocultar Anti Sun desde cualquier lugar |
| `Ctrl+H` / `F1` | Ayuda |

## 🔒 Privacidad y seguridad

- **Sin conexiones de red, sin cuentas, sin IA** – todo se queda en tu ordenador.
- Las notas solo se guardan cifradas en disco (`notes.enc`, **XChaCha20-Poly1305**, clave de 256 bits, nonce nuevo en cada guardado).
- **Seguro frente a ordenadores cuánticos:** no hay ningún paso de clave pública que un ordenador cuántico (Shor) pueda romper; frente a Grover quedan 128 bits de seguridad.
- La clave (`key.bin`) está vinculada a tu cuenta de Windows mediante **DPAPI** – no hace falta contraseña.
- Ubicación: `%APPDATA%\AntiSun`

## 💿 Instalar

Descarga **`Anti-Sun-Setup.exe`** desde [Releases](https://github.com/Luna-OS/Anti-Sun/releases) y ejecútalo. Sin permisos de administrador, sin anuncios, sin siguiente-siguiente-finalizar – el instalador es un pequeño eclipse: al instalar, la luna se desliza delante del sol.

<div align="center"><img src="setup-es.png" width="720" alt="Anti Sun Setup"></div>

- Se instala en `%LOCALAPPDATA%\Programs\Anti Sun`, con entrada en el menú Inicio y acceso directo en el escritorio (opcional).
- **Quitar:** Configuración de Windows → Aplicaciones → Anti Sun. El sol vuelve a salir; tus notas se quedan, salvo que decidas borrarlas también.
- Sin ventana: `Anti-Sun-Setup.exe --silent` (y `--no-desktop`), quitar con `uninstall.exe --uninstall --silent`.

## 🛠️ Compilarlo tú mismo

Requisito: [Rust](https://rustup.rs) (stable).

```bash
cargo build --release
```

El archivo final está en `target/release/anti-sun.exe` – basta con ejecutarlo, no requiere instalación.

```bash
cargo test
```

Compilar el instalador (lleva la app dentro):

```bash
cargo build --release -p anti-sun
cargo build --release -p anti-sun-setup
```

→ `target/release/anti-sun-setup.exe`. En cada push, GitHub Actions compila y prueba ambos en Windows; con una etiqueta (`1.0.2` o `v1.0.2`) el instalador se adjunta automáticamente a la release.

<details>
<summary><b>📁 Estructura del proyecto</b></summary>

| Archivo | Contenido |
|---|---|
| `src/main.rs` | inicio, ventana, `--screenshot <archivo.png>` |
| `src/app.rs` | ventana, barra de herramientas, editor, búsqueda, ajustes, espacios, temporizador |
| `src/style.rs` | detección de palabras clave, coloreado del texto |
| `src/calc.rs` | `math`, `sum`, `avg`, `count`, unidades, monedas |
| `src/timer.rs` | cronómetro, cuenta atrás, Pomodoro, respiración |
| `src/commands.rs` | todos los comandos `/` |
| `src/i18n.rs`, `src/tutorial.rs` | traducciones y tutorial |
| `src/theme.rs`, `src/theme_data.rs` | temas y archivos de tema |
| `src/store.rs`, `src/crypto.rs` | guardado y cifrado |
| `src/hotkey.rs`, `src/tray.rs` | atajo global, icono de bandeja |
| `installer/` | el instalador (interfaz de eclipse, instalar/quitar) |
| `MECHANICS.md` | de dónde vienen los valores |

</details>

## 📄 Licencia

[MIT](../LICENSE) – haz con él lo que quieras.
