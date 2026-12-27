//! SUBNET in other languages. The app is written in German; `en.tsv` holds the English for every text
//! the program itself puts on screen (the interface files have their own list, made from the same source).

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::LazyLock;

static EN: AtomicBool = AtomicBool::new(false);

struct List {
    whole: HashMap<&'static str, &'static str>,
    /// texts with gaps, cut at the gaps; the one with the most fixed letters first
    gaps: Vec<(Vec<&'static str>, Vec<&'static str>)>,
}

/// Cuts "An {name} gesendet" into "An " and " gesendet".
fn cut(s: &'static str) -> Vec<&'static str> {
    s.split('{').enumerate().map(|(i, p)| if i == 0 { p } else { p.split_once('}').map_or(p, |x| x.1) }).collect()
}

static LIST: LazyLock<List> = LazyLock::new(|| {
    let (gaps, whole): (Vec<_>, Vec<_>) = include_str!("../lang/en.tsv").lines().filter_map(|l| l.split_once('\t')).partition(|(de, _)| de.contains('{'));
    let mut gaps: Vec<_> = gaps.into_iter().map(|(de, en)| (cut(de), cut(en))).collect();
    gaps.sort_by_key(|(de, _)| std::cmp::Reverse(de.iter().map(|p| p.len()).sum::<usize>()));
    List { whole: whole.into_iter().collect(), gaps }
});

/// True when this changed the language.
pub fn set(language: &str) -> bool {
    let en = language == "en";
    let changed = EN.swap(en, Ordering::Relaxed) != en;
    if changed {
        let _ = slint::select_bundled_translation(if en { "en" } else { "" });
    }
    changed
}

pub fn english() -> bool {
    EN.load(Ordering::Relaxed)
}

/// The text in the chosen language. Unknown texts stay as they are.
pub fn tr(text: &'static str) -> &'static str {
    if english() { LIST.whole.get(text).copied().unwrap_or(text) } else { text }
}

/// Like `tr` for a text put together at runtime: names and numbers in it stay.
pub fn say(text: impl Into<String>) -> String {
    let text = text.into();
    if english() { in_english(&text) } else { text }
}

fn in_english(text: &str) -> String {
    if let Some(en) = LIST.whole.get(text) {
        return en.to_string();
    }
    for (de, en) in &LIST.gaps {
        let Some(found) = fill(text, de) else { continue };
        let mut out = String::from(en[0]);
        for (gap, after) in found.iter().zip(&en[1..]) {
            out += LIST.whole.get(gap).copied().unwrap_or(gap);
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
        assert_eq!(in_english("Gespeichert."), "Saved.");
        assert_eq!(in_english("An Freunde weitergeleitet"), "Forwarded to Friends");
        assert_eq!(in_english("Verschickt an niemanden?"), "Verschickt an niemanden?");
        assert_eq!(in_english("Der Banner ist 20 × 30 Pixel groß. Er braucht mindestens 960 × 540."), "The banner is 20 × 30 pixels. It needs at least 960 × 540.");
        assert_eq!(in_english("Noch 12 Tage bis zum nächsten Baum"), "12 days until the next tree");
    }

    #[test]
    fn every_text_keeps_its_gaps() {
        for (de, en) in &LIST.gaps {
            assert_eq!(de.len(), en.len(), "{de:?}");
        }
        assert!(LIST.whole.len() > 2000);
    }
}
