//! The signs, words and numbers of a note, one after the other, and a number with all that belongs to it: `3/8`, `1 3/8` and
//! `1-3/8` are one number, `H7` and `2B` are one class of a fit or a thread.
//! Provenance: original code. That a dash may stand between a whole number and its fraction is how `plugin/src/number.rs` of
//! this repository reads it. Which letters are a class is our own choice, and a careful one: any other short word is a doubt.

use pdf2sc_sheet::Unit;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Token {
    Number(f64),
    Word(String),
    Sign(char),
    /// A dash with a digit on each side and no blank: `1-1/2`, `10-32`.
    Hyphen,
    /// A class of a fit or of a thread: `H7`, `6H`, `2B`.
    Class,
}

/// A number as it stands there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Figure {
    pub value: f64,
    /// By its own sign.
    pub unit: Option<Unit>,
    pub fraction: bool,
    /// It can mean two things: `1 - 1/2` with blanks can be one number or two.
    pub unclear: bool,
    /// What stands behind it.
    pub next: usize,
}

/// The letters of the fits that a hole or a shaft is made to. R, M and X are not among them: they are a radius, a thread and a
/// cross on a drawing; and C and D only from 8 on, because C2 is a chamfer on some sheets and D5 can be a depth.
const FITS: [&str; 13] = [
    "C", "D", "E", "F", "G", "H", "J", "JS", "K", "N", "P", "S", "U",
];

fn is_dash(c: char) -> bool {
    matches!(c, '-' | '\u{2010}'..='\u{2013}' | '\u{2212}')
}

/// How many letters from `i` on are a class, or 0.
fn class(letters: &[char], i: usize) -> usize {
    let at = |i: usize| letters.get(i).copied().unwrap_or(' ');
    let ends = |i: usize| !at(i).is_alphanumeric() && !(at(i) == '.' && at(i + 1).is_ascii_digit());
    // 2B, 6H, 4H5H
    let thread = |i: usize| at(i).is_ascii_digit() && matches!(at(i + 1), 'A' | 'B' | 'E'..='H');
    if thread(i) {
        let long = if thread(i + 2) { 4 } else { 2 };
        return if ends(i + long) { long } else { 0 };
    }
    let run = |from: usize, is: fn(&char) -> bool| {
        letters[from.min(letters.len())..]
            .iter()
            .take_while(|c| is(c))
            .count()
    };
    let word = run(i, |c| c.is_alphabetic());
    let digits = run(i + word, char::is_ascii_digit);
    if word == 0 || word > 2 || digits == 0 || digits > 2 || !ends(i + word + digits) {
        return 0;
    }
    let name: String = letters[i..i + word].iter().collect();
    let grade: String = letters[i + word..i + word + digits].iter().collect();
    let least = if matches!(name.as_str(), "C" | "D") {
        8
    } else {
        5
    };
    let is = grade.parse().is_ok_and(|g: u8| (least..=13).contains(&g));
    if FITS.contains(&name.as_str()) && is {
        word + digits
    } else {
        0
    }
}

