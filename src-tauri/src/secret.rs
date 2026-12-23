//! Hasła szyfruje Windows (DPAPI): odczyta je tylko to samo konto Windowsa na tym samym komputerze.
use zeroize::Zeroizing;

#[cfg(windows)]
mod imp {
    use super::*;
    use base64::{engine::general_purpose::STANDARD as B64, Engine};
    use windows::Win32::Foundation::{LocalFree, HLOCAL};
    use windows::Win32::Security::Cryptography::*;

    const ENTROPY: &[u8] = b"app.kenix.accounts/v1";

    fn blob(b: &[u8]) -> CRYPT_INTEGER_BLOB {
        CRYPT_INTEGER_BLOB { cbData: b.len() as u32, pbData: b.as_ptr() as *mut u8 }
    }
    unsafe fn take(out: CRYPT_INTEGER_BLOB) -> Zeroizing<Vec<u8>> {
        let s = std::slice::from_raw_parts_mut(out.pbData, out.cbData as usize);
        let v = Zeroizing::new(s.to_vec());
        s.fill(0);
        let _ = LocalFree(Some(HLOCAL(out.pbData as *mut _)));
        v
    }
    pub fn seal(plain: &str) -> Result<String, String> {
        let mut out = CRYPT_INTEGER_BLOB::default();
        unsafe {
            CryptProtectData(&blob(plain.as_bytes()), None, Some(&blob(ENTROPY)), None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut out)
                .map_err(|e| format!("Windows could not encrypt the password: {e}"))?;
            Ok(B64.encode(&*take(out)))
        }
    }
    pub fn open(sealed: &str) -> Result<Zeroizing<String>, String> {
        let data = B64.decode(sealed).map_err(|_| "The saved password is damaged. Enter it again in Edit account.".to_string())?;
        let mut out = CRYPT_INTEGER_BLOB::default();
        unsafe {
            CryptUnprotectData(&blob(&data), None, Some(&blob(ENTROPY)), None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut out)
                .map_err(|_| "Windows could not decrypt this password. It was saved on another PC or by another Windows user. Enter it again in Edit account.".to_string())?;
            let v = take(out);
            String::from_utf8(v.to_vec()).map(Zeroizing::new).map_err(|_| "The saved password is damaged.".into())
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::*;
    pub fn seal(_: &str) -> Result<String, String> { Err("Passwords can only be saved on Windows.".into()) }
    pub fn open(_: &str) -> Result<Zeroizing<String>, String> { Err("Passwords can only be read on Windows.".into()) }
}

pub use imp::{open, seal};
