//! Friends, friend requests and direct messages.
//!
//! Everything stays in the user's own data file. Two accounts on the same PC
//! can befriend and write to each other: a request or message is written into
//! both data files. Between two PCs the same records travel over the network
//! later on.

use serde::{Deserialize, Serialize};

use crate::account::{new_id, now_secs};
use crate::userdata::{Message, UserData};

/// The built-in test friend, so chatting can be tried without a second person.
pub const TEST_ID: &str = "subnet-test-friend";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Friend {
    pub id: String,
    pub username: String,
    pub display_name: String,
    pub accent: String,
    /// "friend", "out" (you asked), "in" (they asked) or "blocked".
    pub state: String,
    /// When the friendship started (or the request was sent).
    pub since: u64,
    /// The built-in test friend.
    pub test: bool,
    /// Known from the SUBNET server, so it follows the server's list.
    pub from_server: bool,
    /// Their picture and banner as the server last showed them (files in the media folder).
    pub avatar: Option<String>,
    pub banner: Option<String>,
    pub avatar_v: i64,
    pub banner_v: i64,
    pub bio: String,
    /// What you call them; only you see it.
    pub nickname: String,
    /// Your own note about them; only you see it.
    pub note: String,
    /// The direct chat stays on top of the list.
    pub pinned: bool,
    /// The direct chat was closed at this time; a newer message opens it again.
    pub closed_at: u64,
    /// No notices and no sounds from them; the chat stays closed.
    pub ignored: bool,
    /// No notices until this time (u64::MAX: until you turn it back on).
    pub muted_until: u64,
    /// Badges the server shows for them.
    #[serde(default)]
    pub badges: Vec<String>,
    /// When their account was made.
    #[serde(default)]
    pub created: u64,
    /// Their profile board.
    #[serde(default)]
    pub fav_game: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub pronouns: String,
    #[serde(default)]
    pub rotation: Vec<String>,
    #[serde(default)]
    pub likes: Vec<String>,
    /// Linked accounts they show.
    #[serde(default)]
    pub connections: Vec<Connection>,
    /// Banner gradient, name font, picture frame and name plate.
    #[serde(default)]
    pub look: crate::userdata::Look,
    /// Banned by the SUBNET team: the profile shows the hammer.
    #[serde(default)]
    pub banned: bool,
    /// Signed badge codes and subscription steps their app shows.
    #[serde(default)]
    pub badge_codes: Vec<String>,
    #[serde(default)]
    pub tiers: Vec<String>,
    /// How they arranged their badges, and which ones they hide.
    #[serde(default)]
    pub badge_order: Vec<String>,
    #[serde(default)]
    pub badge_hidden: Vec<String>,
}

impl Friend {
    /// The name you see: your nickname for them, else their own.
    pub fn shown_name(&self) -> &str {
        if self.nickname.trim().is_empty() { &self.display_name } else { self.nickname.trim() }
    }
    pub fn is_muted(&self, now: u64) -> bool {
        self.ignored || self.muted_until > now
    }
    pub fn is_friend(&self) -> bool {
        self.state == "friend"
    }
    /// Whole days you have been friends.
    pub fn days(&self) -> u64 {
        if !self.is_friend() {
            return 0;
        }
        now_secs().saturating_sub(self.since) / 86_400
    }
}

/// Days of friendship before credit can be sent.
pub const SEND_MIN_DAYS: u64 = 90;

/// A service linked to the profile (shown there), entered by the user.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Connection {
    /// "spotify", "steam", "xbox", ...
    pub service: String,
    pub name: String,
    pub shown: bool,
    /// Their page at the service.
    #[serde(default)]
    pub url: String,
}

pub fn friend<'a>(d: &'a UserData, id: &str) -> Option<&'a Friend> {
    d.friends.iter().find(|f| f.id == id)
}

