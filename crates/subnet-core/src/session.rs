//! "Stay signed in": remembers which local account was last signed in.
//! Holds only the account id, never a password or key.

use std::{fs, path::PathBuf};

pub struct SessionStore {
    path: PathBuf,
}

impl SessionStore {
    pub fn open(app_dir: impl Into<PathBuf>) -> Self {
        Self { path: app_dir.into().join("session") }
    }

    pub fn get(&self) -> Option<String> {
        let id = fs::read_to_string(&self.path).ok()?;
        let id = id.trim();
        (!id.is_empty() && id.chars().all(|c| c.is_ascii_hexdigit())).then(|| id.to_owned())
    }

    pub fn set(&self, account_id: &str) -> std::io::Result<()> {
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(&self.path, account_id)
    }

    pub fn clear(&self) {
        let _ = fs::remove_file(&self.path);
    }
}
