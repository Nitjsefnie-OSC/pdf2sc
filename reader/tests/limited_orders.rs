//! A general tolerance among the fields of a title block, in all orders of three and four lines (#73): a word right at the value limits
//! it, whatever stands around the two, and a tidy block asks nothing. The judge below knows the lines that it has put there, and uses
//! nothing of the reader. Original code.

mod common;

use common::drawn::read;

/// A label with its value, and usual notes: none of them can take a word that stands below it.
const FULL: [&str; 5] = [
    "MATERIAL: STEEL",
    "SCALE: 1:2",
    "DRAWN BY J. DOE",
    "DO NOT SCALE DRAWING",
    "BREAK SHARP EDGES",
];
/// A label without a value, whether its value is a number or a letter and no word, and a value for it.
const EMPTY: [(&str, bool, &str); 6] = [
    ("MATERIAL", false, "PEEK"),
    ("FINISH:", false, "ZINC NICKEL"),
    ("TITLE", false, "COVER PLATE"),
    ("SCALE", true, "1:2"),
    ("REV", true, "B"),
    ("DATE", true, "12 MARCH 2026"),
];
/// Words that limit a tolerance, and whether they could be the value of a field too.
const LIMITS: [(&str, bool); 6] = [
    ("PINS", true),
    ("VIEW A", true),
    ("PART 2", true),
    ("DIMENSIONS OF PINS", false),
    ("DIMENSIONS IN VIEW A", false),
    ("SIZES OF FLANGES", false),
];
/// Where the value begins in the row of its label at x 300: close behind it, in the next column, and far away.
const BESIDE: [f64; 4] = [342.0, 360.0, 400.0, 440.0];
const VALUES: [&str; 2] = ["GENERAL TOLERANCES ±0.5", "GENERAL TOLERANCES ISO 2768-m"];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Line {
    Value(&'static str),
    Limit(&'static str, bool),
    Full(&'static str),
    Empty(&'static str, bool),
    /// A label, and its value in a line of its own right below it.
    Pair(&'static str, &'static str),
    /// The same in one row; the value begins at this x.
    Row(&'static str, &'static str, f64),
}

fn put(words: &str, x: f64, y: f64) -> String {
    let words = words.replace('±', "\\261");
    format!("BT /F1 7 Tf 1 0 0 1 {x} {y} Tm ({words}) Tj ET\n")
}

/// The lines from the top down, `apart` points from each other.
fn sheet(lines: &[Line], apart: f64) -> String {
    let mut y = 230.0;
    let mut out = String::new();
    for line in lines {
        match *line {
            Line::Value(t) | Line::Limit(t, _) | Line::Full(t) | Line::Empty(t, _) => {
                out += &put(t, 300.0, y);
            }
            Line::Pair(label, value) => {
                out += &put(label, 300.0, y);
                y -= apart;
                out += &put(value, 300.0, y);
            }
            Line::Row(label, value, x) => {
                out += &(put(label, 300.0, y) + &put(value, x, y));
            }
        }
        y -= apart;
    }
    out
}

/// All orders of the lines.
fn orders(lines: &[Line]) -> Vec<Vec<Line>> {
    if lines.len() < 2 {
        return vec![lines.to_vec()];
    }
    let mut out = Vec::new();
    for i in 0..lines.len() {
        let mut rest = lines.to_vec();
        let one = rest.remove(i);
        for mut order in orders(&rest) {
            order.insert(0, one);
            out.push(order);
        }
    }
    out
}

/// Has the drawing to ask? The word stands right at the value, and is not the value of an empty field right above it.
fn has_to_ask(order: &[Line]) -> bool {
    let at = |f: fn(&Line) -> bool| order.iter().position(f);
    let value = at(|l| matches!(l, Line::Value(_)));
    let limit = at(|l| matches!(l, Line::Limit(..)));
    let (Some(value), Some(limit)) = (value, limit) else {
        return false;
    };
    let above = limit.checked_sub(1).map(|i| order[i]);
    let can_be_a_value = matches!(order[limit], Line::Limit(_, true))
        && matches!(above, Some(Line::Empty(_, false)));
    value.abs_diff(limit) == 1 && !can_be_a_value
}

fn is_sure(order: &[Line], apart: f64) -> bool {
    read(&sheet(order, apart)).general.sure()
}

#[test]
fn a_word_right_at_the_value_limits_it_in_each_order() {
    let (mut asked, mut lost) = (0, Vec::new());
    for (i, value) in VALUES.into_iter().enumerate() {
        for (word, can) in LIMITS {
            let two = [Line::Value(value), Line::Limit(word, can)];
            let mut sets: Vec<Vec<Line>> = Vec::new();
            let full = FULL.map(Line::Full);
            let empty = EMPTY.map(|(label, coded, _)| Line::Empty(label, coded));
            for one in full.into_iter().chain(empty) {
                sets.push([&two[..], &[one]].concat());
            }
            for (k, one) in full.into_iter().enumerate() {
                for other in empty {
                    sets.push([&two[..], &[one, other]].concat());
                }
                sets.push([&two[..], &[one, full[(k + 1) % full.len()]]].concat());
            }
            // The gaps of the usual blocks; all of them for one of the two values.
            let gaps: &[f64] = if i == 0 { &[9.0, 17.0] } else { &[9.0] };
            for order in sets.iter().flat_map(|s| orders(s)) {
                for apart in gaps.iter().filter(|_| has_to_ask(&order)) {
                    asked += 1;
                    if is_sure(&order, *apart) {
                        lost.push((order.clone(), *apart));
                    }
                }
            }
        }
    }
    println!("{asked} sheets with a limit, {} lost", lost.len());
    assert!(asked > 5000);
    assert!(lost.is_empty(), "{} lost: {:#?}", lost.len(), &lost[..1]);
}

/// The value in the row of a label is its value, also when the word below the label is nearer.
#[test]
fn a_label_with_its_value_beside_it_takes_no_word_below_it() {
    let (mut asked, mut lost) = (0, Vec::new());
    let full = FULL.map(Line::Full);
    let empty = EMPTY.map(|(label, coded, _)| Line::Empty(label, coded));
    let mut others = full.into_iter().chain(empty).cycle();
    for (i, value) in VALUES.into_iter().enumerate() {
        for (word, can) in LIMITS {
            for (label, _, own) in EMPTY {
                for x in BESIDE {
                    let row = Line::Row(label, own, x);
                    let three = vec![Line::Value(value), Line::Limit(word, can), row];
                    let mut sets = vec![three.clone()];
                    // Each time another fourth line, for one of the two values.
                    if i == 0 {
                        sets.extend(others.next().map(|o| [&three[..], &[o]].concat()));
                    }
                    let all = sets.iter().flat_map(|s| orders(s));
                    for order in all.filter(|o| has_to_ask(o)) {
                        for apart in [9.0, 11.0] {
                            asked += 1;
                            if is_sure(&order, apart) {
                                lost.push((order.clone(), apart));
                            }
                        }
                    }
                }
            }
        }
    }
    println!("{asked} sheets with a row and a limit, {} lost", lost.len());
    assert!(asked > 5000);
    assert!(lost.is_empty(), "{} lost: {:#?}", lost.len(), &lost[..1]);
}

#[test]
fn a_tidy_block_asks_nothing_in_each_order() {
    let (mut read, mut doubted) = (0, Vec::new());
    for (x, apart) in [(360.0, 9.0), (380.0, 11.0), (342.0, 17.0)] {
        for value in VALUES {
            let pairs = EMPTY.map(|(label, _, value)| Line::Pair(label, value));
            let rows = EMPTY.map(|(label, _, value)| Line::Row(label, value, x));
            for filled in pairs.into_iter().chain(rows) {
                let mut sets = vec![vec![Line::Value(value), filled]];
                for one in FULL.map(Line::Full) {
                    sets.push(vec![Line::Value(value), filled, one]);
                }
                for other in pairs.into_iter().chain(rows).filter(|o| *o != filled) {
                    sets.push(vec![Line::Value(value), filled, other]);
                }
                for order in sets.iter().flat_map(|s| orders(s)) {
                    read += 1;
                    if !is_sure(&order, apart) {
                        doubted.push((order.clone(), apart));
                    }
                }
            }
        }
    }
    println!("{read} tidy sheets, {} with a doubt", doubted.len());
    assert!(read > 4000);
    let few = &doubted[..doubted.len().min(4)];
    assert!(doubted.is_empty(), "{} doubted: {few:#?}", doubted.len());
}
