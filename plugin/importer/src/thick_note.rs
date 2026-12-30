//! The thickness that a note of the sheet says in words, for a part of one view (#301): `1/4 THK`, `THICKNESS 6 MM`, `1/4" PLATE`.
//! It is taken only with "Build it, and mark each guess", when no size and no typed number says it, when the note has one number
//! and no word that is not known, and when all such notes agree. The part then says "check this" at its thickness.
//! Provenance: original code; the rule is docs/decisions/301-plain-parts.md.

use crate::thick::{in_order, is_thickness};
use pdf2sc_plugin::file::{File, Unit};
use pdf2sc_reader::sizes::Aside;

/// Words that say it for sure beside a number.
const SURE: [&str; 5] = ["THK", "THICK", "THICKNESS", "DICKE", "DICK"];
/// Words that go with the thickness of the stock: `1/4 PLATE`, `MATL .25 ALUM`. MAT'L comes as MAT and L.
const STOCK: [&str; 13] = [
    "PLATE",
    "PL",
    "STOCK",
    "MATL",
    "MAT",
    "L",
    "MATERIAL",
    "ALUM",
    "ALUMINUM",
    "ALUMINIUM",
    "STEEL",
    "BRASS",
    "FLAT",
];
/// mm: two notes that are so close say the same.
const SAME: f64 = 1e-6;

/// What one note says.
#[derive(Clone, Debug, PartialEq)]
pub struct Noted {
    pub mm: f64,
    pub text: String,
}

/// 1/4, .25, 0.25, 6 or 2,5.
fn number(text: &str) -> Option<f64> {
    if let Some((over, under)) = text.split_once('/') {
        let (over, under) = (over.parse::<f64>().ok()?, under.parse::<f64>().ok()?);
        return (under > 0.0).then(|| over / under);
    }
    text.replace(',', ".").parse().ok()
}

/// Digits with their signs, letters, and each other sign alone. What stands in square brackets is the same size in the other
/// unit, and is left out.
fn pieces(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let (mut inside, mut before) = (false, 3);
    for c in text.to_uppercase().chars() {
        inside = (inside || c == '[') && c != ']';
        let sort = match c {
            _ if inside || c == ']' || c.is_whitespace() => 3,
            '0'..='9' | '.' | ',' | '/' => 0,
            c if c.is_alphabetic() => 1,
            _ => 2,
        };
        match out.last_mut() {
            Some(last) if sort < 2 && sort == before => last.push(c),
            _ if sort < 3 => out.push(c.into()),
            _ => {}
        }
        before = sort;
    }
    out
}

/// (the thickness in mm, whether a word says for sure that it is one)
fn said(text: &str, sheet: Option<Unit>) -> Option<(f64, bool)> {
    let (mut values, mut unit, mut sure, mut stock) = (Vec::new(), None, false, false);
    // 304 STEEL and 6061 ALUM name an alloy: beside such a word only a number with a unit, a point or a fraction is a size.
    let mut bare = false;
    let mut whole: Option<f64> = None;
    for piece in pieces(text) {
        let has_digit = piece.contains(|c: char| c.is_ascii_digit());
        match piece.as_str() {
            p if has_digit => {
                let value = number(p)?;
                bare = !p.contains(['.', ',', '/']);
                // 1 1/2 is one number.
                match whole.take().filter(|_| p.contains('/')) {
                    Some(before) => *values.last_mut()? = before + value,
                    None => values.push(value),
                }
                whole = (value.fract() == 0.0 && !p.contains('/')).then_some(value);
                continue;
            }
            "MM" => unit = Some(Unit::Mm),
            "IN" | "INCH" | "INCHES" | "\"" => unit = Some(Unit::Inch),
            p if SURE.contains(&p) => sure = true,
            p if STOCK.contains(&p) => stock = true,
            p if p.chars().all(char::is_alphabetic) => return None,
            _ => {}
        }
        whole = None;
    }
    let [value] = values[..] else { return None };
    let mm = value * unit.or(sheet)?.factor();
    let stock = stock && (unit.is_some() || !bare);
    (mm > 0.0 && mm.is_finite() && (sure || stock)).then_some((mm, sure))
}

/// The one thickness that the notes of the sheet say. None when a note that speaks of a thickness for sure cannot be read so,
/// or when two notes differ: then the person says it.
pub fn noted(file: &File, asides: &[Aside]) -> Option<Noted> {
    let material = file.drawing.title_block.material.as_ref();
    let texts = in_order(material, asides);
    let all: Vec<(Option<(f64, bool)>, &String)> = texts
        .iter()
        .map(|t| (said(t, file.drawing.unit), t))
        .collect();
    if all
        .iter()
        .any(|(said, t)| said.is_none() && is_thickness(t))
    {
        return None;
    }
    let any_sure = all.iter().any(|(said, _)| said.is_some_and(|s| s.1));
    let mut counted = all
        .iter()
        .filter_map(|(said, t)| said.filter(|s| s.1 == any_sure).map(|s| (s.0, *t)));
    let (mm, text) = counted.next()?;
    counted
        .all(|(other, _)| (other - mm).abs() < SAME)
        .then(|| Noted {
            mm,
            text: text.clone(),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_with_one_number_and_known_words_says_the_thickness() {
        let inch = Some(Unit::Inch);
        for (text, sheet, mm) in [
            ("THK .1875", inch, 4.7625),
            ("1/4 THK", inch, 6.35),
            ("THICKNESS: 6", Some(Unit::Mm), 6.0),
            ("3MM THK", inch, 3.0),
            ("1/4\" THICK", None, 6.35),
            ("1 1/2 IN THICK", Some(Unit::Mm), 38.1),
            (".125 THK [3.17]", inch, 3.175),
            ("THK .500 [12.70]", inch, 12.7),
            ("2,5 DICK", Some(Unit::Mm), 2.5),
        ] {
            let (got, sure) = said(text, sheet).unwrap_or_else(|| panic!("{text}"));
            assert!((got - mm).abs() < 1e-9 && sure, "{text}: {got}");
        }
        for text in [
            "1/4 PLATE",
            "MATL .25 ALUM",
            ".25 STOCK",
            "MAT'L: 1/4 STEEL",
        ] {
            let (got, sure) = said(text, inch).unwrap_or_else(|| panic!("{text}"));
            assert!((got - 6.35).abs() < 1e-9 && !sure, "{text}: {got}");
        }
    }

    #[test]
    fn a_note_with_two_numbers_an_unknown_word_or_no_unit_says_nothing() {
        for text in [
            "6 THK",
            "THK 6 TO 8",
            "0.0002 THK CHROME",
            "6061 ALUM",
            "304 STEEL",
            "6 PLATE",
            "PLATE 3 X 40",
            "SHEET 1",
            "THK",
            "0 THK",
            "1/0 THK",
            "WALL 3 THK MIN",
        ] {
            let sheet = (text != "6 THK").then_some(Unit::Mm);
            assert!(said(text, sheet).is_none(), "{text}");
        }
    }
}
