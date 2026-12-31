//! Which drawn signs belong to the sheet (#358), with made-up ones, and what looks like one and could be a view. Original code.

mod common;

use common::drawn::{read, round};
use common::text;

/// The page of the tests is so high, and a file counts from below.
const HIGH: f64 = 400.0;

/// The bounds of the signs that were found, from below and rounded, the widest first.
fn signs(content: &str) -> Vec<[i64; 4]> {
    let found = read(content).signs;
    let mut all: Vec<[i64; 4]> = (found.iter())
        .map(|s| {
            let of = |k: usize, up: bool| {
                let ends = s.iter().map(|p| p[k]);
                if up {
                    ends.fold(f64::NEG_INFINITY, f64::max)
                } else {
                    ends.fold(f64::INFINITY, f64::min)
                }
            };
            let [x0, y0, x1, y1] = [of(0, false), of(1, true), of(0, true), of(1, false)];
            [x0, HIGH - y0, x1, HIGH - y1].map(|n| n.round() as i64)
        })
        .collect();
    all.sort_by_key(|b| b[0] - b[2]);
    all
}

fn closed(corners: &[[f64; 2]]) -> String {
    let mut out = String::new();
    for (i, [x, y]) in corners.iter().enumerate() {
        out += &format!("{x} {y} {}\n", if i == 0 { "m" } else { "l" });
    }
    out + "s\n"
}

fn boxed(x0: f64, y0: f64, x1: f64, y1: f64) -> String {
    closed(&[[x0, y0], [x1, y0], [x1, y1], [x0, y1]])
}

#[test]
fn a_stamp_is_a_sign_with_both_of_its_boxes() {
    let words = text("CHECKED", 100.0, 100.0);
    let one = boxed(95.0, 95.0, 148.0, 112.0);
    assert_eq!(signs(&(words.clone() + &one)), [[95, 95, 148, 112]]);
    let two = words.clone() + &one + &boxed(92.0, 92.0, 151.0, 115.0);
    assert_eq!(signs(&two), [[92, 92, 151, 115], [95, 95, 148, 112]]);
    assert!(signs(&words).is_empty(), "words alone");
}

#[test]
fn a_box_that_can_be_a_view_is_no_stamp() {
    let words = text("CHECKED", 100.0, 100.0);
    let large = words.clone() + &boxed(95.0, 60.0, 148.0, 140.0);
    assert!(signs(&large).is_empty(), "much higher than its words");
    let long = words.clone() + &boxed(95.0, 95.0, 300.0, 112.0);
    assert!(signs(&long).is_empty(), "much longer than its words");
    let open = words + "95 95 m 148 95 l 148 112 l 95 112 l S\n";
    assert!(signs(&open).is_empty(), "one side is missing");
    let named = text("VIEW A", 100.0, 100.0) + &boxed(95.0, 95.0, 148.0, 112.0);
    assert!(signs(&named).is_empty(), "the name of a view");
}

#[test]
fn the_triangle_of_a_revision_is_a_sign_and_a_wedge_is_none() {
    let letter = text("B", 107.0, 103.0);
    let sign = closed(&[[100.0, 100.0], [120.0, 100.0], [110.0, 117.4]]);
    assert_eq!(signs(&(letter.clone() + &sign)), [[100, 100, 120, 117]]);
    assert!(signs(&sign).is_empty(), "without a letter");
    let wedge = closed(&[[100.0, 100.0], [140.0, 100.0], [100.0, 114.0]]);
    assert!(signs(&(letter.clone() + &wedge)).is_empty());
    let beside = closed(&[[120.0, 100.0], [140.0, 100.0], [130.0, 117.4]]);
    assert!(
        signs(&(letter + &beside)).is_empty(),
        "the letter is outside"
    );
}

#[test]
fn a_number_in_a_circle_is_a_sign_with_its_line() {
    let number = text("3", 97.2, 96.5);
    let circle = round(100.0, 100.0, 9.0);
    let line = "106.4 93.6 m 120 80 l S\n";
    let all = signs(&(number.clone() + &circle + line));
    assert_eq!(all, [[91, 91, 109, 109], [106, 80, 120, 94]]);
    // An edge that ends at the circle does not come from its middle.
    let edge = "109 100 m 109 60 l S\n";
    let all = signs(&(number.clone() + &circle + edge));
    assert_eq!(all, [[91, 91, 109, 109]]);
    assert!(signs(&(number + &round(100.0, 100.0, 30.0))).is_empty());
    assert!(signs(&circle).is_empty(), "a round without a number");
}
