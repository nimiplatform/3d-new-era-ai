//! Where the key a person gives the assistant is kept (decisions A5 and A6).
//!
//! On the desktop, in the system keychain (Keychain, Credential Manager,
//! Secret Service). With no keychain — a Linux without a graphical session,
//! say — in a file in the settings folder that only its owner can read. In
//! the browser, in the page's own `localStorage`: any script on the page can
//! read it there, and the panel says so. Either way the key never goes
//! through the project: it goes straight to the provider.

/// One key per provider: switching providers does not erase the other's.
#[cfg(not(target_arch = "wasm32"))]
mod native {
    use std::path::PathBuf;

    const SERVICE: &str = "3D New Era AI";

    fn account(provider: &str) -> String {
        format!("assistant-{provider}")
    }

    fn file(provider: &str) -> PathBuf {
        newera_telemetry::config_dir()
            .join("assistant")
            .join(format!("{provider}.key"))
    }

    /// The key kept for the provider, if any.
    pub(crate) fn load(provider: &str) -> Option<String> {
        // A test never reads the machine's keychain: it could ask to be
        // unlocked, and the keys in it are not the test's.
        if cfg!(test) {
            return None;
        }
        if let Ok(entry) = keyring::Entry::new(SERVICE, &account(provider))
            && let Ok(key) = entry.get_password()
            && !key.trim().is_empty()
        {
            return Some(key);
        }
        std::fs::read_to_string(file(provider))
            .ok()
            .map(|k| k.trim().to_owned())
            .filter(|k| !k.is_empty())
    }

    /// Keeps the key, and says where, for the panel to tell the person.
    pub(crate) fn save(provider: &str, key: &str) -> Result<super::Kept, String> {
        if let Ok(entry) = keyring::Entry::new(SERVICE, &account(provider))
            && entry.set_password(key).is_ok()
        {
            // An old copy in a file is not left behind.
            let _ = std::fs::remove_file(file(provider));
            return Ok(super::Kept::Keychain);
        }
        let path = file(provider);
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        write_private(&path, key).map_err(|e| e.to_string())?;
        Ok(super::Kept::File)
    }

    /// Forgets the provider's key, in the keychain and in the file.
    pub(crate) fn forget(provider: &str) {
        if let Ok(entry) = keyring::Entry::new(SERVICE, &account(provider)) {
            let _ = entry.delete_credential();
        }
        let _ = std::fs::remove_file(file(provider));
    }

    /// Writes a file only its owner can read (0600 on Unix). On Windows the
    /// user's settings folder is already theirs alone.
    pub(crate) fn write_private(path: &std::path::Path, text: &str) -> std::io::Result<()> {
        use std::io::Write as _;
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt as _;
            options.mode(0o600);
        }
        let mut f = options.open(path)?;
        f.write_all(text.as_bytes())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            // A file that already existed keeps its old mode: set it again.
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
        }
        Ok(())
    }
}

#[cfg(target_arch = "wasm32")]
mod web {
    fn storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok().flatten()
    }

    fn name(provider: &str) -> String {
        format!("newera-assistant-key-{provider}")
    }

    pub(crate) fn load(provider: &str) -> Option<String> {
        storage()?
            .get_item(&name(provider))
            .ok()
            .flatten()
            .filter(|k| !k.trim().is_empty())
    }

    pub(crate) fn save(provider: &str, key: &str) -> Result<super::Kept, String> {
        storage()
            .ok_or("this browser does not let the page keep anything")?
            .set_item(&name(provider), key)
            .map_err(|_| "the browser refused to keep the key".to_owned())?;
        Ok(super::Kept::Browser)
    }

    pub(crate) fn forget(provider: &str) {
        if let Some(s) = storage() {
            let _ = s.remove_item(&name(provider));
        }
    }
}

/// Where the key was kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kept {
    /// In the system keychain.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    Keychain,
    /// In a file only its owner reads, in the settings folder.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    File,
    /// In this page's `localStorage`.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    Browser,
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) use native::{forget, load, save};
#[cfg(target_arch = "wasm32")]
pub(crate) use web::{forget, load, save};

#[cfg(all(test, unix))]
mod tests {
    /// Only the owner can read the fallback file, even when it already existed
    /// with a wider mode.
    #[test]
    fn the_fallback_file_is_private() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = std::env::temp_dir().join(format!("newera-key-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("x.key");
        std::fs::write(&path, "old").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
        super::native::write_private(&path, "sk-new").unwrap();
        let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "sk-new");
        let _ = std::fs::remove_dir_all(dir);
    }
}
