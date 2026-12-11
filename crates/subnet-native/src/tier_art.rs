pub fn svg(id: &str) -> Option<&'static [u8]> {
    Some(match id {
        "age-1" => include_bytes!("../ui/badges/tiers/age-1.svg"),
        "age-2" => include_bytes!("../ui/badges/tiers/age-2.svg"),
        "age-3" => include_bytes!("../ui/badges/tiers/age-3.svg"),
        "age-4" => include_bytes!("../ui/badges/tiers/age-4.svg"),
        "age-5" => include_bytes!("../ui/badges/tiers/age-5.svg"),
        "age-6" => include_bytes!("../ui/badges/tiers/age-6.svg"),
        "age-7" => include_bytes!("../ui/badges/tiers/age-7.svg"),
        "age-8" => include_bytes!("../ui/badges/tiers/age-8.svg"),
        "age-9" => include_bytes!("../ui/badges/tiers/age-9.svg"),
        "age-10" => include_bytes!("../ui/badges/tiers/age-10.svg"),
        "age-11" => include_bytes!("../ui/badges/tiers/age-11.svg"),
        "age-12" => include_bytes!("../ui/badges/tiers/age-12.svg"),
        "age-13" => include_bytes!("../ui/badges/tiers/age-13.svg"),
        "age-14" => include_bytes!("../ui/badges/tiers/age-14.svg"),
        "age-15" => include_bytes!("../ui/badges/tiers/age-15.svg"),
        "age-16" => include_bytes!("../ui/badges/tiers/age-16.svg"),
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

/// How a badge moves: 0 still, 1 a shine passes over it, 2 shine and sparkles.
pub fn fx(id: &str) -> i32 {
    match id {
        "age-9" | "age-10" | "age-11" | "age-12" | "fiber-5" | "fiber-6" | "fiber-7" | "uplink-7" | "uplink-8" | "uplink-9" | "uplink-10" | "alpha" | "partner" => 1,
        "age-13" | "age-14" | "age-15" | "age-16" | "fiber-8" | "fiber-9" | "uplink-11" | "uplink-12" | "uplink-13" => 2,
        _ => 0,
    }
}
