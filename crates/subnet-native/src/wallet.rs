//! SUBNET balance, gift codes, the shop, quests and the tier badges that
//! grow with account age, Fiber and Uplink time.
//!
//! Gift codes are signed with the SUBNET team key like badge codes, bound to
//! one SUBNET-ID and remembered after use, so a code works once and only for
//! the account it was made for.

use crate::lang::tr;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use subnet_core::userdata::{SentGift, UserData, Wallet};

const TEAM_KEY: &str = "x4r_iS6RgL05ND7ekZEYce37VhPJoYL7ZpOKCS-cdZY";
const DAY: u64 = 24 * 3600;
pub const MONTH: u64 = 30 * DAY;

pub fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

// ------------------------------------------------------------------ money

pub fn euro(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let c = cents.abs();
    if crate::lang::english() {
        return format!("{sign}€{}.{:02}", c / 100, c % 100);
    }
    format!("{sign}{},{:02} €", c / 100, c % 100)
}

// ------------------------------------------------------------------ shop

pub struct Item {
    pub id: &'static str,
    pub name: &'static str,
    pub kind: &'static str,
    pub desc: &'static str,
    pub cents: i64,
    pub a: &'static str,
    pub b: &'static str,
    pub fiber_only: bool,
}

pub const SHOP: [Item; 12] = [
    Item { id: "ring-aurora", name: "Polarlicht", kind: "Profilrahmen", desc: "Ein Ring aus grünem und violettem Licht um dein Profilbild.", cents: 399, a: "#59e1d4", b: "#8b5cff", fiber_only: false },
    Item { id: "ring-sakura", name: "Kirschblüte", kind: "Profilrahmen", desc: "Zartrosa Blütenblätter, die langsam um dich kreisen.", cents: 399, a: "#ffb3d6", b: "#ff6fae", fiber_only: false },
    Item { id: "ring-ember", name: "Glut", kind: "Profilrahmen", desc: "Warmes Orange, das leise flackert.", cents: 349, a: "#ffb48c", b: "#ff5f6d", fiber_only: false },
    Item { id: "ring-orbit", name: "Umlaufbahn", kind: "Profilrahmen", desc: "Ein Satellit zieht seine Bahn um dein Bild.", cents: 499, a: "#7c4dff", b: "#b44cf2", fiber_only: true },
    Item { id: "ring-mono", name: "Graphit", kind: "Profilrahmen", desc: "Schlicht, dunkel, mit feinem Glanz.", cents: 249, a: "#8a849e", b: "#2b2838", fiber_only: false },
    Item { id: "fx-stars", name: "Sternenstaub", kind: "Profileffekt", desc: "Funkelnde Punkte über deiner Profilkarte.", cents: 599, a: "#efeaff", b: "#7fb2ff", fiber_only: false },
    Item { id: "fx-petals", name: "Blütenregen", kind: "Profileffekt", desc: "Rosa Blätter, die über die Karte fallen.", cents: 599, a: "#ffd1e6", b: "#ff5fa2", fiber_only: false },
    Item { id: "fx-neon", name: "Neonpuls", kind: "Profileffekt", desc: "Ein Lichtband, das über deinen Banner zieht.", cents: 699, a: "#3fd4ff", b: "#ff4fd8", fiber_only: true },
    Item { id: "name-candy", name: "Zuckerschrift", kind: "Namensfarbe", desc: "Dein Name in Pink und Weiß.", cents: 299, a: "#ff5fa2", b: "#ffd1e6", fiber_only: false },
    Item { id: "name-ocean", name: "Tiefseeschrift", kind: "Namensfarbe", desc: "Dein Name in Blau und Türkis.", cents: 299, a: "#3fa7ff", b: "#59e1d4", fiber_only: false },
    Item { id: "pack-cozy", name: "Gemütliches Paket", kind: "Paket", desc: "Glut-Rahmen, Sternenstaub und Zuckerschrift zusammen.", cents: 999, a: "#ffb48c", b: "#ff5fa2", fiber_only: false },
    Item { id: "pack-night", name: "Nachtpaket", kind: "Paket", desc: "Umlaufbahn, Neonpuls und Tiefseeschrift zusammen.", cents: 1299, a: "#7c4dff", b: "#3fd4ff", fiber_only: true },
];

