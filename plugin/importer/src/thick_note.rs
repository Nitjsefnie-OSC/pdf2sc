//! The thickness that a note of the sheet says in words, for a part of one view (#301): `1/4 THK`, `THICKNESS 6 MM`, `1/4" PLATE`.
//! It is taken only with "Build it, and mark each guess", when no size and no typed number says it, when the note has one number
//! and no word that is not known, and when all such notes agree. The part then says "check this" at its thickness. Each note of
//! the sheet is read, also one that the list for the person (thick.rs) leaves out: `MATL 3/16 IN ALUM`. A bare whole number
//! beside a word for stock (`MATL 4 ALUM`, `5 PLATE`) is never taken, and it stops a note that says another thickness.
//! Provenance: original code; the rule is docs/decisions/301-plain-parts.md.

use crate::thick::is_thickness;
use pdf2sc_plugin::file::{File, Unit};
use pdf2sc_reader::sizes::{Aside, Topic};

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

/// A bare whole number beside a word for stock that is so large names an alloy: 304, 1018, 6061.
const ALLOY: f64 = 100.0;

/// How sure a note is to say the thickness: by a word for it, by a word for stock beside a number with a unit, a point or a
/// fraction, or by such a word beside a bare whole number, which can be an alloy or a count as well.
#[derive(Clone, Copy, Debug, PartialEq)]
enum By {
    Word,
    Stock,
    Bare,
}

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

/// The thickness in mm, and by what the note says it.
fn said(text: &str, sheet: Option<Unit>) -> Option<(f64, By)> {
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
    let by = match (sure, stock) {
        (true, _) => By::Word,
        (false, true) if unit.is_some() || !bare => By::Stock,
        // 304 STEEL and 6061 ALUM name an alloy and say nothing.
        (false, true) if value < ALLOY => By::Bare,
        (false, true) => return None,
        (false, false) => return None,
    };
    (mm > 0.0 && mm.is_finite()).then_some((mm, by))
}

/// The notes of the sheet and the texts of its title block, each once, and the field MATERIAL behind its word.
fn texts(material: Option<&String>, asides: &[Aside]) -> Vec<(String, String)> {
    let notes = asides
        .iter()
        .filter(|a| matches!(a.topic, Topic::Notes | Topic::TitleBlock));
    let notes = notes.flat_map(|a| a.each.iter().map(|e| (e[0].clone(), e[0].clone())));
    let field = material.map(|m| (m.clone(), format!("MATERIAL {m}")));
    let mut out: Vec<(String, String)> = Vec::new();
    for one in notes.chain(field) {
        if !out.iter().any(|o| o.0 == one.0) {
            out.push(one);
        }
    }
    out
}

/// The one thickness that the notes of the sheet say. None when a note that speaks of a thickness for sure cannot be read so,
/// when two notes differ, or when a bare number beside a word for stock says another one: then the person says it.
pub fn noted(file: &File, asides: &[Aside]) -> Option<Noted> {
    let material = file.drawing.title_block.material.as_ref();
    of_notes(file.drawing.unit, material, asides)
}

