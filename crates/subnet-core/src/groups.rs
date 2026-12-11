//! Group chats: a direct chat with up to ten people. Messages live in the
//! same list as direct messages, with the group's id as their channel.

use serde::{Deserialize, Serialize};

use crate::account::{new_id, now_secs};
use crate::userdata::UserData;

/// You and up to nine others.
pub const GROUP_MAX: usize = 10;
pub const NAME_MAX: usize = 60;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Group {
    /// Starts with "grp-", so it never looks like an account id.
    pub id: String,
    /// Empty until someone names it; then the member names are shown.
    pub name: String,
    pub owner: String,
    /// Everyone in it, the owner too.
    pub members: Vec<String>,
    pub created_at: u64,
}

pub fn is_group(id: &str) -> bool {
    id.starts_with("grp-")
}

/// A new group of `owner` and `others` (duplicates and the owner are dropped).
pub fn create(owner: &str, others: &[String]) -> Result<Group, &'static str> {
    let mut members = vec![owner.to_string()];
    for o in others {
        if !members.contains(o) {
            members.push(o.clone());
        }
    }
    if members.len() < 3 {
        return Err("Für eine Gruppe brauchst du mindestens zwei Freunde.");
    }
    if members.len() > GROUP_MAX {
        return Err("In eine Gruppe passen höchstens zehn Leute.");
    }
    Ok(Group { id: format!("grp-{}", new_id()), name: String::new(), owner: owner.into(), members, created_at: now_secs() })
}

/// Puts the group into `d`, or refreshes the copy that is there.
pub fn store(d: &mut UserData, g: &Group) {
    match d.groups.iter_mut().find(|x| x.id == g.id) {
        Some(x) => *x = g.clone(),
        None => d.groups.push(g.clone()),
    }
}

/// Adds people to a group; returns how many were new.
pub fn add(g: &mut Group, ids: &[String]) -> Result<usize, &'static str> {
    let new: Vec<&String> = ids.iter().filter(|i| !g.members.contains(i)).collect();
    if g.members.len() + new.len() > GROUP_MAX {
        return Err("In eine Gruppe passen höchstens zehn Leute.");
    }
    let n = new.len();
    g.members.extend(new.into_iter().cloned());
    Ok(n)
}

pub fn rename(g: &mut Group, name: &str) {
    g.name = name.trim().chars().take(NAME_MAX).collect();
}

/// Pins or unpins a message; returns whether it is pinned now.
pub fn toggle_pin(d: &mut UserData, message_id: &str) -> bool {
    if let Some(i) = d.pins.iter().position(|p| p == message_id) {
        d.pins.remove(i);
        false
    } else {
        d.pins.push(message_id.into());
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_have_limits() {
        assert!(create("a", &["b".into()]).is_err());
        let mut g = create("a", &["b".into(), "c".into(), "a".into()]).unwrap();
        assert_eq!(g.members, vec!["a", "b", "c"]);
        assert!(is_group(&g.id));
        let many: Vec<String> = (0..7).map(|i| format!("x{i}")).collect();
        assert_eq!(add(&mut g, &many).unwrap(), 7);
        assert!(add(&mut g, &["y".into()]).is_err());
    }
}
