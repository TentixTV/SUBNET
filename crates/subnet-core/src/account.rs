//! Local accounts.
//!
//! SUBNET has no central server: an account lives on this device. The password
//! is never stored, only an Argon2id hash of it. Later phases attach a
//! cryptographic identity (key pair) to the account for peer-to-peer use.

use std::{
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use rand_core::{OsRng, RngCore};
use serde::{Deserialize, Serialize};

const STORE_FILE: &str = "accounts.json";
const STORE_VERSION: u32 = 1;

pub const USERNAME_MIN: usize = 3;
pub const USERNAME_MAX: usize = 24;
pub const DISPLAY_NAME_MAX: usize = 32;
pub const PASSWORD_MIN: usize = 8;

#[derive(Debug, thiserror::Error)]
pub enum AccountError {
    #[error("username_invalid")]
    UsernameInvalid,
    #[error("username_taken")]
    UsernameTaken,
    #[error("display_name_invalid")]
    DisplayNameInvalid,
    #[error("password_too_short")]
    PasswordTooShort,
    #[error("email_invalid")]
    EmailInvalid,
    #[error("email_taken")]
    EmailTaken,
    #[error("invalid_credentials")]
    InvalidCredentials,
    #[error("storage: {0}")]
    Storage(String),
}

impl AccountError {
    /// Stable machine-readable code for the UI.
    pub fn code(&self) -> &'static str {
        match self {
            Self::UsernameInvalid => "username_invalid",
            Self::UsernameTaken => "username_taken",
            Self::DisplayNameInvalid => "display_name_invalid",
            Self::PasswordTooShort => "password_too_short",
            Self::EmailInvalid => "email_invalid",
            Self::EmailTaken => "email_taken",
            Self::InvalidCredentials => "invalid_credentials",
            Self::Storage(_) => "storage",
        }
    }
}

/// Public view of an account (never contains the hash).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub id: String,
    pub username: String,
    pub display_name: String,
    pub created_at: u64,
    /// Contact address. Older accounts have none yet.
    #[serde(default)]
    pub email: String,
}

pub const EMAIL_MAX: usize = 254;

