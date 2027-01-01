//! Whether a text of a drawing can say how far apart two places are, or where one is, though no line says which: such a number can be
//! about any place that would follow from something else (#383). The rule is turned round: each note with a number can, unless it is
//! surely about something else (other_notes.rs). So a word in another language, or one that is misspelled, costs a question and never
//! a wrong part.
//! Provenance: original code.

use super::other_notes::is_about_something_else;

/// Whether this text can say how far apart two places are, or where one is.
pub fn speaks_of_a_distance(text: &str) -> bool {
    text.contains(|c: char| c.is_numeric())
        && (names_a_distance(text) || !is_about_something_else(text))
}

/// What a distance is measured from.
const PLACES: [&str; 16] = [
    "CENT", "CTR", "CL", "MIDDLE", "MIDPOINT", "LINE", "EDGE", "END", "SIDE", "FACE", "HOLE",
    "DATUM", "LEFT", "RIGHT", "TOP", "BOTTOM",
];
/// Such a number says how many there are.
const MANY: [&str; 10] = [
    "HOLE", "HOLES", "PLACES", "PLCS", "PL", "X", "TIMES", "SLOTS", "OFF", "REQD",
];

/// Whether its own words say so: `HOLES 62 APART`, `62 CTRS`, `31 FROM CENTER LINE`, `X = 14.9`. Then it does, whatever else it has.
pub fn names_a_distance(text: &str) -> bool {
    let upper = text.to_uppercase();
    // C/L and C/C stay one word, and a number can touch its word: 62CTRS.
    let (mut words, mut word) = (Vec::<String>::new(), String::new());
    for c in upper.replace("C/L", "CL").replace("C TO C", "C/C").chars() {
        let number = c.is_ascii_digit() || c == '.' && !word.contains(char::is_alphabetic);
        let last = word.chars().last();
        let was = last.is_some_and(|l| l.is_ascii_digit() || l == '.');
        let parts = c.is_whitespace() || ",;:()[]=\"".contains(c);
        if parts || last.is_some() && was != number {
            words.push(std::mem::take(&mut word));
        }
        if !parts {
            word.push(c);
        }
    }
    words.push(word);
    let words: Vec<&str> = words.iter().map(|w| w.trim_matches('.')).collect();
    let words: Vec<&str> = words.into_iter().filter(|w| !w.is_empty()).collect();
    let digit = |w: &str| w.starts_with(|c: char| c.is_ascii_digit());
    let number = |i: usize| words.get(i).is_some_and(|w| digit(w));
    let far = |i: usize| number(i) && !words.get(i + 1).is_some_and(|w| MANY.contains(w));
    if !(0..words.len()).any(far) {
        return false;
    }
    let says = |(i, w): (usize, &&str)| match *w {
        "APART" | "SPACED" | "SPACING" | "OFFSET" | "CTRS" | "C/C" | "C-C" => true,
        // 1018 CRS is a steel, rolled cold.
        "CRS" => !i
            .checked_sub(1)
            .is_some_and(|b| words[b].len() == 4 && words[b].starts_with('1')),
        "CENTERS" | "CENTRES" => i > 0,
        "FROM" => words[i..]
            .iter()
            .any(|w| PLACES.iter().any(|p| w.starts_with(p))),
        _ => w.contains("ABSTAND"),
    };
    // X beside a number is often a count or the sign between two sizes: only with the sign for equal or with Y it is a place.
    let at = |axis: &str| (0..words.len()).any(|i| words[i] == axis && number(i + 1));
    let close: String = upper.chars().filter(|c| !c.is_whitespace()).collect();
    let equal = ["X=", "Y=", "Z="].iter().any(|a| close.contains(a));
    words.iter().enumerate().any(says) || equal || at("X") && at("Y")
}

#[cfg(test)]
mod tests {
    use super::speaks_of_a_distance;

    #[test]
    fn a_distance_is_heard_in_any_way_of_writing_it() {
        for text in [
            "HOLES 62.14 APART",
            "2 HOLES ON 62.14 CENTERS",
            "62CTRS",
            "31.07 C TO C",
            "LEFT HOLE 31.07 FROM CENTER LINE",
            "1.128 from C/L",
            "HOLE A AT X = 14.93",
            "A: X14.93 Y12",
            "SPACED 31.07",
            "LOCHABSTAND 62",
            "HOLES 62.14 CENTER TO CENTER",
            "62.14 CTR TO CTR",
            "HOLES 62.14 O.C.",
            "HOLE PITCH 62.14",
            "TOLERANCE ON HOLE PITCH 62.14 \u{b1}0.1",
            "HOLE DISTANCE 62.14",
            "HOLE CENTRE DISTANCE 62.14",
            "62.14 BETWEEN HOLES",
            "3. HOLE PITCH 2.443",
            "DRILL 8, 62.14 C TO C",
            "62.14",
            "2 X 45",
        ] {
            assert!(speaks_of_a_distance(text), "{text}");
        }
        for text in [
            "6 HOLES EQUALLY SPACED",
            "MAKE FROM 8 MM PLATE",
            "HOLES EVENLY SPACED",
            "M6 X 1",
            "2 X 45\u{b0}",
            "1018 CRS",
            "SCALE 1:1",
            "ALL HOLES CENTERED",
            "SHEET 1 OF 2",
        ] {
            assert!(!speaks_of_a_distance(text), "{text}");
        }
    }

    /// No list has these words.
    #[test]
    fn a_distance_in_another_language_is_heard() {
        for text in [
            "LOCHMITTENMASS 62,14",
            "ACHSMASS 62",
            "ENTRAXE 62.14",
            "INTERASSE 62,14",
            "HARTAFSTAND 62",
            "DISTANCIA ENTRE AGUJEROS 62.14",
            "ROZTE\u{10c} 62",
            "\u{5b54}\u{8ddd} 62.14",
        ] {
            assert!(speaks_of_a_distance(text), "{text}");
        }
    }

    #[test]
    fn a_misspelled_distance_is_heard() {
        for text in [
            "HOLES 62.14 APRAT",
            "HOLES 62.14 CENTRE TO CENTE",
            "HOLE PICTH 62.14",
            "HOLE DISTANSE 62.14",
            "62.14 BETWEN HOLES",
            "4 HOLES 62.14 SPACNG",
        ] {
            assert!(speaks_of_a_distance(text), "{text}");
        }
    }
}
