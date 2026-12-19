pub fn svg(id: &str) -> Option<&'static [u8]> {
    Some(match id {
        "classic-1" => include_bytes!("../ui/badges/tiers/classic-1.svg"),
        "uplink-1" => include_bytes!("../ui/badges/tiers/uplink-1.svg"),
        "uplink-2" => include_bytes!("../ui/badges/tiers/uplink-2.svg"),
        "uplink-3" => include_bytes!("../ui/badges/tiers/uplink-3.svg"),
        "uplink-4" => include_bytes!("../ui/badges/tiers/uplink-4.svg"),
        "uplink-5" => include_bytes!("../ui/badges/tiers/uplink-5.svg"),
        "uplink-6" => include_bytes!("../ui/badges/tiers/uplink-6.svg"),
        "uplink-7" => include_bytes!("../ui/badges/tiers/uplink-7.svg"),
        "uplink-8" => include_bytes!("../ui/badges/tiers/uplink-8.svg"),
        "uplink-9" => include_bytes!("../ui/badges/tiers/uplink-9.svg"),
        "uplink-10" => include_bytes!("../ui/badges/tiers/uplink-10.svg"),
        "uplink-11" => include_bytes!("../ui/badges/tiers/uplink-11.svg"),
        "uplink-12" => include_bytes!("../ui/badges/tiers/uplink-12.svg"),
        "uplink-13" => include_bytes!("../ui/badges/tiers/uplink-13.svg"),
        _ => return None,
    })
}

/// How a badge moves. Account ages count from 10 and say how lively they are (0 to 2);
/// Fiber (20), Classic (30) and Uplink (40) add their step, which picks the colour of the light.
pub fn fx(id: &str) -> i32 {
    let Some((kind, step)) = id.rsplit_once('-').and_then(|(k, n)| Some((k, n.parse::<i32>().ok()?))) else { return 0 };
    match kind {
        "age" => 10 + (step - 1).max(0) / 4,
        "fiber" => 19 + step,
        "classic" => 30,
        "uplink" => 39 + step,
        _ => 0,
    }
}

macro_rules! pick {
    ($id:expr, $dir:literal, $end:literal, $($n:literal)*) => {
        match $id { $($n => Some(include_bytes!(concat!("../ui/badges/", $dir, $n, $end)) as &[u8]),)* _ => None }
    };
}

/// The pictures of the account-age and Fiber badges.
pub fn small(id: &str) -> Option<&'static [u8]> {
    pick!(id, "tiers/", ".png", "age-1" "age-2" "age-3" "age-4" "age-5" "age-6" "age-7" "age-8" "age-9" "age-10"
        "fiber-1" "fiber-2" "fiber-3" "fiber-4" "fiber-5" "fiber-6" "fiber-7" "fiber-8" "fiber-9")
}

/// The whole tree of an account-age badge, for its card.
pub fn big(id: &str) -> Option<&'static [u8]> {
    pick!(id, "tiers/", "-big.png", "age-1" "age-2" "age-3" "age-4" "age-5" "age-6" "age-7" "age-8" "age-9" "age-10")
}

/// The background of a badge's card: every tree and every Fiber and Uplink step has one, and everything from Episch on.
pub fn card(id: &str, rarity: &str) -> Option<&'static [u8]> {
    let rare = matches!(rarity, "Episch" | "Legendär" | "Mythisch" | "Kosmisch");
    if !rare && fx(id) == 0 {
        return None;
    }
    let id = if id == "classic-1" { "fiber" } else { id };
    pick!(id, "cards/", ".jpg", "age-1" "age-2" "age-3" "age-4" "age-5" "age-6" "age-7" "age-8" "age-9" "age-10"
        "founder" "admin" "developer" "team-supporter" "moderator" "creator" "supporter" "alpha" "beta" "founder-friend"
        "bughunter3" "partner" "fiber-lifetime" "fiber" "shard"
        "fiber-1" "fiber-2" "fiber-3" "fiber-4" "fiber-5" "fiber-6" "fiber-7" "fiber-8" "fiber-9"
        "uplink-1" "uplink-2" "uplink-3" "uplink-4" "uplink-5" "uplink-6" "uplink-7" "uplink-8" "uplink-9" "uplink-10" "uplink-11" "uplink-12" "uplink-13" "schwimmer")
}

#[cfg(test)]
mod tests {
    /// Every badge from Episch on has its own background, and every tree its three pictures.
    #[test]
    fn rare_badges_have_a_card() {
        for b in crate::badges::BADGES.iter() {
            assert_eq!(super::card(b.id, b.rarity).is_some(), !matches!(b.rarity, "Besonders" | "Selten"), "{}", b.id);
        }
        for t in crate::wallet::age_tiers() {
            assert!(super::small(&t.id).is_some() && super::big(&t.id).is_some() && super::card(&t.id, "").is_some(), "{}", t.id);
        }
        for t in crate::wallet::fiber_tiers().iter().chain(&crate::wallet::uplink_tiers()).chain(&crate::wallet::classic_tiers()) {
            assert!(super::card(&t.id, "").is_some() && (super::small(&t.id).is_some() || super::svg(&t.id).is_some()), "{}", t.id);
        }
        assert_eq!(["age-3", "age-10", "fiber-1", "fiber-9", "uplink-13", "classic-1", "fiber-lifetime", "bughunter3"].map(super::fx), [10, 12, 20, 28, 52, 30, 0, 0]);
    }
}
