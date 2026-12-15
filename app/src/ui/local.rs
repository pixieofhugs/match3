//! Process-wide state with the `Cell`/`RefCell` call-site API.
//! `thread_local!` costs one pthread key per static on Android, and bionic caps keys at 128 (#1017).
//! Not re-entrant: never touch the same `Local` from inside its own `with_borrow*` closure or while a guard is alive.
use std::sync::{Mutex, MutexGuard};

pub struct Local<T>(Mutex<T>);

impl<T> Local<T> {
    pub const fn new(v: T) -> Self {
        Self(Mutex::new(v))
    }
    pub fn with<R>(&self, f: impl FnOnce(&Self) -> R) -> R {
        f(self)
    }
    pub fn borrow(&self) -> MutexGuard<'_, T> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
    pub fn borrow_mut(&self) -> MutexGuard<'_, T> {
        self.borrow()
    }
    pub fn with_borrow<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        f(&self.borrow())
    }
    pub fn with_borrow_mut<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        f(&mut self.borrow())
    }
    pub fn set(&self, v: T) {
        *self.borrow() = v;
    }
    pub fn replace(&self, v: T) -> T {
        std::mem::replace(&mut *self.borrow(), v)
    }
    pub fn take(&self) -> T
    where
        T: Default,
    {
        std::mem::take(&mut *self.borrow())
    }
    pub fn get(&self) -> T
    where
        T: Copy,
    {
        *self.borrow()
    }
}

/// Tests share every `Local` across libtest threads; a test that sets or reads one holds this first.
#[cfg(test)]
pub fn serial() -> MutexGuard<'static, ()> {
    static SERIAL: Mutex<()> = Mutex::new(());
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    fn count(dir: &Path) -> usize {
        let mut n = 0;
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                n += count(&p);
            } else if p.extension().is_some_and(|x| x == "rs") && !p.ends_with("ui/local.rs") {
                let s = std::fs::read_to_string(&p).unwrap();
                for (at, _) in s.match_indices("thread_local!") {
                    if s[..at].lines().next_back().is_some_and(|l| l.trim_start().starts_with("//")) {
                        continue;
                    }
                    let open = at + s[at..].find(['{', '(']).unwrap();
                    let (mut depth, mut end) = (0, open);
                    for (i, c) in s[open..].char_indices() {
                        depth += i32::from(matches!(c, '{' | '(')) - i32::from(matches!(c, '}' | ')'));
                        if depth == 0 {
                            end = open + i;
                            break;
                        }
                    }
                    n += s[open..end].split_whitespace().filter(|w| *w == "static").count();
                }
            }
        }
        n
    }

    /// Every `thread_local!` static takes a pthread key on Android, where bionic allows 128 per process (#1017).
    #[test]
    fn few_thread_locals() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let n = ["src", "../core/src", "../meta/src"].iter().map(|d| count(&root.join(d))).sum::<usize>();
        assert!(n <= 7, "{n} thread_local! statics in app, core and meta (max 7, the non-Send texture, sound and font handles): Android aborts 'out of TLS keys' past 128 pthread keys. Use `static X: Local<T>` from ui::local instead (#1017).");
    }
}
