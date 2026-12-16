//! The actual work: copy Anti Sun, create shortcuts, register / unregister it.
//! Everything is per user (no admin rights): %LOCALAPPDATA%\Programs\Anti Sun.

use std::path::{Path, PathBuf};

/// The Anti Sun program carried inside the installer, deflate-packed (see build.rs).
static PAYLOAD: &[u8] = include_bytes!(env!("ANTI_SUN_PAYLOAD"));

fn unpack() -> Result<Vec<u8>, Fail> {
    let mut out = Vec::new();
    std::io::Read::read_to_end(&mut flate2::read::DeflateDecoder::new(PAYLOAD), &mut out).map_err(|e| Fail::Other(e.to_string()))?;
    Ok(out)
}

pub const APP_NAME: &str = "Anti Sun";
pub const EXE_NAME: &str = "anti-sun.exe";
pub const UNINSTALLER: &str = "uninstall.exe";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const UNINSTALL_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\AntiSun";
const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

pub enum Fail {
    /// The program file is locked because Anti Sun is running.
    Running,
    Other(String),
}

impl From<std::io::Error> for Fail {
    fn from(e: std::io::Error) -> Self {
        // 32 = sharing violation, 5 = access denied (both: the .exe is in use)
        if cfg!(windows) && matches!(e.raw_os_error(), Some(32) | Some(5)) {
            Fail::Running
        } else {
            Fail::Other(e.to_string())
        }
    }
}

pub fn default_dir() -> PathBuf {
    dirs::data_local_dir().unwrap_or_else(|| PathBuf::from(".")).join("Programs").join(APP_NAME)
}

/// Always install into a folder of our own, so uninstalling never touches anything else.
pub fn own_folder(picked: PathBuf) -> PathBuf {
    if picked.file_name().is_some_and(|n| n == APP_NAME) {
        picked
    } else {
        picked.join(APP_NAME)
    }
}

pub fn is_installed(dir: &Path) -> bool {
    dir.join(EXE_NAME).is_file()
}

fn start_menu_link() -> Option<PathBuf> {
    dirs::data_dir().map(|d| d.join(r"Microsoft\Windows\Start Menu\Programs").join(format!("{APP_NAME}.lnk")))
}

fn desktop_link() -> Option<PathBuf> {
    dirs::desktop_dir().map(|d| d.join(format!("{APP_NAME}.lnk")))
}

/// %APPDATA%\AntiSun – the user's notes and settings (same path as the app uses).
fn notes_dir() -> Option<PathBuf> {
    dirs::data_dir().map(|d| d.join("AntiSun"))
}

pub fn install(dir: &Path, desktop: bool, progress: &dyn Fn(f32)) -> Result<(), Fail> {
    if cfg!(not(windows)) {
        return simulate(progress);
    }
    std::fs::create_dir_all(dir)?;
    progress(0.1);
    let program = unpack()?;
    progress(0.3);
    std::fs::write(dir.join(EXE_NAME), &program)?;
    progress(0.55);
    let me = std::env::current_exe()?;
    let uninstaller = dir.join(UNINSTALLER);
    if me.canonicalize().ok() != uninstaller.canonicalize().ok() {
        // an old uninstaller may be running only if the user started it – then keep the old one
        let _ = std::fs::copy(&me, &uninstaller);
    }
    progress(0.7);
    let exe = dir.join(EXE_NAME);
    if let Some(l) = start_menu_link() {
        shortcut(&exe, dir, &l)?;
    }
    if let Some(l) = desktop_link() {
        if desktop {
            shortcut(&exe, dir, &l)?;
        } else {
            let _ = std::fs::remove_file(l);
        }
    }
    progress(0.85);
    register(dir, program.len());
    progress(1.0);
    Ok(())
}

