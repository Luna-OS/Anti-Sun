//! Finds the Anti Sun program that the installer carries inside itself and,
//! for Windows, adds the icon, version info and a manifest (no admin rights).
use std::path::PathBuf;

fn main() {
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target = std::env::var("TARGET").unwrap_or_default();
    let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("..");
    let exe = if target_os == "windows" { "anti-sun.exe" } else { "anti-sun" };
    println!("cargo:rerun-if-env-changed=ANTI_SUN_EXE");

    let candidates: Vec<PathBuf> = match std::env::var("ANTI_SUN_EXE") {
        Ok(p) => vec![PathBuf::from(p)],
        Err(_) => vec![root.join("target").join(&target).join("release").join(exe), root.join("target/release").join(exe)],
    };
    let payload = candidates.iter().find(|p| p.is_file()).cloned();
    let payload = match payload {
        Some(p) => p.canonicalize().unwrap(),
        None if target_os == "windows" => panic!(
            "\n\nanti-sun.exe nicht gefunden ({:?}).\nErst die App bauen: cargo build --release -p anti-sun\n",
            candidates
        ),
        None => {
            // preview build on Linux/macOS: empty payload, installing is only simulated
            let p = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("empty");
            std::fs::write(&p, b"").unwrap();
            p
        }
    };
    println!("cargo:rerun-if-changed={}", payload.display());
    // packed with deflate so the setup stays small; unpacked again while installing
    let packed = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("anti-sun.deflate");
    let raw = std::fs::read(&payload).unwrap();
    let mut enc = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::best());
    std::io::Write::write_all(&mut enc, &raw).unwrap();
    std::fs::write(&packed, enc.finish().unwrap()).unwrap();
    println!("cargo:rustc-env=ANTI_SUN_PAYLOAD={}", packed.display());

    if target_os == "windows" {
        let mut res = winresource::WindowsResource::new();
        if target.ends_with("-gnu") && !cfg!(windows) {
            res.set_toolkit_path("/usr/bin");
            res.set_windres_path("x86_64-w64-mingw32-windres");
            res.set_ar_path("x86_64-w64-mingw32-ar");
        }
        res.set_icon("setup.ico");
        res.set("FileDescription", "Anti Sun Setup");
        res.set("ProductName", "Anti Sun");
        res.set("CompanyName", "Luna-OS");
        res.set("LegalCopyright", "MIT");
        res.set_manifest(
            r#"<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
<trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges>
<requestedExecutionLevel level="asInvoker" uiAccess="false"/>
</requestedPrivileges></security></trustInfo>
<application xmlns="urn:schemas-microsoft-com:asm.v3"><windowsSettings>
<dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
</windowsSettings></application>
</assembly>"#,
        );
        res.compile().expect("Windows-Ressourcen (Icon/Manifest) konnten nicht erstellt werden");
    }
}
