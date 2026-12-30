//! Thin bars of which only the end view shows the long sides (#78). A slanted side of less than half a point on the paper is in the
//! part, or a row says which side is not. The sheets are made up: tests/bars/make.py, and their truth is school arithmetic.
//! Provenance: original code.

use crate::part::Why;
use crate::plain_tests::made;
use crate::tried::Tried;

fn bar(name: &str) -> Result<Tried, Why> {
    let folder = env!("CARGO_MANIFEST_DIR");
    let path = format!("{folder}/../../tests/bars/sheets/{name}.pdf");
    made(std::fs::read(path).expect("the drawing"))
}

fn part(name: &str) -> Tried {
    bar(name).unwrap_or_else(|why| panic!("{name}: {}: {}", why.rule, why.about))
}

fn is_as_large(name: &str, tried: &Tried, volume: f64) {
    let got = tried.built.solid.volume();
    assert!((got / volume - 1.0).abs() < 2e-3, "{name}: {got}, {volume}");
}

#[test]
fn a_slanted_side_of_less_than_half_a_point_is_in_the_part() {
    let inch = 5.5 * 0.024 * 0.024 * 0.995 * 25.4 * 25.4 * 25.4;
    for (name, volume) in [
        // 0.085 points on the paper. Before, a full square came out, and no row said a word about it.
        ("chamfer-0.6mm-1to2-lean", 140.0 * (0.36 - 0.0018)),
        ("chamfer-0.024in-1to2-lean", inch),
        ("trapezoid-0.4mm-1to1-lean", 70.0 * 0.4 * 0.3),
        ("triangle-0.4mm-1to2-lean", 140.0 * 0.08),
        // Its corners stand out from a circle by less than a tenth of a point.
        ("hexagon-0.4mm-1to2-lean", 140.0 * 0.4 * 0.3),
    ] {
        let tried = part(name);
        is_as_large(name, &tried, volume);
        // No number says how far the side goes in: each such place is measured, and says so. A triangle needs none.
        let its = &tried.guesses;
        let is_said = its.measured > 0 || name.starts_with("triangle");
        assert!(its.straight.is_none() && is_said, "{name}: {its:?}");
    }
}

#[test]
fn a_side_that_can_not_be_built_is_straight_and_the_row_says_which_one() {
    let name = "chamfer-0.6mm-1to2-full";
    let tried = part(name);
    is_as_large(name, &tried, 140.0 * 0.36);
    let its = tried.guesses.straight.as_deref().expect("a guess");
    let is_told = its.contains("from its left end") && its.contains("0.54");
    assert!(is_told, "{its}");
    let title = tried.guesses.title(&tried.built, Some(name));
    assert!(title.starts_with("CHECK: "), "{title}");
    let line = tried.guesses.line(None, 400).expect("a line");
    assert!(line.contains("small slanted side is not in"), "{line}");
}

#[test]
fn a_hexagon_with_a_number_that_was_not_read_is_never_built_as_a_square() {
    let why = bar("hexagon-0.4mm-1to2-full").err().expect("a question");
    assert!(why.rule.contains("do not add up"), "{}", why.rule);
}

#[test]
fn a_thin_bar_without_a_slanted_side_gets_no_word_about_one() {
    for (name, volume) in [
        ("square-1mm-1to1-lean", 70.0),
        ("square-0.4mm-1to2-lean", 140.0 * 0.16),
        ("round-0.4mm-1to2-lean", 140.0 * 0.04 * std::f64::consts::PI),
        ("L-0.4mm-1to1-full", 70.0 * 0.1024),
    ] {
        let tried = part(name);
        is_as_large(name, &tried, volume);
        let its = &tried.guesses;
        let is_quiet = its.straight.is_none() && its.measured == 0;
        assert!(is_quiet, "{name}: {its:?}");
    }
}
