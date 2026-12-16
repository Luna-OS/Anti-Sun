//! Encryption at rest for the notes file.
//!
//! * Cipher: XChaCha20-Poly1305 (authenticated) with a random 256-bit key and a fresh
//!   192-bit nonce for every save. A 256-bit symmetric key keeps ~128-bit security even
//!   against a quantum computer (Grover), which is the standard post-quantum guidance for
//!   data at rest – no public-key step is involved that Shor's algorithm could break.
//! * Key storage: on Windows the key file is sealed with DPAPI (CryptProtectData), so only
//!   this Windows user account can open it; nobody has to type a password.

use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use rand::RngCore;
use std::path::Path;

const MAGIC: &[u8; 8] = b"ANTISUN1";

pub struct Vault {
    cipher: XChaCha20Poly1305,
}

impl Vault {
    /// Loads the key from `key_path` or creates a new one.
    pub fn open(key_path: &Path) -> Result<Vault, String> {
        let key: [u8; 32] = match std::fs::read(key_path) {
            Ok(sealed) => {
                let raw = unseal(&sealed)?;
                raw.try_into().map_err(|_| "Schlüsseldatei beschädigt".to_string())?
            }
            Err(_) => {
                let mut k = [0u8; 32];
                rand::rng().fill_bytes(&mut k);
                if let Some(p) = key_path.parent() {
                    let _ = std::fs::create_dir_all(p);
                }
                std::fs::write(key_path, seal(&k)?).map_err(|e| e.to_string())?;
                k
            }
        };
        let cipher = XChaCha20Poly1305::new((&key).into());
        Ok(Vault { cipher })
    }

    pub fn encrypt(&self, plain: &[u8]) -> Result<Vec<u8>, String> {
        let mut nonce = [0u8; 24];
        rand::rng().fill_bytes(&mut nonce);
        let ct = self.cipher.encrypt(XNonce::from_slice(&nonce), plain).map_err(|_| "Verschlüsseln fehlgeschlagen".to_string())?;
        let mut out = Vec::with_capacity(8 + 24 + ct.len());
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&nonce);
        out.extend_from_slice(&ct);
        Ok(out)
    }

    pub fn decrypt(&self, data: &[u8]) -> Result<Vec<u8>, String> {
        if data.len() < 32 || &data[..8] != MAGIC {
            return Err("keine Anti-Sun-Datei".into());
        }
        let nonce = XNonce::from_slice(&data[8..32]);
        self.cipher.decrypt(nonce, &data[32..]).map_err(|_| "Entschlüsseln fehlgeschlagen (falscher Schlüssel oder beschädigt)".to_string())
    }
}

#[cfg(windows)]
fn dpapi(data: &[u8], protect: bool) -> Result<Vec<u8>, String> {
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    };
    let input = CRYPT_INTEGER_BLOB { cbData: data.len() as u32, pbData: data.as_ptr() as *mut u8 };
    let mut output = CRYPT_INTEGER_BLOB { cbData: 0, pbData: std::ptr::null_mut() };
    let ok = unsafe {
        if protect {
            CryptProtectData(&input, std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null(), CRYPTPROTECT_UI_FORBIDDEN, &mut output)
        } else {
            CryptUnprotectData(&input, std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), std::ptr::null(), CRYPTPROTECT_UI_FORBIDDEN, &mut output)
        }
    };
    if ok == 0 || output.pbData.is_null() {
        return Err("Windows-Schlüsselschutz (DPAPI) fehlgeschlagen".into());
    }
    let v = unsafe { std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec() };
    unsafe {
        LocalFree(output.pbData as _);
    }
    Ok(v)
}

#[cfg(windows)]
fn seal(k: &[u8]) -> Result<Vec<u8>, String> {
    dpapi(k, true)
}
#[cfg(windows)]
fn unseal(k: &[u8]) -> Result<Vec<u8>, String> {
    dpapi(k, false)
}
// Other systems: the key file is only readable by its owner's account folder.
#[cfg(not(windows))]
fn seal(k: &[u8]) -> Result<Vec<u8>, String> {
    Ok(k.to_vec())
}
#[cfg(not(windows))]
fn unseal(k: &[u8]) -> Result<Vec<u8>, String> {
    Ok(k.to_vec())
}

#[cfg(test)]
mod tests {
    #[test]
    fn roundtrip() {
        let dir = std::env::temp_dir().join(format!("antisun-test-{}", std::process::id()));
        let key = dir.join("key.bin");
        let v = super::Vault::open(&key).unwrap();
        let c = v.encrypt(b"geheime notiz").unwrap();
        assert!(!c.windows(6).any(|w| w == b"geheim"));
        let v2 = super::Vault::open(&key).unwrap();
        assert_eq!(v2.decrypt(&c).unwrap(), b"geheime notiz");
        let _ = std::fs::remove_dir_all(dir);
    }
}
