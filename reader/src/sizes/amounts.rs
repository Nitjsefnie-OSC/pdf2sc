//! Where a unit belongs to an amount or to a thing that is bought, and not to the drawing: 0.005 MILLIMETERS, 1/2" PIPE.
//! Provenance: `is_bought` is from the port of `web/page/read-unit.js`, of this repository; the rest is original code (#46).

use super::pattern::patterns;
use super::unit::NAMES_ELSEWHERE;

patterns! {
    /// A number before the unit that is no amount: the one of a note, 1. INCHES, and the one or the year of a standard,
    /// ASME Y14.5 - 2009 INCHES.
    NO_AMOUNT = new(r"(?:^|\bNOTES?[:.]? ?)\d{{1,2}}\. ?$|\b(?:ASME|ANSI|ISO|DIN|ASTM|BS|EN|JIS|MIL)\b(?: ?[-:]| ?[A-Z]*\d[\dA-Z.-]*)* \d{{4}}(?:-\d+)?[.,]? ?$");
    /// 25 POUND-INCHES is a torque, 4 SQUARE INCHES an area.
    MEASURE = new(r"\b(?:MICRO|POUNDS?|LBF?S?|OUNCES?|OZF?|NEWTONS?|KGF|SQUARE|SQ|CUBIC|CU)\.?[ -]{{0,3}}$");
}

fn is_number(word: &str) -> bool {
    word.contains(|c: char| c.is_ascii_digit())
        && word
            .chars()
            .all(|c| c.is_ascii_digit() || "±+-.,/⁄(".contains(c))
}

fn last_word(text: &str) -> Option<&str> {
    text.split(' ').rfind(|w| !w.is_empty())
}

/// Is the unit in `text[from..to]` the one of an amount or of a thing that is bought: 0.005 MILLIMETERS, POUND-INCHES, INCHES PIPE?
pub fn is_of_amount(text: &str, (from, to): (usize, usize)) -> bool {
    let before = &text[..from];
    let is_amount = last_word(before).is_some_and(is_number) && !NO_AMOUNT.is(before);
    let behind = text[to..].strip_prefix(' ').unwrap_or_default();
    is_amount || MEASURE.is(before) || behind.split(' ').next().is_some_and(is_bought)
}

/// What the unit of a whole sheet is said of. SIZES is not enough: PIPE can stand on the line above it.
const OF_SHEET: [&str; 8] = [
    "ALL",
    "DIMENSIONS",
    "DIMENSION",
    "DIMS",
    "DIM",
    "UNITS",
    "UNIT",
    "DRAWING",
];
/// Behind these the unit needs one of `OF_SHEET` too: IN MM, ARE MILLIMETERS, TOLERANCES MM.
const OF_MORE: [&str; 6] = ["IN", "ARE", "IS", "TOLERANCES", "TOLERANCE", "SIZES"];
/// What names no other thing.
const NO_THING: [&str; 21] = [
    "AND",
    "THE",
    "THESE",
    "THIS",
    "NOTE",
    "NOTES",
    "GENERAL",
    "LINEAR",
    "VALUES",
    "OTHER",
    "PART",
    "UNLESS",
    "OTHERWISE",
    "SPECIFIED",
    "NOTED",
    "STATED",
    "SHOWN",
    "INDICATED",
    "GIVEN",
    "EXPRESSED",
    "MEASURED",
];
/// What can follow the unit of a whole sheet.
const BEHIND: [&str; 9] = [
    "UNLESS",
    "EXCEPT",
    "AND",
    "UNITS",
    "UNIT",
    "TOLERANCES",
    "TOLERANCE",
    "SCALE",
    "DO",
];

