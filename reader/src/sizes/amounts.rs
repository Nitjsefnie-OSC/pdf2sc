//! Where a unit belongs to an amount or to a thing that is bought, and not to the drawing: 0.005 MILLIMETERS, 1/2" PIPE.
//! Provenance: `is_bought` is from the port of `web/page/read-unit.js`, of this repository; the rest is original code (#46).

use super::pattern::patterns;

patterns! {
    /// A number before the unit that is no amount: the one of a note, 1. INCHES, and the one or the year of a standard,
    /// ASME Y14.5 - 2009 INCHES.
    NO_AMOUNT = new(r"(?:^|\bNOTES?[:.]? ?)\d{{1,2}}\. ?$|\b(?:ASME|ANSI|ISO|DIN|ASTM|BS|EN|JIS|MIL)\b(?: ?[-:]| ?[A-Z]*\d[\dA-Z.-]*)* \d{{4}}(?:-\d+)?[.,]? ?$");
    /// 25 POUND-INCHES is a torque, 4 SQUARE INCHES an area.
    MEASURE = new(r"\b(?:MICRO|POUNDS?|LBF?S?|OUNCES?|OZF?|NEWTONS?|KGF|SQUARE|SQ|CUBIC|CU)\.?[ -]{{0,3}}$");
}

/// Is the unit in `text[from..to]` the one of an amount or of a thing that is bought: 0.005 MILLIMETERS, POUND-INCHES, INCHES PIPE?
pub fn is_of_amount(text: &str, (from, to): (usize, usize)) -> bool {
    let before = &text[..from];
    let number = before.split(' ').rfind(|w| !w.is_empty());
    let is_number = number.is_some_and(|w| {
        w.contains(|c: char| c.is_ascii_digit())
            && w.chars()
                .all(|c| c.is_ascii_digit() || "±+-.,/⁄(".contains(c))
    });
    let is_amount = is_number && !NO_AMOUNT.is(before);
    let behind = text[to..].strip_prefix(' ').unwrap_or_default();
    is_amount || MEASURE.is(before) || behind.split(' ').next().is_some_and(is_bought)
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
    use super::is_bought;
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