pub fn item(id: &str) -> Option<&'static Item> {
    SHOP.iter().find(|i| i.id == id)
}

/// Items a bundle unlocks.
pub fn bundle(id: &str) -> &'static [&'static str] {
    match id {
        "pack-cozy" => &["ring-ember", "fx-stars", "name-candy"],
        "pack-night" => &["ring-orbit", "fx-neon", "name-ocean"],
        _ => &[],
    }
}

/// Buys an item with SUBNET balance. Returns a message for the shop.
pub fn buy(w: &mut Wallet, id: &str, fiber: bool) -> Result<String, &'static str> {
    let it = item(id).ok_or(tr("Diesen Artikel gibt es nicht."))?;
    if w.inventory.iter().any(|i| i == id) {
        return Err(tr("Den hast du schon."));
    }
    if it.fiber_only && !fiber {
        return Err(tr("Diesen Artikel gibt es nur mit Fiber."));
    }
    let price = if fiber { it.cents * 80 / 100 } else { it.cents };
    if w.balance_cents < price {
        return Err(tr("Dein SUBNET-Guthaben reicht dafür nicht."));
    }
    w.balance_cents -= price;
    w.inventory.push(id.into());
    w.wishlist.retain(|x| x != id);
    for extra in bundle(id) {
        if !w.inventory.iter().any(|i| i == extra) {
            w.inventory.push((*extra).into());
        }
    }
    w.log("purchase", &format!("Shop: {}", it.name), -price);
    Ok(crate::lang::say(format!("{} gehört jetzt dir.", it.name)))
}

pub struct Plan {
    pub id: &'static str,
    pub name: &'static str,
    pub cents: i64,
}

pub const PLANS: [Plan; 4] = [
    Plan { id: "fiber", name: "Fiber, 1 Monat", cents: 799 },
    Plan { id: "fiber-classic", name: "Fiber Classic, 1 Monat", cents: 299 },
    Plan { id: "uplink", name: "Uplink, 1 Monat", cents: 349 },
    Plan { id: "fiber-year", name: "Fiber, 1 Jahr", cents: 7990 },
];

/// Pays a plan from the SUBNET balance.
pub fn subscribe(w: &mut Wallet, id: &str) -> Result<String, &'static str> {
    let p = PLANS.iter().find(|p| p.id == id).ok_or(tr("Diesen Plan gibt es nicht."))?;
    if w.balance_cents < p.cents {
        return Err(tr("Dein SUBNET-Guthaben reicht dafür nicht."));
    }
    w.balance_cents -= p.cents;
    match id {
        "fiber-year" => w.add_months("fiber", 12),
        other => w.add_months(other, 1),
    }
    w.log("purchase", p.name, -p.cents);
    Ok(crate::lang::say(format!("{} ist aktiv. Danke!", p.name)))
}

// ------------------------------------------------------------------ gifts

/// Fiber for good, paid once.
pub const LIFETIME_CENTS: i64 = 29_595;
/// Marks a wallet that owns Fiber Lifetime, bought or gifted.
pub const LIFETIME_MARK: &str = "fiber-lifetime";

pub fn has_lifetime(w: &Wallet) -> bool {
    w.redeemed.iter().any(|r| r == LIFETIME_MARK)
}

/// Fiber that runs for a hundred years.
/// What comes with Fiber Lifetime on top of Fiber itself.
pub const LIFETIME_BONUS_CENTS: i64 = 2500;