pub fn uninstall(dir: &Path, delete_notes: bool, progress: &dyn Fn(f32)) -> Result<(), Fail> {
    if cfg!(not(windows)) {
        return simulate(progress);
    }
    let exe = dir.join(EXE_NAME);
    if exe.exists() {
        std::fs::remove_file(&exe)?;
    }
    progress(0.4);
    for l in [start_menu_link(), desktop_link()].into_iter().flatten() {
        let _ = std::fs::remove_file(l);
    }
    reg(&["delete", UNINSTALL_KEY, "/f"]);
    reg(&["delete", RUN_KEY, "/v", "AntiSun", "/f"]);
    progress(0.7);
    if delete_notes {
        if let Some(n) = notes_dir() {
            if n.is_dir() {
                std::fs::remove_dir_all(n)?;
            }
        }
    }
    progress(1.0);
    Ok(())
}

/// After uninstalling: the uninstaller cannot delete itself while it runs, so a hidden
/// cmd waits for it to exit and then removes the install folder (only our own "Anti Sun" folder).
pub fn remove_folder_after_exit(dir: &Path) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        if dir.file_name().is_some_and(|n| n == APP_NAME) {
            let d = dir.display();
            let script = format!(
                "/C for /L %i in (1,1,30) do (ping -n 2 127.0.0.1 >nul & rmdir /S /Q \"{d}\" 2>nul & if not exist \"{d}\" exit)"
            );
            let _ = std::process::Command::new("cmd").raw_arg(script).creation_flags(0x0800_0000).spawn();
        }
    }
    #[cfg(not(windows))]
    let _ = dir;
}

pub fn launch(dir: &Path) {
    let exe = dir.join(EXE_NAME);
    let _ = std::process::Command::new(&exe).current_dir(dir).spawn();
}

#[cfg(windows)]
fn shortcut(target: &Path, dir: &Path, link: &Path) -> Result<(), Fail> {
    let mut sl = mslnk::ShellLink::new(target).map_err(|e| Fail::Other(format!("{e:?}")))?;
    sl.set_working_dir(Some(dir.display().to_string()));
    sl.set_icon_location(Some(target.display().to_string()));
    if let Some(p) = link.parent() {
        std::fs::create_dir_all(p)?;
    }
    sl.create_lnk(link).map_err(|e| Fail::Other(format!("{e:?}")))?;
    Ok(())
}

#[cfg(not(windows))]
fn shortcut(_: &Path, _: &Path, _: &Path) -> Result<(), Fail> {
    Ok(())
}

/// Entry in Settings → Apps, so Anti Sun can be removed the normal Windows way too.
fn register(dir: &Path, bytes: usize) {
    let exe = dir.join(EXE_NAME).display().to_string();
    let un = format!("\"{}\" --uninstall", dir.join(UNINSTALLER).display());
    let size_kb = (bytes / 1024).to_string();
    let loc = dir.display().to_string();
    for (name, kind, value) in [
        ("DisplayName", "REG_SZ", APP_NAME),
        ("DisplayVersion", "REG_SZ", VERSION),
        ("Publisher", "REG_SZ", "Luna-OS"),
        ("DisplayIcon", "REG_SZ", exe.as_str()),
        ("InstallLocation", "REG_SZ", loc.as_str()),
        ("UninstallString", "REG_SZ", un.as_str()),
        ("NoModify", "REG_DWORD", "1"),
        ("NoRepair", "REG_DWORD", "1"),
        ("EstimatedSize", "REG_DWORD", size_kb.as_str()),
    ] {
        reg(&["add", UNINSTALL_KEY, "/v", name, "/t", kind, "/d", value, "/f"]);
    }
}

fn reg(args: &[&str]) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("reg").args(args).creation_flags(0x0800_0000).status();
    }
    #[cfg(not(windows))]
    let _ = args;
}

/// Preview on Linux/macOS: nothing is written, the progress just runs.
fn simulate(progress: &dyn Fn(f32)) -> Result<(), Fail> {
    for i in 1..=10 {
        std::thread::sleep(std::time::Duration::from_millis(120));
        progress(i as f32 / 10.0);
    }
    Ok(())
}
