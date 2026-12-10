//! Local media (avatars, banners, server icons). Files are checked by their
//! content, not by the name the user gave them, and stored under a random name.

use std::{fs, path::PathBuf};

use crate::account::new_id;

pub const MEDIA_MAX_BYTES: usize = 10 * 1024 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum MediaError {
    #[error("unsupported_type")]
    UnsupportedType,
    #[error("too_large")]
    TooLarge,
    #[error("storage: {0}")]
    Storage(String),
}

impl MediaError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::UnsupportedType => "unsupported_type",
            Self::TooLarge => "too_large",
            Self::Storage(_) => "storage",
        }
    }
}

/// Detects the image type from its first bytes.
pub fn sniff(bytes: &[u8]) -> Option<&'static str> {
    match bytes {
        [0x89, b'P', b'N', b'G', ..] => Some("png"),
        [0xFF, 0xD8, 0xFF, ..] => Some("jpg"),
        [b'G', b'I', b'F', b'8', ..] => Some("gif"),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some("webp"),
        _ => None,
    }
}

pub struct MediaStore {
    dir: PathBuf,
}

impl MediaStore {
    pub fn open(app_dir: impl Into<PathBuf>) -> Self {
        Self { dir: app_dir.into().join("media") }
    }

    pub fn dir(&self) -> &PathBuf {
        &self.dir
    }

    /// Saves an image and returns its new file name.
    pub fn save(&self, bytes: &[u8]) -> Result<String, MediaError> {
        if bytes.len() > MEDIA_MAX_BYTES {
            return Err(MediaError::TooLarge);
        }
        let ext = sniff(bytes).ok_or(MediaError::UnsupportedType)?;
        fs::create_dir_all(&self.dir).map_err(|e| MediaError::Storage(e.to_string()))?;
        let name = format!("{}.{ext}", new_id());
        fs::write(self.dir.join(&name), bytes).map_err(|e| MediaError::Storage(e.to_string()))?;
        Ok(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sniffs_and_saves() {
        let dir = tempfile::tempdir().unwrap();
        let store = MediaStore::open(dir.path());
        let gif = b"GIF89a\x01\x00\x01\x00".to_vec();
        let name = store.save(&gif).unwrap();
        assert!(name.ends_with(".gif"));
        assert!(matches!(store.save(b"<script>"), Err(MediaError::UnsupportedType)));
        assert!(matches!(store.save(&vec![0x89; MEDIA_MAX_BYTES + 1]), Err(MediaError::TooLarge)));
    }
}
