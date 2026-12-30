//! Reads a note at a hole row by row. A word, a sign or a number that is not known is said, never passed over: the feature
//! gets a doubt. Provenance: original code. The rows of one note are one hole: rule 171 of docs/standards/RULES.md; the count is
//! its rule 62, square brackets its rule 78, `DO NOT BREAK THRU` its rule 79.

use crate::tokens::{Figure, Token, figure, number, tokens, word};
use crate::words::{Mouth, Row, inch_thread, is_series, metric};

/// Words that count, place or limit, and say nothing about the shape of the hole.
const QUIET: [&str; 34] = [
    "X", "PLCS", "PLACES", "PL", "PLC", "HOLES", "HOLE", "TYP", "EQ", "SP", "EQUALLY", "SPACED",
    "ON", "ALL", "REF", "NEAR", "RH", "DIA", "D", "R", "RAD", "MM", "IN", "INCH", "DRILL", "REAM",
    "BORE", "DRILLED", "REAMED", "BORED", "ARE", "TO", "BE", "GO",
];
/// Behind a number they say how often.
const COUNTS: [&str; 7] = ["PLCS", "PLACES", "PL", "PLC", "HOLES", "HOLE", "EQ"];
/// Signs that divide or belong to a number. Any other sign that is not read below is not known.
const PLAIN: [char; 15] = [
    '(', ')', '[', ']', ',', ';', ':', '.', '-', '×', '#', '"', '”', '″', '°',
];

/// A number that no sign and no word before it took. Gives what stands behind all that belongs to it. The first one of a row that
/// stands by itself is a size, which the reading has as its value: the row keeps that it was there.
fn loose(all: &[Token], i: usize, said: Figure, row: &mut Row) -> usize {
    let next = said.next;
    if all.get(next) == Some(&Token::Sign('°')) {
        row.unknown |= row.angle.is_some_and(|a| a != said.value);
        row.angle = Some(said.value);
        return next + 1;
    }
    if matches!(word(all, next), Some("DEEP" | "DP" | "DEPTH")) {
        row.goes(said);
        return next + 1;
    }
    if let Some((thread, behind)) = inch_thread(all, &said) {
        // `2-1/4-20 UNC` can be two threads of 1/4 inch or one of 2 1/4.
        let dash = said.fraction && all.get(i + 1) == Some(&Token::Hyphen);
        row.unknown |= said.unclear || dash || row.thread.is_some();
        row.thread = Some(thread);
        return behind;
    }
    // How often: `4 PLCS`, `4X Ø9`, `4-Ø9`, and `4X .25` before anything else.
    let whole = next == i + 1 && said.value.fract() == 0.0;
    let dash = matches!(all.get(next), Some(Token::Sign('-')));
    let cross = all.get(next) == Some(&Token::Sign('×')) || word(all, next) == Some("X");
    let first = row.is_empty();
    let counts = word(all, next).is_some_and(|w| COUNTS.contains(&w))
        || dash && all.get(next + 1) == Some(&Token::Sign('Ø'))
        || cross && number(all, next + 1).is_none_or(|n| first && n.fract() != 0.0);
    if whole && counts {
        row.count = Some(said.value);
        return next + 1;
    }
    // Feet: `0'-4 1/2"` has none.
    if matches!(all.get(next), Some(Token::Sign('\'' | '′'))) {
        row.unknown |= said.value != 0.0;
        return next + 1;
    }
    match (row.mouth, row.diameter) {
        (Some(_), None) => row.across(said),
        (None, None) if row.thread.is_none() && !row.bare => row.bare = true,
        _ => row.unknown = true,
    }
    next
}

