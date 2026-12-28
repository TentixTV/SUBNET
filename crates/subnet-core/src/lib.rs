//! SUBNET core.
//!
//! Everything in here is plain Rust without any UI or OS-window dependency so
//! it can later be reused by the mobile apps (iOS/Android) unchanged.

pub mod account;
pub mod groups;
pub mod guild;
pub mod history;
pub mod multi;
pub mod media;
pub mod session;
pub mod social;
pub mod userdata;
pub mod version;

pub use account::{Account, AccountError, AccountStore};
