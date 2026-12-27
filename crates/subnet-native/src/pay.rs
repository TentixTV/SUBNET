//! Payment methods as they are kept: never a full card number or a check code,
//! only what is needed to show the method again (brand, last four digits,
//! expiry, holder). Paying itself still runs through the provider.
//!
//! Stored as one line each in the wallet: `kind|holder|last4|expiry|detail`.
//! Older entries are just the kind ("visa").

use crate::lang::tr;

/// The card brand from the first digits of the number.
pub fn card_brand(number: &str) -> &'static str {
    let d: String = number.chars().filter(|c| c.is_ascii_digit()).collect();
    let n = |k: usize| d.get(..k).and_then(|p| p.parse::<u32>().ok()).unwrap_or(0);
    if d.starts_with('4') {
        "visa"
    } else if (51..=55).contains(&n(2)) || (2221..=2720).contains(&n(4)) {
        "mastercard"
    } else if n(2) == 34 || n(2) == 37 {
        "amex"
    } else if d.starts_with("6011") || d.starts_with("65") || (644..=649).contains(&n(3)) {
        "discover"
    } else if (3528..=3589).contains(&n(4)) {
        "jcb"
    } else if ["5018", "5020", "5038", "5893", "6304", "6759", "6761", "6762", "6763"].iter().any(|p| d.starts_with(p)) {
        "maestro"
    } else {
        "card"
    }
}

/// The Luhn check every card number passes.
pub fn luhn(number: &str) -> bool {
    let d: Vec<u32> = number.chars().filter_map(|c| c.to_digit(10)).collect();
    if d.len() < 12 || d.len() > 19 || number.chars().any(|c| !c.is_ascii_digit() && c != ' ' && c != '-') {
        return false;
    }
    let sum: u32 = d.iter().rev().enumerate().map(|(i, &x)| if i % 2 == 1 { let y = x * 2; if y > 9 { y - 9 } else { y } } else { x }).sum();
    sum % 10 == 0
}

/// Card number in groups as people write it: 4-4-4-4, American Express 4-6-5.
pub fn format_card(raw: &str) -> String {
    let d: String = raw.chars().filter(|c| c.is_ascii_digit()).take(19).collect();
    let groups: &[usize] = if card_brand(&d) == "amex" { &[4, 6, 5] } else { &[4, 4, 4, 4, 3] };
    let mut out = String::new();
    let mut rest = d.as_str();
    for g in groups {
        if rest.is_empty() {
            break;
        }
        let (a, b) = rest.split_at((*g).min(rest.len()));
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(a);
        rest = b;
    }
    out
}

/// "1228" becomes "12/28".
pub fn format_expiry(raw: &str) -> String {
    let d: String = raw.chars().filter(|c| c.is_ascii_digit()).take(4).collect();
    if d.len() > 2 {
        format!("{}/{}", &d[..2], &d[2..])
    } else {
        d
    }
}

/// Month and year, still valid now (the card works until the end of that month).
pub fn expiry_ok(exp: &str, year_now: u32, month_now: u32) -> bool {
    let d: String = exp.chars().filter(|c| c.is_ascii_digit()).collect();
    if d.len() != 4 {
        return false;
    }
    let (m, y) = (d[..2].parse::<u32>().unwrap_or(0), 2000 + d[2..].parse::<u32>().unwrap_or(0));
    (1..=12).contains(&m) && (y > year_now || (y == year_now && m >= month_now)) && y <= year_now + 20
}

/// IBAN in groups of four, upper case.
pub fn format_iban(raw: &str) -> String {
    let c: String = raw.chars().filter(|c| c.is_ascii_alphanumeric()).map(|c| c.to_ascii_uppercase()).take(34).collect();
    c.as_bytes().chunks(4).map(|g| String::from_utf8_lossy(g).into_owned()).collect::<Vec<_>>().join(" ")
}

/// The IBAN check (mod 97).
pub fn iban_ok(raw: &str) -> bool {
    let c: String = raw.chars().filter(|c| c.is_ascii_alphanumeric()).map(|c| c.to_ascii_uppercase()).collect();
    if c.len() < 15 || c.len() > 34 || !c[..2].chars().all(|x| x.is_ascii_alphabetic()) || !c[2..4].chars().all(|x| x.is_ascii_digit()) {
        return false;
    }
    let moved = format!("{}{}", &c[4..], &c[..4]);
    let mut rem: u32 = 0;
    for ch in moved.chars() {
        let v = if ch.is_ascii_digit() { ch.to_digit(10).unwrap() } else { ch as u32 - 'A' as u32 + 10 };
        for digit in v.to_string().chars() {
            rem = (rem * 10 + digit.to_digit(10).unwrap()) % 97;
        }
    }
    rem == 1
}

pub fn email_ok(s: &str) -> bool {
    let s = s.trim();
    let Some((a, b)) = s.split_once('@') else { return false };
    !a.is_empty() && b.contains('.') && !b.starts_with('.') && !b.ends_with('.') && !s.contains(' ') && s.len() <= 120
}

/// One stored method, ready to show.
pub struct Method {
    pub raw: String,
    pub kind: String,
    pub holder: String,
    pub last4: String,
    pub expiry: String,
    pub detail: String,
}

