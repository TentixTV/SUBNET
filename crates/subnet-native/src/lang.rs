//! SUBNET in other languages. The app is written in German; `lang/<code>.tsv` holds the translation of every
//! text the program itself puts on screen. The interface files have their own lists, see `scripts/lang.py`.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::OnceLock;

const LANGS: [(&str, &str); 8] = [
    ("en", include_str!("../lang/en.tsv")),
    ("nl", include_str!("../lang/nl.tsv")),
    ("es", include_str!("../lang/es.tsv")),
    ("fr", include_str!("../lang/fr.tsv")),
    ("pl", include_str!("../lang/pl.tsv")),
    ("tr", include_str!("../lang/tr.tsv")),
    ("ru", include_str!("../lang/ru.tsv")),
    ("ja", include_str!("../lang/ja.tsv")),
];

/// 0 is German, every other number is the place in `LANGS` plus one.
static NOW: AtomicUsize = AtomicUsize::new(0);

struct List {
    whole: HashMap<&'static str, &'static str>,
    /// texts with gaps, cut at the gaps; the one with the most fixed letters first
    gaps: Vec<(Vec<&'static str>, Vec<&'static str>)>,
}

/// Cuts "An {name} gesendet" into "An " and " gesendet".
fn cut(s: &'static str) -> Vec<&'static str> {
    s.split('{').enumerate().map(|(i, p)| if i == 0 { p } else { p.split_once('}').map_or(p, |x| x.1) }).collect()
}

fn read(tsv: &'static str) -> List {
    let (gaps, whole): (Vec<_>, Vec<_>) = tsv.lines().filter_map(|l| l.split_once('\t')).partition(|(de, _)| de.contains('{'));
    let mut gaps: Vec<_> = gaps.into_iter().map(|(de, en)| (cut(de), cut(en))).collect();
    gaps.sort_by_key(|(de, _)| std::cmp::Reverse(de.iter().map(|p| p.len()).sum::<usize>()));
    List { whole: whole.into_iter().collect(), gaps }
}

/// The list of the chosen language, none for German.
fn list() -> Option<&'static List> {
    static LISTS: [OnceLock<List>; LANGS.len()] = [const { OnceLock::new() }; LANGS.len()];
    let i = NOW.load(Ordering::Relaxed).checked_sub(1)?;
    Some(LISTS[i].get_or_init(|| read(LANGS[i].1)))
}

fn code() -> &'static str {
    NOW.load(Ordering::Relaxed).checked_sub(1).map_or("de", |i| LANGS[i].0)
}

pub fn known(language: &str) -> bool {
    language == "de" || LANGS.iter().any(|l| l.0 == language)
}

/// True when this changed the language.
pub fn set(language: &str) -> bool {
    let new = LANGS.iter().position(|l| l.0 == language).map_or(0, |i| i + 1);
    let changed = NOW.swap(new, Ordering::Relaxed) != new;
    if changed {
        let _ = slint::select_bundled_translation(if new == 0 { "" } else { language });
    }
    changed
}

pub fn english() -> bool {
    code() == "en"
}

pub fn german() -> bool {
    code() == "de"
}

/// A day written out: "28. Dezember 2026", "28 December 2026", "2026年12月28日".
pub fn date(d: chrono::NaiveDate) -> String {
    use chrono::Datelike;
    const MONTHS: [&str; 12] = ["Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember"];
    let (day, month, year) = (d.day(), tr(MONTHS[d.month0() as usize]), d.year());
    match code() {
        "de" => format!("{day}. {month} {year}"),
        "ja" => format!("{year}年{month}{day}日"),
        "es" => format!("{day} de {month} de {year}"),
        _ => format!("{day} {month} {year}"),
    }
}

/// The text in the chosen language. Unknown texts stay as they are.
pub fn tr(text: &'static str) -> &'static str {
    list().and_then(|l| l.whole.get(text).copied()).unwrap_or(text)
}

/// Like `tr` for a text put together at runtime: names and numbers in it stay.
pub fn say(text: impl Into<String>) -> String {
    let text = text.into();
    match list() {
        Some(l) => translate(l, &text),
        None => text,
    }
}

fn translate(list: &List, text: &str) -> String {
    if let Some(en) = list.whole.get(text) {
        return en.to_string();
    }
    for (de, en) in &list.gaps {
        let Some(found) = fill(text, de) else { continue };
        let mut out = String::from(en[0]);
        for (gap, after) in found.iter().zip(&en[1..]) {
            out += list.whole.get(gap).copied().unwrap_or(gap);
            out += after;
        }
        return out;
    }
    text.to_string()
}

/// What stands in the gaps of `text`, if it is made from these pieces.
fn fill<'a>(text: &'a str, pieces: &[&str]) -> Option<Vec<&'a str>> {
    let mut rest = text.strip_prefix(pieces[0])?;
    let mut found = Vec::new();
    for (i, piece) in pieces[1..].iter().enumerate() {
        let last = i + 2 == pieces.len();
        let at = if last { rest.len().checked_sub(piece.len()).filter(|_| rest.ends_with(piece))? } else { rest.find(piece)? };
        found.push(&rest[..at]);
        rest = &rest[at + piece.len()..];
    }
    Some(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_find_their_english() {
        let en = read(LANGS[0].1);
        let in_english = |text| translate(&en, text);
        assert_eq!(in_english("Gespeichert."), "Saved.");
        assert_eq!(in_english("An Freunde weitergeleitet"), "Forwarded to Friends");
        assert_eq!(in_english("Verschickt an niemanden?"), "Verschickt an niemanden?");
        assert_eq!(in_english("Der Banner ist 20 × 30 Pixel groß. Er braucht mindestens 960 × 540."), "The banner is 20 × 30 pixels. It needs at least 960 × 540.");
        assert_eq!(in_english("Noch 12 Tage bis zum nächsten Baum"), "12 days until the next tree");
    }

    #[test]
    fn every_text_keeps_its_gaps() {
        let texts = LANGS[0].1.lines().count();
        for (code, tsv) in LANGS {
            let list = read(tsv);
            for (de, other) in &list.gaps {
                assert_eq!(de.len(), other.len(), "{code}: {de:?}");
            }
            assert!(tsv.lines().count() * 10 > texts * 8, "{code} has too few texts");
        }
    }
}
