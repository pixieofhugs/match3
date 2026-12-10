//! The save file on disk: one JSON file, written after every change as a temp file plus a rename.
use coven_meta::Save;
use std::path::PathBuf;

pub struct Store {
    /// None = keep the save in memory only.
    path: Option<PathBuf>,
}

impl Store {
    /// Loads the save, or starts a fresh one (with the starter gift) when there is none.
    /// SIGILS_BANK=n (desktop testing) starts with n moves and never touches the file.
    pub fn open() -> (Store, Save) {
        if let Some(n) = std::env::var("SIGILS_BANK").ok().and_then(|s| s.parse().ok()) {
            let mut save = Save::new();
            save.bank.moves = n;
            return (Store { path: None }, save);
        }
        // shortcut: no Android save until #16 adds files_dir()
        #[cfg(target_os = "android")]
        return (Store { path: None }, Save::new());
        #[cfg(not(target_os = "android"))]
        {
            let Some(home) = std::env::var_os("HOME") else { return (Store { path: None }, Save::new()) };
            let path = PathBuf::from(home).join(".local/share/starshinesigils/save.json");
            let save = match std::fs::read_to_string(&path) {
                Ok(text) => Save::from_json(&text).unwrap_or_else(|e| {
                    // keep the unreadable file rather than overwrite it with a fresh save
                    let aside = path.with_extension("json.bad");
                    eprintln!("save {}: {e}; kept as {}", path.display(), aside.display());
                    let _ = std::fs::rename(&path, aside);
                    Save::new()
                }),
                Err(_) => Save::new(),
            };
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
