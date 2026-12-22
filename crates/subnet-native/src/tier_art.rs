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

/// The pictures of the steps: account age, Fiber, Fiber Classic and Uplink.
pub fn small(id: &str) -> Option<&'static [u8]> {
    pick!(id, "tiers/", ".png", "age-1" "age-2" "age-3" "age-4" "age-5" "age-6" "age-7" "age-8" "age-9" "age-10"
        "fiber-1" "fiber-2" "fiber-3" "fiber-4" "fiber-5" "fiber-6" "fiber-7" "fiber-8" "fiber-9" "classic-1"
        "uplink-1" "uplink-2" "uplink-3" "uplink-4" "uplink-5" "uplink-6" "uplink-7" "uplink-8" "uplink-9" "uplink-10" "uplink-11" "uplink-12" "uplink-13")
}

/// The whole tree of an account-age badge, for its card.
pub fn big(id: &str) -> Option<&'static [u8]> {
    pick!(id, "tiers/", "-big.png", "age-1" "age-2" "age-3" "age-4" "age-5" "age-6" "age-7" "age-8" "age-9" "age-10")
}

/// The background of a badge's card: everything that has steps has one, and everything from Episch on.
pub fn card(id: &str, rarity: &str) -> Option<&'static [u8]> {
    let rare = matches!(rarity, "Episch" | "Legendär" | "Mythisch" | "Kosmisch" | "Visionär" | "Erleuchtet");
    if !rare && fx(id) == 0 && !id.starts_with("bughunter") {
        return None;
    }
    let id = if id == "classic-1" { "classic" } else { id };
    pick!(id, "cards/", ".jpg", "age-1" "age-2" "age-3" "age-4" "age-5" "age-6" "age-7" "age-8" "age-9" "age-10"
        "founder" "admin" "developer" "team-supporter" "moderator" "creator" "supporter" "alpha" "beta" "founder-friend"
        "bughunter1" "bughunter2" "bughunter3" "partner" "fiber-lifetime" "fiber" "classic" "shard" "distributor" "distributor2" "distributor3" "distributor4"
        "fiber-1" "fiber-2" "fiber-3" "fiber-4" "fiber-5" "fiber-6" "fiber-7" "fiber-8" "fiber-9"
        "uplink-1" "uplink-2" "uplink-3" "uplink-4" "uplink-5" "uplink-6" "uplink-7" "uplink-8" "uplink-9" "uplink-10" "uplink-11" "uplink-12" "uplink-13" "schwimmer")
}

#[cfg(test)]
mod tests {
    /// Every badge from Episch on has its own background, and every tree its three pictures.
    #[test]
    fn rare_badges_have_a_card() {
        for b in crate::badges::BADGES.iter() {
            assert_eq!(super::card(b.id, b.rarity).is_some(), !matches!(b.rarity, "Besonders" | "Selten") || b.id.starts_with("bughunter"), "{}", b.id);
        }
        for t in crate::wallet::age_tiers() {
            assert!(super::small(&t.id).is_some() && super::big(&t.id).is_some() && super::card(&t.id, "").is_some(), "{}", t.id);
        }
        for t in crate::wallet::fiber_tiers().iter().chain(&crate::wallet::uplink_tiers()).chain(&crate::wallet::classic_tiers()) {
            assert!(super::card(&t.id, "").is_some() && super::small(&t.id).is_some(), "{}", t.id);
        }
        assert_eq!(["age-3", "age-10", "fiber-1", "fiber-9", "uplink-13", "classic-1", "fiber-lifetime", "bughunter3"].map(super::fx), [10, 12, 20, 28, 52, 30, 0, 0]);
    }
}
