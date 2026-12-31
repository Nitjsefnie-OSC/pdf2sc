//! Other ways to write the note of a thread, put into the usual one (#372): UNC2B is UNC-2B, (H3 TAP) names the tap that cuts it, and
//! THRU (x2) is THRU (2X).
//! The parameter keeps the note as the drawing has it, so the limit number stands in its comment.
//! Provenance: original code; the series and the classes 1 to 3, A outside and B inside:
//! https://en.wikipedia.org/wiki/Unified_Thread_Standard.

use super::counts::is_count;

/// The letters of a series that a class can stand right behind.
const SERIES: [&str; 7] = ["UNC", "UNF", "UNEF", "UNS", "UN", "NC", "NF"];

/// `2B`: a class of the inch threads that exists.
pub fn is_inch_class(word: &str) -> bool {
    matches!(word, "1A" | "2A" | "3A" | "1B" | "2B" | "3B")
}

/// `UNC2B` as its two words. Only the class of a hole: `UNC2A` is a screw, and stays a word that asks.
fn parted(word: &str) -> Option<[&str; 2]> {
    let at = word.find(|c: char| c.is_ascii_digit())?;
    let (series, class) = word.split_at(at);
    let is_series = SERIES.contains(&series.to_uppercase().as_str());
    let up = class.to_uppercase();
    (is_series && is_inch_class(&up) && up.ends_with('B')).then_some([series, class])
}

/// `H3 TAP`: the limit number of a tap. It changes no shape.
fn is_limit(inside: &str) -> bool {
    let up = inside.trim().to_uppercase();
    let number = up.strip_prefix('H').and_then(|n| n.strip_suffix(" TAP"));
    number.is_some_and(|n| (1..=2).contains(&n.len()) && n.chars().all(|c| c.is_ascii_digit()))
}

/// `THRU (x2)` as `THRU (2X)`: how many, in brackets at the end. `M12 (x2)` and `M12 TAP (x2)` can be its pitch: so only behind a word
/// that no pitch follows, or when the pitch stands there already. As in reader/src/sizes/other_words.rs.
pub fn count_first(note: &str) -> String {
    let turned = || {
        let (before, inside) = note.trim_end().strip_suffix(')')?.rsplit_once('(')?;
        let count = inside
            .trim()
            .strip_prefix(['X', 'x', '\u{d7}'])?
            .trim_start();
        let before = before.trim_end();
        let last = before.split_whitespace().last()?.trim_end_matches('.');
        let last = last.to_uppercase();
        let ends = ["THRU", "THROUGH", "ALL", "DEEP", "DP", "HOLE", "HOLES"];
        let sure = ends.contains(&last.as_str()) || has_pitch(before);
        (sure && is_count(count)).then(|| format!("{before} ({count}X)"))
    };
    turned().unwrap_or_else(|| note.into())
}

/// `6x1`, `4-20`, `8 X 1.25`: a number, a sign and the next number.
fn has_pitch(text: &str) -> bool {
    let signs = text.match_indices(['-', 'X', 'x', '\u{d7}']);
    let digit = |c: char| c.is_ascii_digit();
    let is = |(i, sign): (usize, &str)| {
        let before = text[..i].trim_end().trim_end_matches('"');
        before.ends_with(digit) && text[i + sign.len()..].trim_start().starts_with(digit)
    };
    signs.into_iter().any(is)
}

/// The note without what changes no shape, and with a class that stands alone.
pub fn usual(note: &str) -> String {
    let out = count_first(&without_limit(note));
    let one = |word: &str| parted(word).map_or(word.to_string(), |two| two.join(" "));
    out.split(' ').map(one).collect::<Vec<_>>().join(" ")
}

/// The note without the limit number of its tap.
pub fn without_limit(note: &str) -> String {
    let mut out = String::new();
    let mut rest = note;
    while let Some((before, more)) = rest.split_once('(') {
        out += before;
        match more.split_once(')') {
            Some((inside, behind)) if is_limit(inside) => rest = behind,
            _ => {
                out.push('(');
                rest = more;
            }
        }
    }
    out + rest
}

#[cfg(test)]
mod tests {
    use super::super::counts::counts;
    use super::super::threads::{Thread, thread};
    use super::usual;
    use crate::file::Unit;

    #[test]
    fn only_what_is_known_is_put_into_the_usual_way() {
        for (note, same) in [
            ("1/4-20 UNC2B THRU", "1/4-20 UNC 2B THRU"),
            ("M6 (H3 TAP) THRU", "M6  THRU"),
            ("1/4-20 UNC9B (H3 PIN)", "1/4-20 UNC9B (H3 PIN)"),
            ("M6 (THRU) (H12 TAP)", "M6 (THRU) "),
            ("M6 (", "M6 ("),
            ("M6 tap thru (x2)", "M6 tap thru (2X)"),
            ("M6x1 (\u{d7}2)", "M6x1 (2X)"),
            ("1/4-20 (H3 TAP) (x2)", "1/4-20 (2X)"),
            // It can be the pitch, or it is not all in brackets at the end.
            ("M12 (x2)", "M12 (x2)"),
            ("M12 TAP (x2)", "M12 TAP (x2)"),
            ("M12 THRU (x1.5)", "M12 THRU (x1.5)"),
            ("M6 THRU (x2) B", "M6 THRU (x2) B"),
        ] {
            assert_eq!(usual(note), same);
        }
    }

    #[test]
    fn the_same_thread_comes_out() {
        let same = thread("1/4-20 UNC-2B THRU", Unit::Inch);
        assert!(matches!(same, Thread::Hole(_)));
        for note in [
            "1/4-20 THRU",
            "1/4-20 UNC2B THRU",
            "1/4-20 UNC-2B (H3 TAP) THRU",
            "1/4-20 Tapped Hole THRU",
        ] {
            assert_eq!(thread(note, Unit::Inch), same, "{note}");
        }
        // How many, before or behind it, and TAP and THRU in either order.
        let same = thread("2X M6X1 THRU", Unit::Mm);
        assert!(matches!(&same, Thread::Hole(tap) if tap.through));
        for note in [
            "TAP THRU M6 (2 places)",
            "M6 tap thru (x2)",
            "M6X1 THRU (x2)",
        ] {
            assert_eq!(thread(note, Unit::Mm), same, "{note}");
            assert_eq!(counts(note), [2], "{note}");
        }
        // The class of a screw glued on, one that does not exist, glued or not, and another word in brackets.
        for note in [
            "1/4-20 UNC2A",
            "1/4-20 UNC9B THRU",
            "1/4-20 UNC-9B THRU",
            "M6 (H3 PIN)",
            // A blind hole, and nobody says how deep. With a depth it is a question too.
            "M6 BOTTOM TAP",
            "BOTTOM TAP M6",
            "M6 BOTTOM TAP 12 DEEP",
        ] {
            let its = thread(note, Unit::Inch);
            assert!(matches!(its, Thread::Open(..)), "{note}: {its:?}");
        }
    }
}
