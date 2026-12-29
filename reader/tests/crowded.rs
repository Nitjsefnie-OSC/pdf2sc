//! A side view whose diameters stand one beside the other, with long extension lines that cross the next dimension lines: these
//! lines look like a table (#201). And the sign of a diameter that is the letter n in the file, beside other ones. Original code.

mod common;

use common::drawn::{one, others_are_sure, read};
use common::text;
use pdf2sc_reader::sizes::{Doubt, Kind, Sizes, Why};

const MIDDLE: f64 = 200.0;

/// A diameter with an upright dimension line at `x`, and its extension lines from there to the part.
fn diameter(number: &str, r: f64, x: f64) -> String {
    let mut out = format!("{x} {} m {x} {} l S\n", MIDDLE - r, MIDDLE + r);
    for way in [1.0, -1.0] {
        let (tip, back) = (MIDDLE + way * r, MIDDLE + way * (r - 7.0));
        out += &format!("120 {tip} m {} {tip} l S\n", x + 4.0);
        out += &format!("{x} {tip} m {} {back} l {} {back} l f\n", x - 1.2, x + 1.2);
    }
    // The number runs up along its line.
    let (x, y) = (x - 4.0, MIDDLE - 8.0);
    out + &format!("BT /F1 10 Tf 0 1 -1 0 {x} {y} Tm ({number}) Tj ET\n")
}

/// Four of them, each 40 points behind the larger one, and three words among them.
fn crowded() -> Sizes {
    let rounds = [("40", 40.0), ("30", 30.0), ("20", 20.0), ("15", 15.0)];
    let all = rounds.iter().enumerate();
    let all = all.map(|(i, (n, r))| diameter(&format!("\\330{n}"), *r, 200.0 + 40.0 * i as f64));
    let words = [
        ("SEAT", 205.0, 218.0),
        ("PRESS", 285.0, 176.0),
        ("HARD", 140.0, 196.0),
    ];
    let words: String = words.iter().map(|(t, x, y)| text(t, *x, *y)).collect();
    read(&(all.collect::<String>() + &words))
}

fn at_their_lines(all: &Sizes) {
    others_are_sure(all);
    for (n, x) in [
        ("Ø40", 200.0),
        ("Ø30", 240.0),
        ("Ø20", 280.0),
        ("Ø15", 320.0),
    ] {
        let size = one(all, n);
        assert_eq!(
            (size.kind, size.fits),
            (Kind::Diameter, Some(true)),
            "{size:?}"
        );
        let [p, ..] = size.points[..] else {
            panic!("{n} has no line")
        };
        assert!((p[0] - x).abs() < 30.0, "{size:?}");
        assert!(!size.sure());
    }
}

#[test]
fn diameters_whose_lines_look_like_a_table_find_their_lines() {
    let all = crowded();
    at_their_lines(&all);
    let table = |d: &Doubt| matches!(d, Doubt::Where(why) if why.contains("table"));
    let signed = all.sizes.iter().filter(|s| s.kind == Kind::Diameter);
    assert!(signed.into_iter().all(|s| s.doubts.iter().any(table)));
    // A text among them is not said to be one of a table.
    assert!(
        !all.left.iter().any(|l| l.why == Why::Table),
        "{:#?}",
        all.left
    );
}

#[test]
fn a_letter_n_beside_another_one_is_no_fit() {
    let at = |(i, r): (usize, f64)| diameter(&format!("n{r}"), r, 200.0 + 20.0 * i as f64);
    let all = read(
        &[40.0, 30.0]
            .into_iter()
            .enumerate()
            .map(at)
            .collect::<String>(),
    );
    others_are_sure(&all);
    assert_eq!(all.sizes.len(), 4, "{all:#?}");
    assert_eq!(one(&all, "Ø40").fits, Some(true));
    assert_eq!(one(&all, "Ø30").fits, Some(true));
    let signed = all.sizes.iter().filter(|s| s.kind == Kind::Diameter);
    assert!(
        signed
            .into_iter()
            .all(|s| s.doubts.contains(&Doubt::LetterN))
    );
}
