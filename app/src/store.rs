//! The save file on disk: one JSON file, written after every change as a temp file plus a rename.
use coven_meta::Save;
use std::path::{Path, PathBuf};

pub struct Store {
    /// None = keep the save in memory only.
    path: Option<PathBuf>,
}

impl Store {
    /// Loads the save, or starts a fresh one (empty bank; Create pays the gift) when there is none.
    /// SIGILS_BANK=n (desktop testing) starts with exactly n moves (no gift) and never touches the file.
    pub fn open() -> (Store, Save) {
        if let Some(n) = std::env::var("SIGILS_BANK").ok().and_then(|s| s.parse().ok()) {
            let mut save = Save::new();
            (save.bank.moves, save.gifted) = (n, true);
            return (Store { path: None }, save);
        }
        // shortcut: no Android save until #16 adds files_dir()
        #[cfg(target_os = "android")]
        return (Store { path: None }, Save::new());
        #[cfg(not(target_os = "android"))]
        {
            let Some(home) = std::env::var_os("HOME") else { return (Store { path: None }, Save::new()) };
            let path = PathBuf::from(home).join(".local/share/starshinesigils/save.json");
            let Some(save) = load(&path) else { return (Store { path: None }, Save::new()) };
            let store = Store { path: Some(path) };
            store.write(&save);
            (store, save)
        }
    }

    pub fn write(&self, save: &Save) {
        let Some(path) = &self.path else { return };
        let tmp = path.with_extension("json.tmp");
        let result = path
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|_| std::fs::write(&tmp, save.to_json()))
            .and_then(|_| std::fs::rename(&tmp, path));
        if let Err(e) = result {
            eprintln!("save failed: {}: {e}", path.display());
        }
    }
}

/// The save at `path`, a fresh one if there is no file yet, or None when the file
/// can't be read or set aside, so the caller keeps memory-only and never overwrites it.
fn load(path: &Path) -> Option<Save> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Some(Save::new()),
        Err(e) => {
            eprintln!("save {}: {e}; playing without saving", path.display());
            return None;
        }
    };
    match Save::from_json(&text) {
        Ok(save) => Some(save),
        Err(e) => {
            let aside = path.with_extension("json.bad");
            if let Err(re) = std::fs::rename(path, &aside) {
                eprintln!("save {}: {e}; could not set aside ({re}), playing without saving", path.display());
                return None;
            }
            eprintln!("save {}: {e}; kept as {}", path.display(), aside.display());
            Some(Save::new())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_starts_fresh_but_unreadable_file_goes_memory_only() {
        let dir = std::env::temp_dir().join(format!("sigils-store-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("save.json");
        let _ = std::fs::remove_file(&path);
        assert!(load(&path).is_some());
        std::fs::write(&path, [0xff, 0xfe, 0x00]).unwrap();
        assert!(load(&path).is_none());
        assert_eq!(std::fs::read(&path).unwrap(), [0xff, 0xfe, 0x00]);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
