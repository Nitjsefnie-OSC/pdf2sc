//! Long texts, and many of them, end soon (#167): the rules look at what stands before and behind each letter. Original code.

mod common;

use common::drawn::two;
use common::with;
use std::time::{Duration, Instant};

/// `rows` texts below each other, each with `said` again and again up to this many letters.
fn sheet(said: &str, letters: usize, rows: usize) -> String {
    let text = said.repeat(letters / said.len());
    let row = |i: usize| {
        let y = 300.0 - 1.5 * i as f64;
        format!("BT /F1 1.6 Tf 1 0 0 1 20 {y} Tm ({text}) Tj ET\n")
    };
    two() + &(0..rows).map(row).collect::<String>()
}

fn ends_soon(content: &str, what: &str) {
    let mut sheet = with(content);
    sheet.box_ = "0 0 14400 400";
    let page = sheet.read().unwrap();
    let start = Instant::now();
    let all = page.sizes();
    let took = start.elapsed();
    // Less than a second when it is made for release. The tests are not, and other ones run beside them.
    assert!(took < Duration::from_secs(20), "{what}: {took:?}");
    assert!(all.unwrap().sizes.len() >= 2, "{what}");
}

const SAID: [&str; 5] = [
    "+0.1 ",
    "1/4-20 ",
    "2 X M6 TAP ",
    "SURFACES 63 RA ",
    "TOLERANCES .XX ",
];

#[test]
fn one_long_text_ends_soon() {
    for said in SAID {
        ends_soon(&sheet(said, 8_000, 1), said);
    }
}

#[test]
fn many_long_texts_end_soon() {
    for said in SAID {
        ends_soon(&sheet(said, 500, 40), said);
    }
}

/// With a limit of its own beside it, a row is looked through for the other one.
#[test]
fn a_limit_beside_a_long_row_ends_soon() {
    let limit = "BT /F1 1.6 Tf 1 0 0 1 25 301.7 Tm (+0.2) Tj ET\n";
    ends_soon(&(sheet("5 -0.1 ", 8_000, 1) + limit), "a row of limits");
}
