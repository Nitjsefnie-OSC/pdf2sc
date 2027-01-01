//! Two limits that differ, one above the other behind their size, with the minus sign that CAD programs write: − and not the hyphen
//! (#561). Nobody has to look at such a size. All sheets are made here. Original code.

mod common;

use common::drawn::{arm, length, one, others_are_sure, round, sizes_of, two};
use common::{Sheet, with};
use pdf2sc_reader::sizes::{Kind, Size, Sizes};

/// A font whose \001 is the minus sign of mathematics, \002 the short dash and \003 the hyphen that does not break.
const SIGNS: &str = "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding << /Type /Encoding /BaseEncoding /WinAnsiEncoding \
    /Differences [1 /minus /endash /uni2011] >> >>";

const MINUS: [&str; 4] = ["\\001", "\\002", "\\003", "-"];

fn sheet(more: &str) -> Sizes {
    let mut page: Sheet = with(&(two() + more));
    page.fonts = "/F2 7 0 R";
    page.more.push(SIGNS.into());
    sizes_of(&page)
}

fn put(words: &str, size: f64, x: f64, y: f64) -> String {
    format!("BT /F2 {size} Tf 1 0 0 1 {x} {y} Tm ({words}) Tj ET\n")
}

/// The two limits in letters of 7 points, as far from each other and from their size as SolidCraft draws them.
fn limits(up: &str, down: &str, x: f64, y: f64) -> String {
    put(up, 7.0, x, y + 4.2) + &put(down, 7.0, x, y - 1.9)
}

fn has(size: &Size, upper: f64, lower: f64) -> bool {
    size.tolerance
        .is_some_and(|t| (t.upper - upper).abs() < 1e-9 && (t.lower - lower).abs() < 1e-9)
}

/// The size that is written is the size: a limit changes nothing of it.
#[test]
fn two_limits_that_differ_are_read_with_each_minus() {
    for minus in MINUS {
        let down = format!("{minus}0.1");
        let all = sheet(&(length("40", 60.0, 200.0, 80.0) + &limits("+0.2", &down, 107.5, 203.0)));
        let size = one(&all, "40");
        assert!(has(size, 0.2, -0.1), "{minus}: {size:#?}");
        assert!(size.value == Some(40.0) && size.sure(), "{size:#?}");
        others_are_sure(&all);
    }
}

#[test]
fn limits_on_one_side_of_the_size_are_read() {
    for (up, down, upper, lower) in [
        ("\\0010.1", "\\0010.3", -0.1, -0.3),
        ("0", "\\0010.2", 0.0, -0.2),
        ("+0.2", "0", 0.2, 0.0),
        ("+0.3", "+0.1", 0.3, 0.1),
    ] {
        let all = sheet(&(length("40", 60.0, 200.0, 80.0) + &limits(up, down, 107.5, 203.0)));
        let size = one(&all, "40");
        assert!(has(size, upper, lower), "{up} over {down}: {size:#?}");
        assert!(size.value == Some(40.0) && size.sure(), "{size:#?}");
    }
}

/// The smallest sheet of #561: a hole with its limits, and THRU behind them.
#[test]
fn a_hole_with_two_limits_goes_through() {
    let (x, y, r) = (200.0, 200.0, 12.0);
    let u = x + r + 43.0;
    let hole = arm(x, y, r)
        + &put("\\33012", 10.0, u, y - 3.5)
        + &limits("+0.2", "\\0010.1", u + 20.4, y - 3.5)
        + &put("THRU", 10.0, u + 37.0, y - 3.5);
    let all = sheet(&hole);
    let size = one(&all, "Ø12");
    assert_eq!((size.kind, size.value), (Kind::Diameter, Some(12.0)));
    assert!(has(size, 0.2, -0.1), "{size:#?}");
    assert_eq!(size.words, ["THRU"], "{size:#?}");
    assert!(size.doubts.is_empty(), "{:?}", size.doubts);
}