/// Trims and lowercases an e-mail address and checks its shape:
/// one `@`, something before it, a dot in the domain, no spaces.
pub fn normalize_email(raw: &str) -> Result<String, AccountError> {
    let e = raw.trim().to_lowercase();
    let ok = e.len() <= EMAIL_MAX
        && !e.chars().any(|c| c.is_whitespace() || c.is_control())
        && match e.split_once('@') {
            Some((local, domain)) => {
                !local.is_empty()
                    && !domain.contains('@')
                    && domain.contains('.')
                    && !domain.starts_with('.')
                    && !domain.ends_with('.')
                    && !domain.contains("..")
            }
            None => false,
        };
    if ok { Ok(e) } else { Err(AccountError::EmailInvalid) }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StoredAccount {
    #[serde(flatten)]
    account: Account,
    password_hash: String,
}

#[derive(Serialize, Deserialize)]
struct StoreFile {
    version: u32,
    accounts: Vec<StoredAccount>,
}

pub struct AccountStore {
    path: PathBuf,
}

impl AccountStore {
    /// Opens (or lazily creates) the store inside `dir`.
    pub fn open(dir: impl AsRef<Path>) -> Self {
        Self { path: dir.as_ref().join(STORE_FILE) }
    }

    pub fn list(&self) -> Result<Vec<Account>, AccountError> {
        Ok(self.load()?.accounts.into_iter().map(|s| s.account).collect())
    }

    pub fn create(&self, username: &str, display_name: &str, password: &str) -> Result<Account, AccountError> {
        self.create_inner(username, display_name, password, String::new())
    }

    /// Creates an account with a required e-mail address.
    pub fn create_with_email(&self, username: &str, display_name: &str, email: &str, password: &str) -> Result<Account, AccountError> {
        let email = normalize_email(email)?;
        self.create_inner(username, display_name, password, email)
    }

    /// Sets or changes the e-mail address of an account.
    pub fn set_email(&self, id: &str, email: &str) -> Result<Account, AccountError> {
        let email = normalize_email(email)?;
        let mut file = self.load()?;
        if file.accounts.iter().any(|a| a.account.email == email && a.account.id != id) {
            return Err(AccountError::EmailTaken);
        }
        let stored = file.accounts.iter_mut().find(|a| a.account.id == id).ok_or(AccountError::InvalidCredentials)?;
        stored.account.email = email;
        let acc = stored.account.clone();
        self.save(&file)?;
        Ok(acc)
    }

    fn create_inner(&self, username: &str, display_name: &str, password: &str, email: String) -> Result<Account, AccountError> {
        let username = normalize_username(username)?;
        let display_name = display_name.trim();
        let display_name = if display_name.is_empty() { username.clone() } else { display_name.to_owned() };
        if display_name.chars().count() > DISPLAY_NAME_MAX || display_name.chars().any(char::is_control) {
            return Err(AccountError::DisplayNameInvalid);
        }
        if password.chars().count() < PASSWORD_MIN {
            return Err(AccountError::PasswordTooShort);
        }

        let mut file = self.load()?;
        if file.accounts.iter().any(|a| a.account.username == username) {
            return Err(AccountError::UsernameTaken);
        }
        if !email.is_empty() && file.accounts.iter().any(|a| a.account.email == email) {
            return Err(AccountError::EmailTaken);
        }

        let password_hash = hash(password)?;

        let account = Account {
            id: new_id(),
            username,
            display_name,
            created_at: now_secs(),
            email,
        };
        file.accounts.push(StoredAccount { account: account.clone(), password_hash });
        self.save(&file)?;
        Ok(account)
    }

    /// Stores an account the SUBNET server confirmed, with the password that was
    /// just checked there, so this PC can sign in even while offline.
    pub fn mirror(&self, account: &Account, password: &str) -> Result<Account, AccountError> {
        let password_hash = hash(password)?;
        let mut file = self.load()?;
        file.accounts.retain(|a| a.account.id == account.id || a.account.username != account.username);
        if let Some(s) = file.accounts.iter_mut().find(|a| a.account.id == account.id) {
            s.account.username = account.username.clone();
            s.account.display_name = account.display_name.clone();
            s.password_hash = password_hash;
            let acc = s.account.clone();
            self.save(&file)?;
            return Ok(acc);
        }
        file.accounts.push(StoredAccount { account: account.clone(), password_hash });
        self.save(&file)?;
        Ok(account.clone())
    }

    pub fn login(&self, username: &str, password: &str) -> Result<Account, AccountError> {
        let username = username.trim().to_lowercase();
        let file = self.load()?;
        let stored = file
            .accounts
            .into_iter()
            .find(|a| a.account.username == username)
            .ok_or(AccountError::InvalidCredentials)?;
        verify(&stored.password_hash, password)?;
        Ok(stored.account)
    }

    pub fn get(&self, id: &str) -> Result<Account, AccountError> {
        self.load()?
            .accounts
            .into_iter()
            .find(|a| a.account.id == id)
            .map(|s| s.account)
            .ok_or(AccountError::InvalidCredentials)
    }

    pub fn update_display_name(&self, id: &str, display_name: &str) -> Result<Account, AccountError> {
        let name = display_name.trim();
        if name.is_empty() || name.chars().count() > DISPLAY_NAME_MAX || name.chars().any(char::is_control) {
            return Err(AccountError::DisplayNameInvalid);
        }
        let mut file = self.load()?;
        let stored = file.accounts.iter_mut().find(|a| a.account.id == id).ok_or(AccountError::InvalidCredentials)?;
        stored.account.display_name = name.to_owned();
        let account = stored.account.clone();
        self.save(&file)?;
        Ok(account)
    }

    pub fn change_password(&self, id: &str, current: &str, new_password: &str) -> Result<(), AccountError> {
        if new_password.chars().count() < PASSWORD_MIN {
            return Err(AccountError::PasswordTooShort);
        }
        let mut file = self.load()?;
        let stored = file.accounts.iter_mut().find(|a| a.account.id == id).ok_or(AccountError::InvalidCredentials)?;
        verify(&stored.password_hash, current)?;
        stored.password_hash = hash(new_password)?;
        self.save(&file)
    }

    /// Removes the account after checking its password.
    pub fn delete(&self, id: &str, password: &str) -> Result<(), AccountError> {
        let mut file = self.load()?;
        let index = file.accounts.iter().position(|a| a.account.id == id).ok_or(AccountError::InvalidCredentials)?;
        verify(&file.accounts[index].password_hash, password)?;
        file.accounts.remove(index);
        self.save(&file)
    }

    fn load(&self) -> Result<StoreFile, AccountError> {
        match fs::read(&self.path) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| AccountError::Storage(e.to_string())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                Ok(StoreFile { version: STORE_VERSION, accounts: Vec::new() })
            }
            Err(e) => Err(AccountError::Storage(e.to_string())),
        }
    }

    /// Writes atomically (temp file + rename) so a crash never corrupts the store.
    fn save(&self, file: &StoreFile) -> Result<(), AccountError> {
        let io = |e: std::io::Error| AccountError::Storage(e.to_string());
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir).map_err(io)?;
        }
        let tmp = self.path.with_extension("json.tmp");
        let bytes = serde_json::to_vec_pretty(file).map_err(|e| AccountError::Storage(e.to_string()))?;
        fs::write(&tmp, bytes).map_err(io)?;
        fs::rename(&tmp, &self.path).map_err(io)
    }
}

