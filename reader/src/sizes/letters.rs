//! The letters of a text made one kind: signs that different programs write in different ways.
//! Provenance: port of `tidy` and `strange` in `web/page/read-words.js`, of this repository.

/// The different letters for one sign become one, and spaces single.
pub fn tidy(text: &str) -> String {
    let one = |c: char| match c {
        '\u{2018}' | '\u{2019}' | '\u{2032}' => '\'',
        '\u{201c}' | '\u{201d}' | '\u{2033}' => '"',
        '\u{2300}' | '\u{2205}' | '\u{f8}' | '\u{3a6}' | '\u{3c6}' | '\u{278}' => 'Ø',
        '\u{2010}'..='\u{2013}' | '\u{2212}' => '-',
        '\u{ba}' => '°',
        c => c,
    };
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut out: String = words.join(" ").chars().map(one).collect();
    let signs = [
        ("''", "\""),
        ("+ / - ", "±"),
        ("+ / -", "±"),
        ("+/- ", "±"),
        ("+/-", "±"),
        ("%%c", "Ø"),
        ("%%C", "Ø"),
        ("%%d", "°"),
        ("%%D", "°"),
        ("%%p", "±"),
        ("%%P", "±"),
    ];
    for (from, to) in signs {
        out = out.replace(from, to);
    }
    out.trim().to_string()
}

/// Letter by letter, so that each one keeps its place.
pub fn upper(text: &str) -> String {
    let one = |c: char| {
        let mut up = c.to_uppercase();
        match (up.next(), up.next()) {
            (Some(u), None) => u,
            _ => c,
        }
    };
    text.chars().map(one).collect()
}

/// A letter that no person can read here.
pub fn strange(text: &str) -> bool {
    text.chars().any(
        |c| matches!(c, '\u{e000}'..='\u{f8ff}' | '\u{fffd}' | '\0'..='\u{8}' | '\u{e}'..='\u{1f}'),
    )
}