pub fn parse(raw: &str) -> Method {
    let mut p = raw.splitn(5, '|');
    let kind = p.next().unwrap_or_default().to_string();
    Method {
        raw: raw.to_string(),
        kind,
        holder: p.next().unwrap_or_default().to_string(),
        last4: p.next().unwrap_or_default().to_string(),
        expiry: p.next().unwrap_or_default().to_string(),
        detail: p.next().unwrap_or_default().to_string(),
    }
}

pub fn brand_title(kind: &str) -> &'static str {
    match kind {
        "visa" => "Visa",
        "mastercard" => "Mastercard",
        "amex" => "American Express",
        "discover" => "Discover",
        "jcb" => "JCB",
        "maestro" => "Maestro",
        "paypal" => "PayPal",
        "sepa" | "sofort" => tr("Bankkonto (SEPA)"),
        "stripe" => "Stripe",
        _ => tr("Kreditkarte"),
    }
}

/// Masks an e-mail for showing: "ma•••@web.de".
pub fn mask_mail(m: &str) -> String {
    match m.split_once('@') {
        Some((a, b)) => format!("{}•••@{b}", a.chars().take(2).collect::<String>()),
        None => m.to_string(),
    }
}

/// Checks a new method and turns it into the line that is kept. Errors are for the person.
/// `kind`: "card", "paypal" or "sepa".
pub fn make(kind: &str, holder: &str, number: &str, expiry: &str, cvc: &str, year_now: u32, month_now: u32) -> Result<String, &'static str> {
    let holder: String = holder.trim().chars().filter(|c| *c != '|' && !c.is_control()).take(60).collect();
    match kind {
        "card" => {
            if holder.chars().count() < 3 {
                return Err(tr("Trag den Namen ein, der auf der Karte steht."));
            }
            if !luhn(number) {
                return Err(tr("Diese Kartennummer stimmt nicht. Schau nochmal nach."));
            }
            if !expiry_ok(expiry, year_now, month_now) {
                return Err(tr("Das Ablaufdatum stimmt nicht oder die Karte ist abgelaufen."));
            }
            let brand = card_brand(number);
            let need = if brand == "amex" { 4 } else { 3 };
            if cvc.len() != need || !cvc.chars().all(|c| c.is_ascii_digit()) {
                return Err(if need == 4 { tr("Die Prüfnummer hat bei American Express 4 Ziffern (vorne auf der Karte).") } else { tr("Die Prüfnummer hat 3 Ziffern (hinten auf der Karte).") });
            }
            let d: String = number.chars().filter(|c| c.is_ascii_digit()).collect();
            Ok(format!("{brand}|{holder}|{}|{}|", &d[d.len() - 4..], format_expiry(expiry)))
        }
        "paypal" => {
            if !email_ok(number) {
                return Err(tr("Trag die E-Mail-Adresse deines PayPal-Kontos ein."));
            }
            Ok(format!("paypal|{holder}|||{}", mask_mail(number.trim())))
        }
        "sepa" => {
            if holder.chars().count() < 3 {
                return Err(tr("Trag den Namen des Kontoinhabers ein."));
            }
            if !iban_ok(number) {
                return Err(tr("Diese IBAN stimmt nicht. Schau nochmal nach."));
            }
            let c: String = number.chars().filter(|c| c.is_ascii_alphanumeric()).map(|c| c.to_ascii_uppercase()).collect();
            Ok(format!("sepa|{holder}|{}||{}", &c[c.len() - 4..], &c[..2]))
        }
        _ => Err(tr("Diese Zahlungsart gibt es nicht.")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cards_are_checked() {
        assert!(luhn("4242 4242 4242 4242"));
        assert!(!luhn("4242 4242 4242 4241"));
        assert_eq!(card_brand("4242"), "visa");
        assert_eq!(card_brand("5555555555554444"), "mastercard");
        assert_eq!(card_brand("2223003122003222"), "mastercard");
        assert_eq!(card_brand("378282246310005"), "amex");
        assert_eq!(format_card("4242424242424242"), "4242 4242 4242 4242");
        assert_eq!(format_card("378282246310005"), "3782 822463 10005");
        assert_eq!(format_expiry("1228"), "12/28");
    }

    #[test]
    fn expiry_and_iban() {
        assert!(expiry_ok("12/26", 2026, 12));
        assert!(!expiry_ok("11/26", 2026, 12));
        assert!(!expiry_ok("13/27", 2026, 1));
        assert!(iban_ok("DE89 3704 0044 0532 0130 00"));
        assert!(!iban_ok("DE89 3704 0044 0532 0130 01"));
        assert_eq!(format_iban("de89370400440532013000"), "DE89 3704 0044 0532 0130 00");
    }

    #[test]
    fn only_safe_parts_are_kept() {
        let line = make("card", "Max Muster", "4242 4242 4242 4242", "12/30", "123", 2026, 12).unwrap();
        assert_eq!(line, "visa|Max Muster|4242|12/30|");
        assert!(!line.contains("4242 4242"));
        assert!(!line.contains("123|"));
        assert!(make("card", "Max Muster", "4242 4242 4242 4242", "12/30", "12", 2026, 12).is_err());
        assert_eq!(make("paypal", "", "max@web.de", "", "", 2026, 12).unwrap(), "paypal||||ma•••@web.de");
        assert_eq!(make("sepa", "Max Muster", "DE89370400440532013000", "", "", 2026, 12).unwrap(), "sepa|Max Muster|3000||DE");
        let m = parse("visa");
        assert_eq!((m.kind.as_str(), m.last4.as_str()), ("visa", ""));
    }
}