pub fn grant_lifetime(w: &mut Wallet) {
    if !has_lifetime(w) {
        let now = subnet_core::account::now_secs();
        w.subscriptions.push(subnet_core::userdata::Subscription { plan: "fiber".into(), since: now, until: now + 100 * 365 * 86_400, months: 1 });
        w.redeemed.push(LIFETIME_MARK.into());
        w.balance_cents += LIFETIME_BONUS_CENTS;
        w.log("redeem", tr("Fiber Lifetime: 25 € SUBNET Guthaben dazu"), LIFETIME_BONUS_CENTS);
    }
}

/// Price of a gifted plan: (plan, months) -> cents and label.
pub fn gift_price(plan: &str, months: u32) -> Option<(i64, String)> {
    let name = match plan {
        "fiber" => "Fiber",
        "fiber-classic" => "Fiber Classic",
        _ => return None,
    };
    if plan == "fiber" && months == 0 {
        return Some((LIFETIME_CENTS, "Fiber Lifetime".to_string()));
    }
    let cents = match (plan, months) {
        ("fiber", 1) => 799,
        ("fiber", 12) => 7990,
        ("fiber-classic", 1) => 299,
        ("fiber-classic", 12) => 2990,
        _ => return None,
    };
    let span = if months == 12 { tr("1 Jahr").to_string() } else { tr("1 Monat").to_string() };
    Some((cents, format!("{name}, {span}")))
}

/// Buys a plan as a gift from the balance. Returns the gift id.
pub fn buy_gift(w: &mut Wallet, plan: &str, months: u32, note: &str, effect: &str) -> Result<String, &'static str> {
    let (cents, label) = gift_price(plan, months).ok_or(tr("Dieses Geschenk gibt es nicht."))?;
    if w.balance_cents < cents {
        return Err(tr("Dein SUBNET Guthaben reicht dafür nicht."));
    }
    w.balance_cents -= cents;
    let ts = subnet_core::account::now_secs();
    let id = format!("g{:x}{:03x}", ts, w.sent_gifts.len());
    let note: String = note.trim().chars().take(190).collect();
    w.sent_gifts.push(SentGift { id: id.clone(), plan: plan.into(), months, cents, note, effect: effect.into(), ts, state: "open".into() });
    w.log("gift", &crate::lang::say(format!("Geschenk: {label}")), -cents);
    Ok(id)
}

/// Buys a plan for yourself from the balance.
pub fn buy_plan(w: &mut Wallet, plan: &str, months: u32) -> Result<String, &'static str> {
    let (cents, label) = gift_price(plan, months).ok_or(tr("Dieses Abo gibt es nicht."))?;
    if months == 0 && has_lifetime(w) {
        return Err(tr("Du hast Fiber Lifetime schon."));
    }
    if w.balance_cents < cents {
        return Err(tr("Dein SUBNET Guthaben reicht dafür nicht. Lade auf oder löse einen Code ein."));
    }
    w.balance_cents -= cents;
    if months == 0 {
        grant_lifetime(w);
        w.log("purchase", tr("Fiber Lifetime gekauft"), -cents);
        return Ok(tr("Fiber Lifetime gehört jetzt dir, für immer. Danke!").into());
    }
    w.add_months(plan, months);
    w.log("purchase", &format!("{label} gekauft"), -cents);
    Ok(crate::lang::say(format!("{label} ist aktiv. Danke, dass du SUBNET unterstützt!")))
}

/// Puts a short gift code into the XXXX-XXXX-XXXX-XXXX shape while it is typed.
/// Long signed codes (SNG1.…) stay as they are.
pub fn format_code(raw: &str) -> String {
    let t = raw.trim();
    let chars: Vec<char> = t.chars().filter(|c| c.is_ascii_alphanumeric()).map(|c| c.to_ascii_uppercase()).take(16).collect();
    chars.chunks(4).map(|c| c.iter().collect::<String>()).collect::<Vec<_>>().join("-")
}