/// Is the unit in `text[from..to]` said of the whole sheet: ALL DIMENSIONS IN MM, UNITS: MM? Then no word before it in its
/// sentence, nor the one behind it, is another thing: SCREW SIZES IN MM, 5 GRAM-MILLIMETERS and Ø5 MILLIMETERS speak of one.
/// `is_long`: a long word needs no name, MILLIMETERS UNLESS NOTED.
pub fn is_of_sheet(text: &str, (from, to): (usize, usize), is_long: bool) -> bool {
    fn bare(word: &str) -> &str {
        word.trim_matches(|c: char| !c.is_alphanumeric())
    }
    let (mut is_named, mut needs_name) = (false, !is_long);
    for word in text[..from].split(' ').rev() {
        let own = bare(word);
        let is_number = !own.is_empty() && own.bytes().all(|c| c.is_ascii_digit());
        if OF_SHEET.contains(&own) || NAMES_ELSEWHERE.contains(&own) {
            is_named = true;
        } else if word.ends_with(['.', ';', '|']) || (is_number && word.ends_with(')')) {
            // Another sentence, the number of a note, or another field.
            break;
        } else if OF_MORE.contains(&own) {
            needs_name = true;
        } else if !own.is_empty() && !NO_THING.contains(&own) {
            return false;
        }
    }
    let mut behind = text[to..].split(' ');
    let right = behind.next().unwrap_or_default();
    let next = bare(behind.next().unwrap_or_default());
    let ends = right.ends_with(['.', ',', ';']) || next.is_empty() || BEHIND.contains(&next);
    (is_named || !needs_name) && bare(right).is_empty() && ends
}

/// Does a line that ends in IN speak of one thing, SCREW SIZES ARE IN, and none of the sheet, DIMENSIONS ARE IN? Then a unit
/// without a name in its own text can be the next line of that note. Ø2.5 IN and 25 LB IN end in a unit.
pub fn is_cut_at_a_thing(texts: &[String]) -> bool {
    let lines = texts.iter().filter_map(|text| {
        let line = text.trim_end_matches([' ', ':', '：', '=']);
        let before = line.strip_suffix(" IN")?;
        let size = last_word(before)?.trim_start_matches(['Ø', 'R']);
        let is_unit = is_number(size) || MEASURE.is(before);
        (!is_unit).then(|| is_of_sheet(line, (line.len(), line.len()), false))
    });
    let of_sheet: Vec<bool> = lines.collect();
    !of_sheet.is_empty() && !of_sheet.contains(&true)
}

/// Can the unit in `text[from..to]` be the end of a note that began on another line: MILLIMETERS., (MM) or INCHES AND POLISH?
/// Nothing stands before it in its text. Behind 1. INCHES a note of its own begins, and INCHES UNLESS OTHERWISE SPECIFIED is
/// what a sheet says of itself.
pub fn can_carry_on(text: &str, (from, to): (usize, usize)) -> bool {
    let mut behind = text[to..].split(|c: char| !c.is_alphanumeric());
    let next = behind.find(|word| !word.is_empty());
    !text[..from].contains(char::is_alphanumeric) && next != Some("UNLESS")
}

/// Does a line speak of the sheet and end where its unit is due: DIMENSIONS ARE IN, UNITS:, DIMENSIONS (? A name without a sign
/// is not enough: UNIT is the head of a column in a list of parts too.
pub fn is_unit_due(texts: &[String]) -> bool {
    const TAKE_A_UNIT: [&str; 6] = ["DIMENSIONS", "DIMENSION", "DIMS", "DIM", "UNITS", "UNIT"];
    texts.iter().any(|text| {
        let text = text.trim_end();
        let line = text.trim_end_matches([' ', ':', '：', '=', '(', '（', '[']);
        let last = last_word(line).unwrap_or_default().trim_end_matches('.');
        let is_name = TAKE_A_UNIT.contains(&last) || NAMES_ELSEWHERE.contains(&last);
        let is_due = last == "IN" || (is_name && line.len() < text.len());
        is_due && is_of_sheet(line, (line.len(), line.len()), false)
    })
}