/// Adds the test friend once. Friends for four months, so every friend
/// feature can be tried.
pub fn ensure_test_friend(d: &mut UserData) {
    if d.friends.iter().any(|f| f.id == TEST_ID) || d.test_friend_removed {
        return;
    }
    d.friends.push(Friend {
        id: TEST_ID.into(),
        username: "test".into(),
        display_name: "Test".into(),
        accent: "#2ea36b".into(),
        state: "friend".into(),
        since: now_secs().saturating_sub(124 * 86_400),
        test: true,
        from_server: false,
        ..Default::default()
    });
    d.dms.push(Message {
        // the same on every PC, so the account keeps one greeting
        id: "subnet-test-hello".into(),
        channel_id: TEST_ID.into(),
        author_id: TEST_ID.into(),
        content: "Hey! Ich bin dein Testfreund. Schreib mir etwas, schick mir ein GIF oder ein Geschenk, ich antworte dir.".into(),
        created_at: now_secs(),
        edited_at: None,
        reactions: Vec::new(),
        reply_to: String::new(),
    });
}

/// Puts `other` into `d` with the given state, keeping an older "friend" or "blocked".
pub fn upsert(d: &mut UserData, other: Friend) {
    match d.friends.iter_mut().find(|f| f.id == other.id) {
        Some(f) if f.state == "blocked" => {}
        Some(f) => {
            if f.state != "friend" {
                f.state = other.state;
                f.since = other.since;
            }
            f.display_name = other.display_name;
            f.username = other.username;
        }
        None => d.friends.push(other),
    }
}

pub fn set_state(d: &mut UserData, id: &str, state: &str) -> bool {
    let Some(f) = d.friends.iter_mut().find(|f| f.id == id) else { return false };
    f.state = state.into();
    if state == "friend" {
        f.since = now_secs();
    }
    true
}

pub fn remove(d: &mut UserData, id: &str) {
    if id == TEST_ID {
        d.test_friend_removed = true;
    }
    d.friends.retain(|f| f.id != id);
}

/// Appends a direct message. `peer` is the other person, `author` who wrote it.
pub fn push_dm(d: &mut UserData, peer: &str, author: &str, content: &str) -> Option<Message> {
    let content = content.trim();
    if content.is_empty() || content.chars().count() > crate::userdata::MESSAGE_MAX {
        return None;
    }
    let m = Message { id: new_id(), channel_id: peer.into(), author_id: author.into(), content: content.into(), created_at: now_secs(), edited_at: None, reactions: Vec::new(), reply_to: String::new() };
    d.dms.push(m.clone());
    Some(m)
}

/// Why credit can't go to this friend, or None when it can.
pub fn send_block(d: &UserData, id: &str, verified: bool) -> Option<String> {
    let f = friend(d, id)?;
    if !f.is_friend() {
        return Some("Ihr seid noch nicht befreundet.".into());
    }
    if f.days() < SEND_MIN_DAYS {
        return Some(format!("Ihr seid erst seit {} Tagen befreundet. Senden geht ab 90 Tagen.", f.days()));
    }
    if !verified {
        return Some("Bestätige zuerst mit der Altersprüfung, dass du volljährig bist.".into());
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_friend_is_added_once_and_stays_gone() {
        let mut d = UserData::default();
        ensure_test_friend(&mut d);
        ensure_test_friend(&mut d);
        assert_eq!(d.friends.len(), 1);
        assert!(friend(&d, TEST_ID).unwrap().days() >= 90);
        remove(&mut d, TEST_ID);
        ensure_test_friend(&mut d);
        assert!(d.friends.is_empty());
    }

    #[test]
    fn sending_needs_ninety_days_and_a_check() {
        let mut d = UserData::default();
        upsert(&mut d, Friend { id: "a".into(), state: "friend".into(), since: now_secs(), ..Default::default() });
        assert!(send_block(&d, "a", true).unwrap().contains("90"));
        d.friends[0].since = now_secs() - 100 * 86_400;
        assert!(send_block(&d, "a", false).is_some());
        assert!(send_block(&d, "a", true).is_none());
    }
}
