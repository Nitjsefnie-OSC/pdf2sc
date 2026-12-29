//! Whether a text of a drawing speaks of how deep a hole is, also when nobody can read its number: `BORE DEPTH .50`, `C'BORE`,
//! `BLIND`, `NOT THRU`, `12 TIEF`. One text too many costs a question, and one too few a wrong part.
//! Provenance: original code; the signs ↧ ⌴ ⌵ are those of ASME Y14.5 in Unicode.

const SIGNS: [char; 3] = ['\u{21a7}', '\u{2334}', '\u{2335}'];
/// How words about a depth or a step begin, without the signs in them.
const BEGIN: [&str; 10] = [
    "DEPTH", "BLIND", "CBORE", "COUNTERB", "COUNTERS", "SPOTFACE", "CSK", "CTSK", "CSINK", "TIEFE",
];
/// These say it only beside a number, or alone: a DEEP GROOVE BEARING is no depth.
const BESIDE: [&str; 3] = ["DEEP", "DP", "TIEF"];

/// Whether it says of a hole that it does not go through: `NOT THRU`, `DO NOT DRILL THRU`. A comma or a full stop ends what NOT
/// is about.
pub fn says_not_through(text: &str) -> bool {
    let upper = text.to_uppercase();
    upper.split([',', ';', '.', '\n']).any(|part| {
        let words = part.split(|c: char| !c.is_alphabetic());
        let mut behind = words.skip_while(|w| *w != "NOT");
        behind.any(|w| ["THRU", "THROUGH"].contains(&w))
    })
}

pub fn speaks_of_a_depth(text: &str) -> bool {
    let upper = text.to_uppercase();
    let bare: String = upper
        .chars()
        .filter(|c| !matches!(c, '\'' | '\u{2019}' | '-' | '.'))
        .collect();
    let bare = bare
        .replace("C BORE", "CBORE")
        .replace("C/BORE", "CBORE")
        .replace("SPOT FACE", "SPOTFACE");
    // A number can touch its word: 12DEEP.
    let words: Vec<&str> = bare
        .split(|c: char| !c.is_alphabetic())
        .filter(|w| !w.is_empty())
        .collect();
    let beside = |w: &&str| {
        BESIDE.contains(w) && (words.len() == 1 || bare.contains(|c: char| c.is_ascii_digit()))
    };
    let begins = |w: &&str| BEGIN.iter().any(|b| w.starts_with(b));
    upper.contains(SIGNS) || words.iter().any(|w| begins(w) || beside(w)) || says_not_through(text)
}

#[cfg(test)]
mod tests {
    use super::speaks_of_a_depth;

    #[test]
    fn a_depth_is_heard_in_any_way_of_writing_it() {
        for text in [
            "BORE DEPTH .50",
            "depth to suit",
            "12 DEEP",
            "12DEEP",
            "DEEP",
            ".25 DP.",
            "BLIND HOLE",
            "C'BORE FOR M6",
            "C-BORE",
            "c bore",
            "C/BORE \u{d8}11",
            "CTSK",
            "NOT THRU",
            "HOLE NOT THROUGH",
            "DO NOT DRILL THRU",
            "COUNTERBORED",
            "SPOT FACE",
            "82\u{b0} CSK",
            "COUNTERSUNK",
            "\u{21a7} 5",
            "\u{2334}\u{d8}11",
            "12 TIEF",
        ] {
            assert!(speaks_of_a_depth(text), "{text}");
        }
        for text in [
            "DEEP GROOVE BEARING",
            "ALL HOLES THROUGH",
            "THRU, NOT REAMED",
            "NOT REAMED, THRU",
            "DO NOT SCALE. ALL HOLES THRU",
            "BREAK SHARP EDGES 0.5",
            "INDEPENDENT 12",
            "DEEPLY 3",
            "",
        ] {
            assert!(!speaks_of_a_depth(text), "{text}");
        }
    }
}
