pub fn svg(id: &str) -> Option<&'static [u8]> {
    Some(match id {
        "fiber-1" => include_bytes!("../ui/badges/tiers/fiber-1.svg"),
        "fiber-2" => include_bytes!("../ui/badges/tiers/fiber-2.svg"),
        "fiber-3" => include_bytes!("../ui/badges/tiers/fiber-3.svg"),
        "fiber-4" => include_bytes!("../ui/badges/tiers/fiber-4.svg"),
        "fiber-5" => include_bytes!("../ui/badges/tiers/fiber-5.svg"),
        "fiber-6" => include_bytes!("../ui/badges/tiers/fiber-6.svg"),
        "fiber-7" => include_bytes!("../ui/badges/tiers/fiber-7.svg"),
        "fiber-8" => include_bytes!("../ui/badges/tiers/fiber-8.svg"),
        "fiber-9" => include_bytes!("../ui/badges/tiers/fiber-9.svg"),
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

/// How a badge moves. Tens pick the animation family (1 age, 2 Fiber, 3 Classic,
/// 4 Uplink), ones how lively it is (0 to 2).
pub fn fx(id: &str) -> i32 {
    match id {
        "age-1" | "age-2" | "age-3" => 10,
        "age-4" | "age-5" | "age-6" | "age-7" => 11,
        "age-8" | "age-9" | "age-10" => 12,
        "fiber-1" | "fiber-2" | "fiber-3" | "fiber-4" => 20,
        "fiber-5" | "fiber-6" | "fiber-7" => 21,
        "fiber-8" | "fiber-9" => 22,
        "classic-1" => 30,
        "uplink-1" | "uplink-2" | "uplink-3" | "uplink-4" | "uplink-5" | "uplink-6" => 40,
        "uplink-7" | "uplink-8" | "uplink-9" | "uplink-10" => 41,
        "uplink-11" | "uplink-12" | "uplink-13" => 42,
        _ => 0,
    }
}

macro_rules! pick {
    ($id:expr, $dir:literal, $end:literal, $($n:literal)*) => {
        match $id { $($n => Some(include_bytes!(concat!("../ui/badges/", $dir, $n, $end)) as &[u8]),)* _ => None }
    };
}

/// The small number of an account-age badge.
pub fn small(id: &str) -> Option<&'static [u8]> {
    pick!(id, "tiers/", ".png", "age-1" "age-2" "age-3" "age-4" "age-5" "age-6" "age-7" "age-8" "age-9" "age-10")
}

/// The whole tree of an account-age badge, for its card.
pub fn big(id: &str) -> Option<&'static [u8]> {
    pick!(id, "tiers/", "-big.png", "age-1" "age-2" "age-3" "age-4" "age-5" "age-6" "age-7" "age-8" "age-9" "age-10")
}

/// The background of a badge's card: every tree has one, and everything from Episch on.
pub fn card(id: &str, rarity: &str) -> Option<&'static [u8]> {
    let rare = matches!(rarity, "Episch" | "Legendär" | "Mythisch" | "Kosmisch");
    let id = match id {
        _ if !rare && !id.starts_with("age-") => return None,
        "fiber-lifetime" => id,
        _ if id.starts_with("fiber-") || id.starts_with("classic-") => "fiber",
        _ if id.starts_with("uplink-") => "uplink",
        _ => id,
    };
    pick!(id, "cards/", ".jpg", "age-1" "age-2" "age-3" "age-4" "age-5" "age-6" "age-7" "age-8" "age-9" "age-10"
        "founder" "admin" "developer" "team-supporter" "moderator" "creator" "supporter" "alpha" "beta" "founder-friend"
        "bughunter3" "partner" "fiber-lifetime" "fiber" "uplink" "shard")
}

#[cfg(test)]
mod tests {
    /// Every badge from Episch on has its own background, and every tree its three pictures.
    #[test]
    fn rare_badges_have_a_card() {
        for b in crate::badges::BADGES.iter().filter(|b| b.id != "schwimmer") {
            assert_eq!(super::card(b.id, b.rarity).is_some(), !matches!(b.rarity, "Besonders" | "Selten"), "{}", b.id);
        }
        for t in crate::wallet::age_tiers() {
            assert!(super::small(&t.id).is_some() && super::big(&t.id).is_some() && super::card(&t.id, "").is_some(), "{}", t.id);
        }
    }
}
