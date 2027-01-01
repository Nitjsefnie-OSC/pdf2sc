//! Whether a text of a drawing says how far apart two places are, or where one is, though no line says which: such a number can be about
//! any place that would follow from something else (#383).
//! Provenance: original code.

/// What a distance is measured from.
const PLACES: [&str; 16] = [
    "CENT", "CTR", "CL", "MIDDLE", "MIDPOINT", "LINE", "EDGE", "END", "SIDE", "FACE", "HOLE",
    "DATUM", "LEFT", "RIGHT", "TOP", "BOTTOM",
];
/// Such a number says how many there are.
const MANY: [&str; 10] = [
    "HOLE", "HOLES", "PLACES", "PLCS", "PL", "X", "TIMES", "SLOTS", "OFF", "REQD",
];

/// Whether a text says with a number how far apart two places are, or where one is: `HOLES 62 APART`, `62 CTRS`, `31 FROM CENTER
/// LINE`, `X = 14.9`. One text too many costs a question, and one too few a wrong part.
pub fn speaks_of_a_distance(text: &str) -> bool {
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
        "APART" | "SPACED" | "SPACING" | "OFFSET" | "CTRS" | "CRS" | "C/C" | "C-C" => true,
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
        ] {
            assert!(speaks_of_a_distance(text), "{text}");
        }
        for text in [
            "6 HOLES EQUALLY SPACED",
            "MAKE FROM 8 MM PLATE",
            "HOLES EVENLY SPACED",
            "M6 X 1",
            "2 X 45",
            "SCALE 1:1",
            "ALL HOLES CENTERED",
            "SHEET 1 OF 2",
        ] {
            assert!(!speaks_of_a_distance(text), "{text}");
        }
    }
}