/// A leader from its end at a text to the near side of a round, aimed at its middle.
fn slanted([x, y]: [f64; 2], r: f64, [u1, v1]: [f64; 2]) -> String {
    let (dx, dy) = (u1 - x, v1 - y);
    let long = dx.hypot(dy);
    let (u, v) = (dx / long, dy / long);
    let (tx, ty) = (x + r * u, y + r * v);
    let (bx, by) = (tx + 7.0 * u, ty + 7.0 * v);
    let (wx, wy) = (-1.2 * v, 1.2 * u);
    round(x, y, r)
        + &format!("{tx} {ty} m {u1} {v1} l S\n")
        + &format!(
            "{tx} {ty} m {} {} l {} {} l f\n",
            bx + wx,
            by + wy,
            bx - wx,
            by - wy
        )
}

/// On the page that is read, y goes down from 400. Three rounds whose notes stand one below the other, each at the end of its own leader. Without their limits they are far enough
/// apart to be no callout, and the limits do not make them one. The first leader ends over the middle of its text, as SolidCraft draws
/// it, and not at an end of the row.
#[test]
fn rows_with_limits_keep_their_own_leaders() {
    let rows = [
        (12.0, 250.0, 212.0),
        (22.0, 200.0, 194.0),
        (16.0, 140.0, 176.0),
    ];
    for with_limits in [false, true] {
        let mut more = String::new();
        for (wide, y, end) in rows {
            let over = [318.0, end + 8.0];
            let to = if wide == 12.0 { over } else { [296.0, end] };
            more += &slanted([200.0, y], wide, to);
            more += &put(&format!("\\330{wide}"), 10.0, 300.0, end - 3.5);
            if with_limits {
                more += &limits("+0.2", "\\0010.1", 320.4, end - 3.5);
            }
        }
        let all = sheet(&more);
        for (wide, y, _) in rows {
            let size = one(&all, &format!("Ø{wide}"));
            assert_eq!(size.fits, Some(true), "{with_limits}: {size:#?}");
            let on = |p: &[f64; 2]| ((p[0] - 200.0).hypot(400.0 - p[1] - y) - wide).abs() < 0.5;
            assert!(size.points.iter().all(on), "{with_limits}: {size:#?}");
            assert!(!with_limits || has(size, 0.2, -0.1), "{size:#?}");
        }
    }
}

/// A hole over its counterbore, both with limits, is still one callout: its one leader ends at the first row.
#[test]
fn a_callout_of_two_rows_with_limits_stays_one() {
    let (x, y, u) = (200.0, 200.0, 300.0);
    let rows = |low: &str| {
        arm(x, y, 12.0).replace("252 200 l", "296 200 l")
            + &put("\\33012", 10.0, u, y - 3.5)
            + &limits("+0.2", "\\0010.1", u + 20.4, y - 3.5)
            + &put(low, 10.0, u, y - 21.5)
            + &limits("+0.2", "\\0010.1", u + 20.4, y - 21.5)
    };
    let all = sheet(&rows("\\33020"));
    assert_eq!(one(&all, "Ø12").fits, Some(true), "{all:#?}");
    // No line is there for the second one: nobody makes up that it fits.
    assert!(!one(&all, "Ø20").sure(), "{all:#?}");
}

/// The size on the line of its lower limit, in letters as large (#61).
#[test]
fn a_size_on_the_line_of_one_limit_has_both() {
    let row = put("40 \\0010.1", 10.0, 90.0, 203.0) + &put("+0.2", 10.0, 103.9, 213.0);
    let all = sheet(&(length("", 60.0, 200.0, 80.0) + &row));
    let size = one(&all, "40");
    assert!(has(size, 0.2, -0.1), "{size:#?}");
}

/// Two limits of two sizes are not put together: each size keeps its question.
#[test]
fn a_limit_of_another_size_is_not_taken() {
    let rows = put("25 +0.2", 10.0, 90.0, 203.0) + &put("\\0010.1", 10.0, 160.0, 190.0);
    let all = sheet(&(length("", 60.0, 200.0, 80.0) + &rows));
    assert!(
        !all.sizes.iter().any(|s| has(s, 0.2, -0.1)),
        "{:#?}",
        all.sizes
    );
}