/// Takes an unopened gift back: the balance gets the full price again.
pub fn take_back(w: &mut Wallet, id: &str) -> Result<String, &'static str> {
    let g = w.sent_gifts.iter_mut().find(|g| g.id == id && g.state == "open").ok_or(tr("Dieses Geschenk ist schon weg."))?;
    g.state = "back".into();
    let (cents, label) = (g.cents, gift_price(&g.plan, g.months).map(|p| p.1).unwrap_or_default());
    w.balance_cents += cents;
    w.log("refund", &crate::lang::say(format!("Geschenk zurückgenommen: {label}")), cents);
    Ok(tr("Zurückgenommen. Das Geld ist wieder auf deinem Guthaben.").into())
}

/// The buyer keeps the gift for themself.
pub fn keep_gift(w: &mut Wallet, id: &str) -> Result<String, &'static str> {
    let g = w.sent_gifts.iter_mut().find(|g| g.id == id && g.state == "open").ok_or(tr("Dieses Geschenk ist schon weg."))?;
    g.state = "self".into();
    let (plan, months) = (g.plan.clone(), g.months);
    w.add_months(&plan, months);
    Ok(tr("Eingelöst. Viel Spaß damit!").into())
}

// ------------------------------------------------------------------ quests

pub struct Quest {
    pub id: &'static str,
    pub title: &'static str,
    pub desc: &'static str,
    pub goal: u32,
    pub reward: &'static str,
    pub reward_item: Option<&'static str>,
}

pub const QUESTS: [Quest; 6] = [
    Quest { id: "avatar", title: "Zeig dich", desc: "Lade ein Profilbild hoch.", goal: 1, reward: "Graphit-Rahmen", reward_item: Some("ring-mono") },
    Quest { id: "bio", title: "Erzähl was", desc: "Schreib mindestens 40 Zeichen in Über mich.", goal: 1, reward: "Abzeichen-Glanz im Profil", reward_item: None },
    Quest { id: "server", title: "Eigene Ecke", desc: "Erstelle deinen ersten Server.", goal: 1, reward: "Kirschblüte-Rahmen", reward_item: Some("ring-sakura") },
    Quest { id: "messages", title: "Gesprächig", desc: "Schreib 25 Nachrichten.", goal: 25, reward: "Sternenstaub-Effekt", reward_item: Some("fx-stars") },
    Quest { id: "status", title: "Pixelkunst", desc: "Zeichne im Status-Studio deinen eigenen Status.", goal: 1, reward: "Zuckerschrift", reward_item: Some("name-candy") },
    Quest { id: "theme", title: "Neuer Anstrich", desc: "Probier ein anderes Farbthema aus.", goal: 1, reward: "Polarlicht-Rahmen", reward_item: Some("ring-aurora") },
];

/// Current progress of every quest, read from the account itself.
pub fn quest_progress(d: &UserData) -> Vec<u32> {
    let own_messages: u32 = d.servers.iter().map(|s| s.messages.len() as u32).sum();
    QUESTS
        .iter()
        .map(|q| match q.id {
            "avatar" => d.profile.avatar.is_some() as u32,
            "bio" => (d.profile.bio.chars().count() >= 40) as u32,
            "server" => (!d.servers.is_empty()) as u32,
            "messages" => own_messages.min(q.goal),
            "status" => d.status_design.is_some() as u32,
            "theme" => (d.settings.theme != "night") as u32,
            _ => 0,
        })
        .collect()
}

pub fn claim(d: &mut UserData, id: &str) -> Result<String, &'static str> {
    let i = QUESTS.iter().position(|q| q.id == id).ok_or(tr("Diese Aufgabe gibt es nicht."))?;
    let q = &QUESTS[i];
    if d.settings.quests_claimed.iter().any(|c| c == id) {
        return Err(tr("Schon abgeholt."));
    }
    if quest_progress(d)[i] < q.goal {
        return Err(tr("Die Aufgabe ist noch nicht erledigt."));
    }
    d.settings.quests_claimed.push(id.into());
    if let Some(it) = q.reward_item {
        if !d.wallet.inventory.iter().any(|x| x == it) {
            d.wallet.inventory.push(it.into());
        }
    }
    d.wallet.log("reward", &crate::lang::say(format!("Aufgabe: {}", q.title)), 0);
    Ok(crate::lang::say(format!("Belohnung abgeholt: {}", q.reward)))
}