fn of_notes(unit: Option<Unit>, material: Option<&String>, asides: &[Aside]) -> Option<Noted> {
    let every = asides.iter().flat_map(|a| a.each.iter().map(|e| &e[0]));
    if every
        .into_iter()
        .any(|t| is_thickness(t) && said(t, unit).is_none())
    {
        return None;
    }
    let texts = texts(material, asides);
    let all = texts.iter().filter_map(|(text, read)| {
        let (mm, by) = said(read, unit).or_else(|| said(text, unit))?;
        Some((mm, by, text))
    });
    let all: Vec<(f64, By, &String)> = all.collect();
    // What a word for the thickness says goes before what the stock says.
    let best = if all.iter().any(|a| a.1 == By::Word) {
        By::Word
    } else {
        By::Stock
    };
    let (mm, _, text) = *all.iter().find(|a| a.1 == best)?;
    let agrees =
        |a: &(f64, By, &String)| (a.1 == By::Stock && best == By::Word) || (a.0 - mm).abs() < SAME;
    all.iter().all(agrees).then(|| Noted {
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
            let (got, by) = said(text, sheet).unwrap_or_else(|| panic!("{text}"));
            assert!((got - mm).abs() < 1e-9 && by == By::Word, "{text}: {got}");
        }
        for text in [
            "1/4 PLATE",
            "MATL .25 ALUM",
            ".25 STOCK",
            "MAT'L: 1/4 STEEL",
            "MATL 1/4 IN ALUM",
            "MATERIAL: 6.35 MM STEEL",
        ] {
            let (got, by) = said(text, inch).unwrap_or_else(|| panic!("{text}"));
            assert!(
                (got - 6.35).abs() < 1e-9 && by == By::Stock,
                "{text}: {got}"
            );
        }
    }

    fn sheet_with(notes: &[&str], material: Option<&str>) -> Option<Noted> {
        let each = notes.iter().map(|n| [n.to_string(), "a note".to_string()]);
        let aside = Aside {
            topic: Topic::Notes,
            text: notes.join("; "),
            each: each.collect(),
        };
        of_notes(
            Some(Unit::Inch),
            material.map(String::from).as_ref(),
            &[aside],
        )
    }

    /// The whole way from the notes of a sheet: the stock with a unit word is the thickness, beside a title and a count.
    #[test]
    fn the_stock_with_a_unit_a_fraction_or_a_point_gives_the_thickness() {
        let got = sheet_with(&["MATL 3/16 IN ALUM", "PLATE", "QTY 2"], None).expect("a thickness");
        assert!((got.mm - 4.7625).abs() < 1e-9, "{got:?}");
        assert_eq!(got.text, "MATL 3/16 IN ALUM");
        for note in ["1/4 PLATE", "MATL .25 ALUM", ".25 STOCK", "6.35 MM STEEL"] {
            let got =
                sheet_with(&[note, "BREAK ALL EDGES"], None).unwrap_or_else(|| panic!("{note}"));
            assert!((got.mm - 6.35).abs() < 1e-9, "{note}: {got:?}");
        }
        let got = sheet_with(&["DEBURR"], Some("1/4 ALUM")).expect("by the field MATERIAL");
        assert!(
            (got.mm - 6.35).abs() < 1e-9 && got.text == "1/4 ALUM",
            "{got:?}"
        );
        let got = sheet_with(&["MATL 3/16 IN ALUM", "6061 ALUM"], None).expect("beside an alloy");
        assert!((got.mm - 4.7625).abs() < 1e-9, "{got:?}");
        // A note about the thickness that has words that are not known stops all.
        let got = sheet_with(&["1/4 PLATE", "MILL TO 3/16 THK"], None);
        assert_eq!(got, None, "MILL and TO are not known");
        // A word for the thickness goes before the stock.
        let got = sheet_with(&["1/4 PLATE", "3/16 THK"], None).expect("the word");
        assert!((got.mm - 4.7625).abs() < 1e-9, "{got:?}");
    }

    #[test]
    fn a_bare_whole_number_beside_the_stock_stays_a_question() {
        for note in ["MATL 4 ALUM", "5 PLATE", "6061 ALUM", "304 STEEL", "2 PL"] {
            assert_eq!(sheet_with(&[note], None), None, "{note}");
        }
        assert_eq!(sheet_with(&["DEBURR"], Some("6061 ALUM")), None);
        // Two notes that differ, and a bare number that says another thickness than a clear note.
        assert_eq!(sheet_with(&["1/4 PLATE", "MATL .375 ALUM"], None), None);
        assert_eq!(sheet_with(&["MATL 3/16 IN ALUM", "5 PLATE"], None), None);
        assert_eq!(sheet_with(&["PLATE", "QTY 2"], None), None);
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
            // A bare whole number beside the stock is known as such, and never taken.
            let taken = said(text, sheet).filter(|s| s.1 != By::Bare);
            assert!(taken.is_none(), "{text}");
        }
    }
}