/// A thread or a pipe has inches on a drawing in millimeters too.
pub fn is_bought(text: &str) -> bool {
    const WHOLE: [&str; 17] = [
        "NC", "NF", "NS", "PIPE", "TUBE", "THREAD", "THREADS", "THD", "THDS", "TAP", "TAPPED",
        "BOLT", "BOLTS", "SCREW", "SCREWS", "NPT", "BSP",
    ];
    // UNC, UNF-2A and UNEF2B, and not UNLESS or UNITS.
    const UNIFIED: [&str; 14] = [
        "", "C", "F", "EF", "S", "M", "J", "JC", "JF", "JEF", "R", "RC", "RF", "REF",
    ];
    let is_unified = |w: &str| {
        let series = w.strip_prefix("UN");
        let series = series.and_then(|s| s.split(|c: char| c.is_ascii_digit()).next());
        // UNCX.75: the depth stands right behind it.
        series.is_some_and(|s| UNIFIED.contains(&s.strip_suffix('X').unwrap_or(s)))
    };
    text.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| {
        WHOLE.contains(&w)
            || is_unified(w)
            || ["NPT", "BSP"].iter().any(|start| w.starts_with(start))
    })
}

#[cfg(test)]
mod tests {
    use super::{can_carry_on, is_bought, is_cut_at_a_thing, is_of_sheet, is_unit_due};
    use crate::sizes::Unit;
    use crate::sizes::letters::upper;
    use crate::sizes::unit::units_of;

    fn named(text: &str) -> Vec<Unit> {
        units_of(&[upper(text)])
    }

    /// #46: the unit of an amount, of a pipe or of a torque.
    #[test]
    fn a_long_word_at_an_amount_names_no_unit() {
        for text in [
            "PLATING THICKNESS 0.005 MILLIMETERS MINIMUM.",
            "0.5 MILLIMETERS",
            "FILM 1/2 INCHES",
            "TIGHTEN SCREWS TO 25 POUND-INCHES.",
            "2 INCHES PIPE",
            "FOR INCHES PIPE",
            "FOR INCHES UNC-2A",
            "FINISH 125 MICRO-INCHES",
            "AREA 4 SQUARE INCHES",
            // The unit of the general tolerance is a sign, and no name (unit_signs.rs).
            "TOLERANCES ±0.005 INCHES",
        ] {
            assert_eq!(named(text), [], "{text}");
        }
        for text in [
            "INCHES",
            "INCHES UNLESS OTHERWISE SPECIFIED",
            "INCHES UNITS",
            "1. INCHES",
            "NOTES: 1. INCHES UNLESS NOTED",
            "ASME Y14.5-2009 INCHES",
            "ASME Y14.5 - 2009 INCHES",
            "ANSI Y14.5M 1982 INCHES",
            "VALUES - INCHES",
            "VALUES-INCHES",
        ] {
            assert_eq!(named(text), [Unit::Inch], "{text}");
        }
        for text in [
            "MILLIMETERS UNLESS OTHERWISE NOTED",
            "2. MILLIMETERS, UNLESS NOTED",
            "ISO 2768 MILLIMETERS",
        ] {
            assert_eq!(named(text), [Unit::Mm], "{text}");
        }
        assert_eq!(named("DIMENSIONS ±0.1 MILLIMETERS"), [Unit::Mm]);
        // Said twice, once for an amount.
        assert_eq!(named("PIPE 2 INCHES, VALUES INCHES"), [Unit::Inch]);
    }