// ------------------------------------------------------------------ gift codes

fn b64(s: &str) -> Option<Vec<u8>> {
    URL_SAFE_NO_PAD.decode(s.trim_end_matches('=').replace('+', "-").replace('/', "_")).ok()
}

/// What a gift code holds, read without checking it: only to show what was just redeemed.
pub fn payload(code: &str) -> Option<serde_json::Value> {
    b64(code.trim().split('.').nth(1)?).and_then(|p| serde_json::from_slice(&p).ok())
}

/// Redeems a signed gift code (`SNG1.<payload>.<sig>`) for this account.
pub fn redeem(d: &mut UserData, code: &str, account_id: &str) -> Result<String, &'static str> {
    let code = code.trim();
    let mut parts = code.split('.');
    let (Some("SNG1"), Some(payload), Some(sig_s), None) = (parts.next(), parts.next(), parts.next(), parts.next()) else {
        return Err(tr("Das ist kein SUBNET-Geschenkcode."));
    };
    let key = b64(TEAM_KEY).and_then(|k| <[u8; 32]>::try_from(k).ok()).and_then(|k| VerifyingKey::from_bytes(&k).ok()).ok_or(tr("Der Code konnte nicht geprüft werden."))?;
    let sig = b64(sig_s).and_then(|s| <[u8; 64]>::try_from(s).ok()).map(|s| Signature::from_bytes(&s)).ok_or(tr("Der Code ist beschädigt."))?;
    key.verify(payload.as_bytes(), &sig).map_err(|_| tr("Dieser Code ist nicht echt."))?;
    let data: serde_json::Value = b64(payload).and_then(|p| serde_json::from_slice(&p).ok()).ok_or(tr("Der Code ist beschädigt."))?;
    let me: String = account_id.chars().take(16).collect::<String>().to_lowercase();
    if data["u"].as_str() != Some(me.as_str()) {
        return Err(tr("Dieser Code gehört zu einem anderen Konto."));
    }
    if d.wallet.redeemed.iter().any(|r| r == sig_s) {
        return Err(tr("Diesen Code hast du schon eingelöst."));
    }
    if let Some(exp) = data["x"].as_u64() {
        if exp < now() {
            return Err(tr("Dieser Code ist abgelaufen."));
        }
    }
    let kind = data["g"].as_str().unwrap_or("").to_string();
    apply_gift(d, &kind, &data, sig_s)
}

