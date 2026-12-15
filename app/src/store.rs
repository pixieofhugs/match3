//! The save file on disk: one JSON file, written after every change as a temp file plus a rename.
use coven_meta::Save;
use std::io::Write;
use std::path::{Path, PathBuf};

pub struct Store {
    /// None = keep the save in memory only.
    path: Option<PathBuf>,
    /// True when saving is paused by accident: no readable save, or the last write failed.
    /// SIGILS_BANK runs are memory-only on purpose and never set it, except SIGILS_PAUSED=1, which fakes it for shots.
    paused: std::cell::Cell<bool>,
    /// A save file exists but can't be read (a build older than the save): the launch says so instead of opening as new (#1005).
    pub unreadable: bool,
}

impl Store {
    /// Loads the save, or starts a fresh one (empty bank; Create pays the gift) when there is none.
    /// SIGILS_BANK=n (desktop testing) starts with exactly n moves (no gift) and never touches the file; SIGILS_PAUSED=1 marks saving paused.
    pub fn open() -> (Store, Save) {
        if let Some(n) = test_bank() {
            let mut save = if std::env::var("SIGILS_LADDER").is_ok_and(|v| v == "1") { Save::fresh() } else { Save::new() }; // desktop testing of the wake ladder
            (save.bank.moves, save.gifted) = (n, true);
            let paused = std::env::var("SIGILS_PAUSED").is_ok(); // shoots Main's "saving is paused" notice
            return (Store { path: None, paused: paused.into(), unreadable: false }, save);
        }
        Store::open_in(crate::platform::files_dir())
    }

    /// `dir` None (no files dir) or an unreadable save both leave saving paused.
    fn open_in(dir: Option<PathBuf>) -> (Store, Save) {
        let Some(dir) = dir else { return (Store { path: None, paused: true.into(), unreadable: false }, Save::new()) };
        let path = dir.join("save.json");
        let Some(save) = load(&path) else { return (Store { path: None, paused: true.into(), unreadable: true }, Save::new()) };
        let store = Store { path: Some(path), paused: false.into(), unreadable: false };
        store.write(&save);
        (store, save)
    }

    pub fn paused(&self) -> bool {
        self.paused.get()
    }

    pub fn write(&self, save: &Save) {
        let Some(path) = &self.path else { return };
        let tmp = path.with_extension(format!("json.tmp.{}", std::process::id())); // per process, so two games never share a temp file
        let result = path
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|_| std::fs::File::create(&tmp))
            .and_then(|mut f| {
                f.write_all(save.to_json().as_bytes())?;
                f.sync_all() // else a crash after the rename can leave an empty save
            })
            .and_then(|_| std::fs::rename(&tmp, path))
            .and_then(|_| std::fs::File::open(path.parent().unwrap_or(Path::new(".")))?.sync_all()); // else power loss can bring back the old save
        self.paused.set(result.is_err());
        if let Err(e) = result {
            eprintln!("save failed: {}: {e}", path.display());
        }
    }
}

/// The save at `path`, a fresh one if there is no file yet, or None when the file
/// can't be read or parsed, so the caller keeps memory-only and never overwrites it.
fn load(path: &Path) -> Option<Save> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Some(Save::fresh()),
        Err(e) => {
            eprintln!("save {}: {e}; playing without saving", path.display());
            return None;
        }
    };
    match Save::from_json(&text) {
        Ok(save) => Some(save),
        Err(e) => {
            eprintln!("save {}: {e}; playing without saving, file left untouched", path.display());
            None
        }
    }
}

/// The bank a SIGILS_BANK test run starts with. Some = memory-only, so the real save is never touched;
/// every debug write to the save must check this, not just that SIGILS_BANK is set.
pub fn test_bank() -> Option<u32> {
    static BANK: std::sync::OnceLock<Option<u32>> = std::sync::OnceLock::new(); // read once: draw code asks every frame
    *BANK.get_or_init(|| parse_bank(std::env::var("SIGILS_BANK").ok().as_deref()))
}

fn parse_bank(v: Option<&str>) -> Option<u32> {
    v?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_numeric_sigils_bank_is_a_test_run() {
        let _serial = crate::ui::local::serial();
        assert_eq!(parse_bank(Some("50")), Some(50));
        assert_eq!(parse_bank(Some("yes")), None);
        assert_eq!(parse_bank(Some("")), None);
        assert_eq!(parse_bank(None), None);
    }

    #[test]
    fn missing_file_starts_fresh_but_unreadable_file_goes_memory_only() {
        let _serial = crate::ui::local::serial();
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

    #[test]
    fn unreadable_save_opens_paused() {
        let _serial = crate::ui::local::serial();
        let dir = std::env::temp_dir().join(format!("sigils-store-open-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("save.json"), [0xff, 0xfe, 0x00]).unwrap();
        assert!(Store::open_in(Some(dir.clone())).0.paused());
        assert!(Store::open_in(None).0.paused());
        std::fs::remove_file(dir.join("save.json")).unwrap();
        assert!(!Store::open_in(Some(dir.clone())).0.unreadable, "no save yet is not unreadable");
        assert!(!Store::open_in(Some(dir.clone())).0.paused());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn failed_write_pauses_saving_and_a_good_write_clears_it() {
        let _serial = crate::ui::local::serial();
        let dir = std::env::temp_dir().join(format!("sigils-store-paused-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("save.json");
        // a save.json that is a non-empty directory can't be replaced by the rename
        std::fs::create_dir(&path).unwrap();
        std::fs::write(path.join("x"), "x").unwrap();
        let store = Store { path: Some(path.clone()), paused: false.into(), unreadable: false };
        store.write(&Save::new());
        assert!(store.paused());
        // a good write clears the flag
        std::fs::remove_dir_all(&path).unwrap();
        store.write(&Save::new());
        assert!(!store.paused());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn unparseable_file_goes_memory_only_and_stays_untouched() {
        let _serial = crate::ui::local::serial();
        let dir = std::env::temp_dir().join(format!("sigils-store-bad-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("save.json");
        std::fs::write(&path, "{not json").unwrap();
        assert!(load(&path).is_none());
        let (store, _) = Store::open_in(Some(dir.clone()));
        assert!(store.unreadable && store.paused());
        store.write(&Save::new()); // memory-only: no path, so nothing lands on the file
        assert_eq!(std::fs::read(&path).unwrap(), b"{not json");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