/// Reads the word at `i` into the row, or begins the next row. Gives what stands behind it.
fn named(all: &[Token], i: usize, out: &mut Vec<Row>, row: &mut Row) -> usize {
    let (one, two) = (word(all, i).unwrap_or(""), word(all, i + 1));
    match (one, two) {
        ("CBORE" | "COUNTERBORE", _) => begin(out, row, Mouth::Counterbore),
        ("CSK" | "CSINK" | "COUNTERSINK" | "CSKO", _) => {
            begin(out, row, Mouth::Countersink);
            row.far_side |= one == "CSKO";
        }
        ("SF" | "SFACE" | "SPOTFACE", _) => {
            // `⌴ SF` is one mouth, not two.
            if row.mouth != Some(Mouth::Counterbore) || row.diameter.is_some() {
                begin(out, row, Mouth::Spotface);
            }
            row.mouth = Some(Mouth::Spotface);
        }
        ("DO", Some("NOT")) => {
            row.blind = true;
            let through = |i: &usize| matches!(word(all, *i), Some("THRU" | "THROUGH"));
            return (i..all.len()).find(through).map_or(all.len(), |i| i + 1);
        }
        ("NOT", Some("THRU" | "THROUGH")) => {
            row.blind = true;
            return i + 2;
        }
        ("BLIND", _) => row.blind = true,
        ("THRU" | "THROUGH", _) => row.through = true,
        ("FAR", Some("SIDE")) | ("FARSIDE", _) => {
            row.far_side = true;
            return i + 1 + usize::from(one == "FAR");
        }
        ("NEAR", Some("SIDE")) => return i + 2,
        // It limits the note, and says nothing by itself.
        ("UNLESS", Some("OTHERWISE"))
            if matches!(
                word(all, i + 2),
                Some("SPECIFIED" | "NOTED" | "STATED" | "SHOWN")
            ) =>
        {
            return i + 3;
        }
        ("LH", _) | ("LEFT", Some("HAND")) => {
            match &mut row.thread {
                Some(thread) => thread.left_hand = true,
                None => row.unknown = true,
            }
            return i + 1 + usize::from(one == "LEFT");
        }
        ("BC" | "PCD", _) | ("BOLT", Some("CIRCLE")) => {
            row.circle = true;
            return i + 1 + usize::from(one == "BOLT");
        }
        ("DEEP" | "DP" | "DEPTH", _) => return deep(all, i, row),
        _ => row.unknown |= !QUIET.contains(&one) && !is_series(one),
    }
    i + 1
}

/// A sign or a word for a depth with its number behind it, or without one: then it ends in the part, and nobody knows where.
fn deep(all: &[Token], i: usize, row: &mut Row) -> usize {
    match figure(all, i + 1) {
        Some(said) => {
            row.goes(said);
            said.next
        }
        None => {
            row.blind |= row.deep.is_none();
            i + 1
        }
    }
}

fn begin(out: &mut Vec<Row>, row: &mut Row, kind: Mouth) {
    if !row.is_empty() {
        out.push(std::mem::take(row));
    }
    row.mouth = Some(kind);
}

/// What a note says, row by row: the hole first, then each mouth. A text without a mouth is one row.
pub fn rows(text: &str) -> Vec<Row> {
    let all = tokens(text);
    let (mut out, mut row, mut i) = (Vec::new(), Row::default(), 0);
    let mut aside = false;
    while i < all.len() {
        // Behind ± or + stand the limits of the number before, and in square brackets the same size in the other unit.
        aside = match &all[i] {
            Token::Sign('±' | '+' | '[') => true,
            Token::Number(_) | Token::Hyphen | Token::Sign('-' | '/' | '(' | ')') => aside,
            _ => false,
        };
        if let Some(next) = metric(&all, i, &mut row) {
            i = next;
            continue;
        }
        i = match (&all[i], figure(&all, i), figure(&all, i + 1)) {
            (Token::Sign('Ø'), _, Some(said)) => {
                row.across(said);
                said.next
            }
            (Token::Sign('↧'), ..) => deep(&all, i, &mut row),
            (Token::Sign(sign @ ('⌴' | '⌵')), ..) => {
                let kind = if *sign == '⌴' {
                    Mouth::Counterbore
                } else {
                    Mouth::Countersink
                };
                begin(&mut out, &mut row, kind);
                i + 1
            }
            // A stroke at a number that is no fraction: two limits, two sizes, or a slip.
            (Token::Sign('/'), _, behind) => {
                let beside = behind.is_some() || i > 0 && number(&all, i - 1).is_some();
                row.unknown |= beside && !aside;
                i + 1
            }
            (Token::Sign('±' | '+') | Token::Hyphen | Token::Class, ..) => i + 1,
            (Token::Sign(sign), ..) => {
                row.unknown |= !PLAIN.contains(sign);
                i + 1
            }
            (Token::Number(_), Some(said), _) if aside => said.next,
            (Token::Number(_), Some(said), _) => loose(&all, i, said, &mut row),
            (Token::Number(_), None, _) => i + 1,
            (Token::Word(_), ..) => named(&all, i, &mut out, &mut row),
        };
    }
    out.push(row);
    // An angle belongs to a countersink, and a thread to the hole itself.
    for row in &mut out {
        row.unknown |= row.angle.is_some() && row.mouth != Some(Mouth::Countersink);
        row.unknown |= row.thread.is_some() && row.mouth.is_some();
    }
    out
}