/// Gives what a gift code holds and remembers the code by `mark`.
pub fn apply_gift(d: &mut UserData, kind: &str, data: &serde_json::Value, mark: &str) -> Result<String, &'static str> {
    if d.wallet.redeemed.iter().any(|r| r == mark) {
        return Err(tr("Diesen Code hast du schon eingelöst."));
    }
    let months = data["m"].as_u64().unwrap_or(1).clamp(1, 120) as u32;
    let msg = match kind {
        "credit" => {
            let cents = data["c"].as_i64().unwrap_or(0).clamp(1, 100_000);
            d.wallet.balance_cents += cents;
            d.wallet.log("redeem", tr("Guthaben-Code"), cents);
            crate::lang::say(format!("{} SUBNET-Guthaben gutgeschrieben.", euro(cents)))
        }
        "fiber-lifetime" => {
            if has_lifetime(&d.wallet) {
                return Err(tr("Du hast Fiber Lifetime schon."));
            }
            grant_lifetime(&mut d.wallet);
            d.wallet.log("redeem", tr("Geschenk: Fiber Lifetime"), 0);
            tr("Fiber Lifetime gehört jetzt dir, für immer. Dazu kommen 25 € SUBNET Guthaben und 4 Uplinks, die bleiben.").to_string()
        }
        "badge" => {
            let id = data["b"].as_str().unwrap_or("");
            let name = crate::badges::BADGES.iter().find(|b| b.id == id).map(|b| b.name).unwrap_or(tr("Abzeichen"));
            crate::lang::say(format!("Freigeschaltet: {name}"))
        }
        "fiber" | "fiber-classic" | "uplink" => {
            d.wallet.add_months(kind, months);
            let name = match kind {
                "fiber" => "Fiber",
                "fiber-classic" => "Fiber Classic",
                _ => "Uplink",
            };
            let label = format!("{name}, {months} {}", if months == 1 { tr("Monat") } else { tr("Monate") });
            d.wallet.log("redeem", &crate::lang::say(format!("Geschenk: {label}")), 0);
            crate::lang::say(format!("{label} ist jetzt aktiv."))
        }
        "item" => {
            let id = data["i"].as_str().unwrap_or("");
            let it = item(id).ok_or(tr("Diesen Artikel gibt es nicht mehr."))?;
            if !d.wallet.inventory.iter().any(|x| x == id) {
                d.wallet.inventory.push(id.into());
            }
            for extra in bundle(id) {
                if !d.wallet.inventory.iter().any(|x| x == extra) {
                    d.wallet.inventory.push((*extra).into());
                }
            }
            d.wallet.log("redeem", &crate::lang::say(format!("Geschenk: {}", it.name)), 0);
            crate::lang::say(format!("{} liegt jetzt in deinem Inventar.", it.name))
        }
        _ => return Err(tr("Diesen Geschenktyp kennt SUBNET noch nicht.")),
    };
    d.wallet.redeemed.push(mark.into());
    Ok(msg)
}

// ------------------------------------------------------------------ tier badges

#[derive(Clone)]
pub struct Tier {
    pub id: String,
    pub name: String,
    pub need: String,
    pub months: u32,
    /// Set where a step is shown, by how high it sits.
    pub rarity: &'static str,
}

/// One tree for every year, from 1 to 10. The first year starts with the account.
const AGE_NAMES: [&str; 10] = ["Keimling", "Jungtrieb", "Jadewächter", "Emerbaum", "Aetherblüte", "Sylvaris", "Vespera", "Noryax", "Crimsonbaum", "Gezeitenbaum"];
const FIBER_NAMES: [&str; 9] = ["Fiber", "Fiber Bronze", "Fiber Silber", "Fiber Gold", "Fiber Platin", "Fiber Diamant", "Fiber Smaragd", "Fiber Rubin", "Fiber Opal"];
const FIBER_MONTHS: [u32; 9] = [0, 1, 3, 6, 12, 18, 24, 36, 48];
/// Fiber Classic has one badge and no ladder.
const CLASSIC_NAMES: [&str; 1] = ["Fiber Classic"];
const CLASSIC_MONTHS: [u32; 1] = [0];

pub fn span(months: u32) -> String {
    if months == 0 {
        tr("Sofort").into()
    } else if months >= 12 && months % 12 == 0 {
        let y = months / 12;
        format!("{y} {}", if y == 1 { tr("Jahr") } else { tr("Jahre") })
    } else if months >= 12 && months % 12 == 6 {
        crate::lang::say(format!("{},5 Jahre", months / 12))
    } else if months >= 12 {
        crate::lang::say(format!("{months} Monate"))
    } else {
        format!("{months} {}", if months == 1 { tr("Monat") } else { tr("Monate") })
    }
}

pub fn age_tiers() -> Vec<Tier> {
    AGE_NAMES.iter().zip(1u32..).map(|(n, y)| Tier { id: format!("age-{y}"), name: crate::lang::tr(n).to_string(), need: format!("{y}. Jahr"), months: (y - 1) * 12, rarity: "" }).collect()
}

