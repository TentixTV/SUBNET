//! Two accounts on one person: Fiber allows a second account. Both share
//! one balance and one set of quest progress. Without Fiber the second
//! account is locked (greyed out) but can still be merged into the main one.

use crate::userdata::UserData;

pub const MAX_SECOND: usize = 1;

/// Fiber or Fiber Classic is running.
pub fn has_fiber(d: &UserData) -> bool {
    d.wallet.active("fiber").is_some() || d.wallet.active("fiber-classic").is_some()
}

/// Whether `main` may add a second account now.
pub fn can_add(main: &UserData) -> Result<(), &'static str> {
    if main.main.is_some() {
        return Err("Ein Zweitkonto kann selbst kein weiteres Konto haben.");
    }
    if main.second.is_some() {
        return Err("Du hast schon ein Zweitkonto. Mit Fiber geht genau eins.");
    }
    if !has_fiber(main) {
        return Err("Ein Zweitkonto gibt es mit Fiber oder Fiber Classic.");
    }
    Ok(())
}

pub fn link(main: &mut UserData, main_id: &str, second: &mut UserData, second_id: &str) {
    main.second = Some(second_id.to_string());
    second.main = Some(main_id.to_string());
    share(main, second);
}

/// Copies what both accounts share: balance, quests and redeemed codes.
pub fn share(from: &UserData, to: &mut UserData) {
    to.wallet.balance_cents = from.wallet.balance_cents;
    to.wallet.quest_progress = from.wallet.quest_progress.clone();
    for r in &from.wallet.redeemed {
        if !to.wallet.redeemed.contains(r) {
            to.wallet.redeemed.push(r.clone());
        }
    }
}

/// The second account is locked when the main account has no Fiber.
pub fn locked(main: &UserData) -> bool {
    !has_fiber(main)
}

/// Moves everything of the second account into the main one and unlinks them.
pub fn merge(main: &mut UserData, second: &mut UserData) {
    for s in second.servers.drain(..) {
        if !main.servers.iter().any(|m| m.id == s.id) {
            main.servers.push(s);
        }
    }
    for f in second.friends.drain(..) {
        if !main.friends.iter().any(|m| m.id == f.id) {
            main.friends.push(f);
        }
    }
    main.dms.append(&mut second.dms);
    for i in second.wallet.inventory.drain(..) {
        if !main.wallet.inventory.contains(&i) {
            main.wallet.inventory.push(i);
        }
    }
    main.wallet.transactions.append(&mut second.wallet.transactions);
    main.wallet.transactions.sort_by_key(|t| t.ts);
    main.second = None;
    second.main = None;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn second_needs_fiber_and_shares_balance() {
        let mut a = UserData::default();
        let mut b = UserData::default();
        assert!(can_add(&a).is_err());
        a.wallet.add_months("fiber", 1);
        assert!(can_add(&a).is_ok());
        a.wallet.balance_cents = 500;
        link(&mut a, "a", &mut b, "b");
        assert_eq!(b.wallet.balance_cents, 500);
        assert!(can_add(&a).is_err());
        assert!(can_add(&b).is_err());
        assert!(!locked(&a));
        b.wallet.inventory.push("frame".into());
        merge(&mut a, &mut b);
        assert!(a.wallet.inventory.contains(&"frame".to_string()));
        assert!(a.second.is_none() && b.main.is_none());
    }
}