/// A key made from a password, to lock something with it.
pub fn derive_key(password: &str, salt: &[u8]) -> Option<[u8; 32]> {
    let mut key = [0u8; 32];
    Argon2::default().hash_password_into(password.as_bytes(), salt, &mut key).ok()?;
    Some(key)
}

fn hash(password: &str) -> Result<String, AccountError> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| AccountError::Storage(e.to_string()))
}

fn verify(stored_hash: &str, password: &str) -> Result<(), AccountError> {
    let parsed = PasswordHash::new(stored_hash).map_err(|e| AccountError::Storage(e.to_string()))?;
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .map_err(|_| AccountError::InvalidCredentials)
}

fn normalize_username(raw: &str) -> Result<String, AccountError> {
    let name = raw.trim().to_lowercase();
    let len = name.chars().count();
    let valid_chars = name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '.');
    if !(USERNAME_MIN..=USERNAME_MAX).contains(&len) || !valid_chars {
        return Err(AccountError::UsernameInvalid);
    }
    Ok(name)
}

pub fn new_id() -> String {
    let mut bytes = [0u8; 16];
    OsRng.fill_bytes(&mut bytes);
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> (tempfile::TempDir, AccountStore) {
        let dir = tempfile::tempdir().unwrap();
        let store = AccountStore::open(dir.path());
        (dir, store)
    }

    #[test]
    fn create_and_login() {
        let (_d, s) = store();
        let acc = s.create("Sandro", "Sandro", "supersecret").unwrap();
        assert_eq!(acc.username, "sandro");
        assert_eq!(acc.id.len(), 32);
        assert_eq!(s.login("SANDRO", "supersecret").unwrap(), acc);
        assert_eq!(s.list().unwrap().len(), 1);
    }

    #[test]
    fn wrong_password_is_rejected() {
        let (_d, s) = store();
        s.create("sandro", "", "supersecret").unwrap();
        assert!(matches!(s.login("sandro", "nope-nope"), Err(AccountError::InvalidCredentials)));
        assert!(matches!(s.login("ghost", "supersecret"), Err(AccountError::InvalidCredentials)));
    }

    #[test]
    fn validation() {
        let (_d, s) = store();
        assert!(matches!(s.create("ab", "", "supersecret"), Err(AccountError::UsernameInvalid)));
        assert!(matches!(s.create("no spaces", "", "supersecret"), Err(AccountError::UsernameInvalid)));
        assert!(matches!(s.create("sandro", "", "short"), Err(AccountError::PasswordTooShort)));
        s.create("sandro", "", "supersecret").unwrap();
        assert!(matches!(s.create("Sandro", "", "supersecret"), Err(AccountError::UsernameTaken)));
    }

    #[test]
    fn email_is_checked_and_unique() {
        let (_d, s) = store();
        assert!(matches!(s.create_with_email("nova", "", "nova", "supersecret"), Err(AccountError::EmailInvalid)));
        assert!(matches!(s.create_with_email("nova", "", "a@b", "supersecret"), Err(AccountError::EmailInvalid)));
        assert!(matches!(s.create_with_email("nova", "", "a b@c.de", "supersecret"), Err(AccountError::EmailInvalid)));
        let acc = s.create_with_email("nova", "", " Nova@Example.de ", "supersecret").unwrap();
        assert_eq!(acc.email, "nova@example.de");
        assert!(matches!(s.create_with_email("kai", "", "nova@example.de", "supersecret"), Err(AccountError::EmailTaken)));
    }

    #[test]
    fn change_password_and_delete() {
        let (_d, s) = store();
        let acc = s.create("sandro", "", "supersecret").unwrap();
        assert!(matches!(s.change_password(&acc.id, "wrong-one", "newsecret1"), Err(AccountError::InvalidCredentials)));
        s.change_password(&acc.id, "supersecret", "newsecret1").unwrap();
        assert!(s.login("sandro", "supersecret").is_err());
        s.login("sandro", "newsecret1").unwrap();
        assert!(s.delete(&acc.id, "supersecret").is_err());
        s.delete(&acc.id, "newsecret1").unwrap();
        assert!(s.list().unwrap().is_empty());
    }

    #[test]
    fn password_is_never_stored_in_plain_text() {
        let (d, s) = store();
        s.create("sandro", "", "supersecret").unwrap();
        let raw = std::fs::read_to_string(d.path().join(STORE_FILE)).unwrap();
        assert!(!raw.contains("supersecret"));
        assert!(raw.contains("$argon2id$"));
    }
}