pub fn fiber_tiers() -> Vec<Tier> {
    FIBER_NAMES.iter().zip(FIBER_MONTHS).enumerate().map(|(i, (n, m))| Tier { id: format!("fiber-{}", i + 1), name: crate::lang::tr(n).to_string(), need: span(m), months: m, rarity: "" }).collect()
}

pub fn classic_tiers() -> Vec<Tier> {
    CLASSIC_NAMES.iter().zip(CLASSIC_MONTHS).enumerate().map(|(i, (n, m))| Tier { id: format!("classic-{}", i + 1), name: crate::lang::tr(n).to_string(), need: span(m), months: m, rarity: "" }).collect()
}

pub fn uplink_tiers() -> Vec<Tier> {
    // the first step at once, then one more every month
    (0..13).map(|m| Tier { id: format!("uplink-{}", m + 1), name: crate::lang::say(format!("Stufe {}", m + 1)), need: span(m), months: m, rarity: "" }).collect()
}

fn local(ts: u64) -> chrono::DateTime<chrono::Local> {
    chrono::DateTime::from_timestamp(ts as i64, 0).unwrap_or_default().with_timezone(&chrono::Local)
}

/// Whole calendar months since a timestamp: an account from the 14th gets a month older every 14th.
pub fn months_since(ts: u64) -> u32 {
    let (a, b) = (local(ts).date_naive(), local(now()).date_naive());
    (0..).take_while(|m| after_months(a, m + 1) <= b).count() as u32
}

fn after_months(d: chrono::NaiveDate, months: u32) -> chrono::NaiveDate {
    d.checked_add_months(chrono::Months::new(months)).unwrap_or(chrono::NaiveDate::MAX)
}

/// The day an account made at `ts` is that many months old.
pub fn age_day(ts: u64, months: u32) -> u64 {
    local(ts).checked_add_months(chrono::Months::new(months)).map(|d| d.timestamp().max(0) as u64).unwrap_or(ts)
}

/// How far an account is on its way to the next year, day by day, and how many days are left.
pub fn age_way(ts: u64, at: u64) -> (f32, i64) {
    let (a, b) = (local(ts).date_naive(), local(at.max(ts)).date_naive());
    let year = (1..).find(|y| after_months(a, y * 12) > b).unwrap_or(1);
    let (from, to) = (after_months(a, (year - 1) * 12), after_months(a, year * 12));
    ((b - from).num_days() as f32 / (to - from).num_days().max(1) as f32, (to - b).num_days())
}

/// Unpacks a picture that comes with the app.
pub fn picture(bytes: &[u8]) -> slint::Image {
    pixels(bytes).map(slint::Image::from_rgba8).unwrap_or_default()
}

/// The picture scaled to `px` pixels. The graphics card only looks at four pixels when it shrinks a
/// picture, which frays fine lines.
pub fn crisp(img: slint::Image, px: i32) -> slint::Image {
    use std::{cell::RefCell, collections::HashMap};
    // the source stays in here, so its address never belongs to another picture
    type Seen = HashMap<(usize, i32), (slint::SharedPixelBuffer<slint::Rgba8Pixel>, slint::Image)>;
    thread_local!(static SEEN: RefCell<Seen> = RefCell::new(HashMap::new()));
    let Some(src) = img.to_rgba8().filter(|s| px > 0 && s.width() > px as u32) else { return img };
    let key = (src.as_bytes().as_ptr() as usize, px);
    SEEN.with(|s| {
        s.borrow_mut()
            .entry(key)
            .or_insert_with(|| {
                let big = image::RgbaImage::from_raw(src.width(), src.height(), src.as_bytes().to_vec()).unwrap_or_default();
                let i = image::imageops::resize(&big, px as u32, (px as u32 * src.height() / src.width()).max(1), image::imageops::FilterType::Lanczos3);
                (src, slint::Image::from_rgba8(slint::SharedPixelBuffer::clone_from_slice(i.as_raw(), i.width(), i.height())))
            })
            .1
            .clone()
    })
}