pub(crate) fn tokens(text: &str) -> Vec<Token> {
    let letters: Vec<char> = text.to_uppercase().chars().collect();
    let at = |i: usize| letters.get(i).copied().unwrap_or(' ');
    let begins = |i: usize| {
        at(i).is_ascii_digit() || matches!(at(i), '.' | ',') && at(i + 1).is_ascii_digit()
    };
    let (mut out, mut i) = (Vec::new(), 0);
    while i < letters.len() {
        let c = letters[i];
        let long = class(&letters, i);
        if long > 0 {
            out.push(Token::Class);
            i += long;
        } else if begins(i) {
            let from = i;
            while at(i).is_ascii_digit() || matches!(at(i), '.' | ',') {
                i += 1;
            }
            let said: String = letters[from..i]
                .iter()
                .map(|c| if *c == ',' { '.' } else { *c })
                .collect();
            match said.trim_end_matches('.').parse() {
                Ok(n) => out.push(Token::Number(n)),
                Err(_) => out.push(Token::Word(said)),
            }
        } else if matches!(c, 'Ø' | '⌀') {
            // The sign of a diameter is a letter of some alphabets, and a sign here.
            out.push(Token::Sign('Ø'));
            i += 1;
        } else if c.is_alphabetic() {
            let from = i;
            // C'BORE, C/BORE, C-BORE, S/FACE: one letter, a mark and the rest of the word.
            let short =
                |i: usize| i == from + 1 && matches!(c, 'C' | 'S') && at(i + 1).is_alphabetic();
            while at(i).is_alphabetic() && at(i) != 'Ø'
                || at(i) == '\''
                || short(i) && (at(i) == '/' || is_dash(at(i)))
                // A point before a digit begins a number: `X.25 DEEP`.
                || at(i) == '.' && !at(i + 1).is_ascii_digit()
            {
                i += 1;
            }
            let word = letters[from..i].iter().filter(|c| c.is_alphabetic());
            out.push(Token::Word(word.collect()));
        } else if is_dash(c) {
            let tight = i > 0 && at(i - 1).is_ascii_digit() && begins(i + 1);
            out.push(if tight {
                Token::Hyphen
            } else {
                Token::Sign('-')
            });
            i += 1;
        } else {
            if !c.is_whitespace() {
                out.push(Token::Sign(if c == '⁄' { '/' } else { c }));
            }
            i += 1;
        }
    }
    out
}

pub(crate) fn number(all: &[Token], i: usize) -> Option<f64> {
    match all.get(i) {
        Some(Token::Number(n)) => Some(*n),
        _ => None,
    }
}

pub(crate) fn word(all: &[Token], i: usize) -> Option<&str> {
    match all.get(i) {
        Some(Token::Word(w)) => Some(w),
        _ => None,
    }
}

/// `3/8` at `i`: the two numbers of a fraction of an inch.
fn fraction(all: &[Token], i: usize) -> Option<(f64, f64)> {
    let (top, low) = (number(all, i)?, number(all, i + 2)?);
    let inch = [2.0, 4.0, 8.0, 16.0, 32.0, 64.0, 128.0].contains(&low);
    (all.get(i + 1) == Some(&Token::Sign('/')) && inch && top.fract() == 0.0).then_some((top, low))
}

/// The number at `i` with its fraction and the sign of its unit.
pub(crate) fn figure(all: &[Token], i: usize) -> Option<Figure> {
    let first = number(all, i)?;
    // Behind a whole number only a true fraction belongs to it.
    let behind = |i: usize| {
        let (top, low) = fraction(all, i)?;
        (first.fract() == 0.0 && top < low).then_some(first + top / low)
    };
    let dash = all.get(i + 1) == Some(&Token::Hyphen);
    let apart = all.get(i + 1) == Some(&Token::Sign('-'));
    let (value, at, unclear) = if let Some((top, low)) = fraction(all, i) {
        (top / low, i + 3, false)
    } else if let Some(n) = behind(i + 1) {
        (n, i + 4, false)
    } else if let (Some(n), true) = (behind(i + 2), dash || apart) {
        (n, i + 5, apart)
    } else {
        (first, i + 1, false)
    };
    let (unit, next) = match (all.get(at), word(all, at)) {
        (Some(Token::Sign('"' | '”' | '″')), _) | (_, Some("IN" | "INCH")) => {
            (Some(Unit::Inch), at + 1)
        }
        (_, Some("MM")) => (Some(Unit::Mm), at + 1),
        _ => (None, at),
    };
    Some(Figure {
        value,
        unit,
        fraction: at > i + 1,
        unclear,
        next,
    })
}

/// Is the first number of this text written as a fraction?
pub(crate) fn is_fraction(text: &str) -> bool {
    let all = tokens(text);
    // The number before a cross is a count: `4X 3/8`.
    let counts = |i: usize| {
        matches!(all.get(i + 1), Some(Token::Sign('×'))) || word(&all, i + 1) == Some("X")
    };
    (0..all.len())
        .filter(|i| !counts(*i))
        .find_map(|i| figure(&all, i))
        .is_some_and(|f| f.fraction)
}