    /// #46: only what is said of the whole sheet is sure beside a word for the other unit.
    #[test]
    fn the_unit_of_one_thing_is_not_said_of_the_sheet() {
        let is = |text: &str| {
            let words = ["MILLIMETERS", "INCHES", "MM", "INCH", "IN"];
            let ends = words.iter().filter_map(|w| Some((text.rfind(w)?, w)));
            let (at, word) = ends.max_by_key(|(at, w)| (*at, w.len())).unwrap();
            is_of_sheet(text, (at, at + word.len()), word.len() > 4)
        };
        for text in [
            "ALL DIMENSIONS IN MM",
            "ALL MM",
            "ALL SIZES IN MM",
            "DIMENSIONS ARE IN MM",
            "DIMENSIONS AND TOLERANCES ARE IN MM",
            "2. ALL DIMENSIONS IN MM.",
            "2) DIMENSIONS IN MM",
            "PIPE TO BS 10. DIMENSIONS IN MM",
            "UNLESS OTHERWISE SPECIFIED: DIMENSIONS ARE IN MILLIMETERS",
            "ALL DIMS IN MM UNLESS OTHERWISE STATED",
            "UNITS: MM",
            "UNITS: MM | 2026",
            "DIM. (IN)",
            "SHEET 7 | 单位 MM | 2026",
            "MILLIMETERS UNLESS NOTED",
            "1. INCHES, BREAK EDGES",
            "INCHES",
        ] {
            assert!(is(text), "{text}");
        }
        for text in [
            "SCREW SIZES IN MM",
            "SIZES IN MM",
            "PIPE SIZES: IN",
            "ALL PIPE SIZES ARE IN INCHES",
            "THREAD DIMENSIONS IN MM",
            "DIMENSIONS OF SCREWS IN MM",
            "DIMENSIONS IN MM FOR SCREWS",
            "DIMENSIONS AS SHOWN, FILM THICKNESS IN MM",
            "TOLERANCES IN MILLIMETERS",
            "ARE MILLIMETERS.",
            "FILM THICKNESS UNLESS NOTED IN MM",
            "BALANCE TO 5 GRAM-MILLIMETERS",
            "DRILL Ø5 MILLIMETERS",
            "Ø5 MILLIMETERS",
            "PLATING 0.005 MILLIMETERS",
            "INCHES PIPE",
            "MM DRILL",
        ] {
            assert!(!is(text), "{text}");
        }
    }

    #[test]
    fn a_line_that_ends_in_in_can_speak_of_one_thing() {
        let is = |lines: &[&str]| {
            let texts: Vec<String> = lines.iter().map(|t| upper(t)).collect();
            is_cut_at_a_thing(&texts)
        };
        for text in [
            "3. SCREW SIZES ARE IN",
            "FILM THICKNESS IN:",
            "SIZES ARE IN",
            "THREADS M5 IN",
        ] {
            assert!(is(&["INCHES", text]), "{text}");
            assert!(!is(&["ALL DIMENSIONS ARE IN", text]), "{text}");
        }
        for text in [
            "3. DIMENSIONS ARE IN",
            "IN",
            "CUT TO 2.5 IN",
            "Ø2.5 IN",
            "TIGHTEN TO 25 LB IN",
            "SCREW SIZES IN MM",
        ] {
            assert!(!is(&[text]), "{text}");
        }
    }

    #[test]
    fn a_unit_that_begins_its_text_can_end_a_note_of_the_line_above() {
        let is = |text: &str| {
            let at = text.find("INCHES").unwrap();
            can_carry_on(text, (at, at + 6))
        };
        for text in ["INCHES", "(INCHES)", ": INCHES.", "INCHES, THEN POLISH"] {
            assert!(is(text), "{text}");
        }
        for text in ["INCHES UNLESS NOTED", "INCHES, UNLESS NOTED", "1. INCHES"] {
            assert!(!is(text), "{text}");
        }
    }

    #[test]
    fn a_line_of_the_sheet_ends_where_its_unit_is_due() {
        let is = |text: &str| is_unit_due(&[upper(text)]);
        for text in [
            "3. DIMENSIONS ARE IN",
            "ALL DIMENSIONS IN:",
            "UNITS:",
            "UNIT =",
            "DIMENSIONS (",
            "DIM.:",
            "单位：",
            "Einheit:",
        ] {
            assert!(is(text), "{text}");
        }
        for text in [
            "SCREW SIZES ARE IN",
            "PLATING THICKNESS 0.005",
            "SIZES:",
            "THREAD DIMENSIONS:",
            "UNIT",
            "DRAWING:",
            "NOTES:",
            "CUT TO 2.5 IN",
            "DIMENSIONS ARE IN MM",
        ] {
            assert!(!is(text), "{text}");
        }
    }

    #[test]
    fn a_word_that_begins_as_a_thread_does_is_none() {
        for text in [
            "1/4-20 UNC",
            "UNCX.75",
            "UNF-2A",
            "UNEF2B",
            "8 UN",
            "NPTF",
            "BSPP",
        ] {
            assert!(is_bought(text), "{text}");
        }
        for text in ["UNLESS", "UNITS", "UNDER", "UNTOLERANCED", "UNKNOWN"] {
            assert!(!is_bought(text), "{text}");
        }
    }
}