pub fn pixels(bytes: &[u8]) -> Option<slint::SharedPixelBuffer<slint::Rgba8Pixel>> {
    let i = image::load_from_memory(bytes).ok()?.to_rgba8();
    Some(slint::SharedPixelBuffer::clone_from_slice(i.as_raw(), i.width(), i.height()))
}

pub fn badge_image(id: &str) -> slint::Image {
    crate::tier_art::small(id).or_else(|| crate::badges::art(id)).map(picture).unwrap_or_default()
}

#[cfg(test)]
mod gift_tests {
    use super::*;

    #[test]
    fn age_follows_the_calendar() {
        let d = |y, m, d| chrono::NaiveDate::from_ymd_opt(y, m, d).unwrap();
        assert_eq!(after_months(d(2018, 2, 18), 106), d(2026, 12, 18));
        assert_eq!(after_months(d(2024, 1, 31), 1), d(2024, 2, 29));
        for m in [0, 1, 11, 12, 106, 120] {
            let made = (chrono::Local::now() - chrono::Months::new(m)).timestamp() as u64;
            assert!(months_since(made) == m || months_since(made) == m.saturating_sub(1), "{m}");
        }
        assert_eq!(months_since(now() + 5000), 0);
        assert_eq!(age_tiers().last().map(|t| (t.months, t.need.clone())), Some((108, "10. Jahr".to_string())));
        assert_eq!(age_tiers()[0].months, 0);
        let at = |y, m, dd| d(y, m, dd).and_hms_opt(12, 0, 0).unwrap().and_local_timezone(chrono::Local).unwrap().timestamp() as u64;
        let made = at(2026, 1, 10);
        assert_eq!(age_way(made, made), (0.0, 365));
        assert_eq!(age_way(made, at(2026, 1, 11)), (1.0 / 365.0, 364));
        assert_eq!(age_way(made, at(2027, 1, 9)).1, 1);
        assert_eq!(age_way(made, at(2027, 1, 10)), (0.0, 365));
    }

    #[test]
    fn codes_get_dashes_and_plans_cost() {
        assert_eq!(format_code("ab12cd34"), "AB12-CD34");
        assert_eq!(format_code("ab12-cd34-ef56-gh78-zz"), "AB12-CD34-EF56-GH78");
        assert_eq!(format_code("abcdefghjkmnpqrs"), "ABCD-EFGH-JKMN-PQRS");
        let mut w = Wallet { balance_cents: 800, ..Default::default() };
        assert!(buy_plan(&mut w, "fiber", 12).is_err());
        buy_plan(&mut w, "fiber", 1).unwrap();
        assert_eq!(w.balance_cents, 1);
        assert!(w.active("fiber").is_some());
    }

    #[test]
    fn buying_takes_it_off_the_wishlist() {
        let mut w = Wallet { balance_cents: 1000, wishlist: vec!["ring-ember".into(), "ring-mono".into()], ..Default::default() };
        buy(&mut w, "ring-ember", false).unwrap();
        assert_eq!(w.wishlist, vec!["ring-mono".to_string()]);
    }

    #[test]
    fn gifts_cost_refund_and_keep() {
        let mut w = Wallet { balance_cents: 1000, ..Default::default() };
        assert!(buy_gift(&mut w, "fiber", 12, "", "").is_err());
        let id = buy_gift(&mut w, "fiber", 1, "  hi  ", "confetti").unwrap();
        assert_eq!(w.balance_cents, 201);
        assert_eq!(w.sent_gifts[0].note, "hi");
        take_back(&mut w, &id).unwrap();
        assert_eq!(w.balance_cents, 1000);
        assert!(take_back(&mut w, &id).is_err());
        assert!(keep_gift(&mut w, &id).is_err());
        let id = buy_gift(&mut w, "fiber-classic", 1, "", "").unwrap();
        keep_gift(&mut w, &id).unwrap();
        assert_eq!(w.months("fiber-classic"), 1);
        assert!(buy_gift(&mut w, "uplink", 1, "", "").is_err());
    }
}
