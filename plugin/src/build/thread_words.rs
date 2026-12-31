//! Other ways to write the note of a thread, put into the usual one (#372): UNC2B is UNC-2B, and (H3 TAP) names the tap that cuts it.
//! The parameter keeps the note as the drawing has it, so the limit number stands in its comment.
//! Provenance: original code; the series and the classes 1 to 3, A outside and B inside:
//! https://en.wikipedia.org/wiki/Unified_Thread_Standard.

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

/// The note without what changes no shape, and with a class that stands alone.
pub fn usual(note: &str) -> String {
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
    out += rest;
    let one = |word: &str| parted(word).map_or(word.to_string(), |two| two.join(" "));
    out.split(' ').map(one).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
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
        // The class of a screw glued on, one that does not exist, glued or not, and another word in brackets.
        for note in [
            "1/4-20 UNC2A",
            "1/4-20 UNC9B THRU",
            "1/4-20 UNC-9B THRU",
            "M6 (H3 PIN)",
        ] {
            let its = thread(note, Unit::Inch);
            assert!(matches!(its, Thread::Open(..)), "{note}: {its:?}");
        }
    }
}
