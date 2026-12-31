//! Rows of numbers from a zero edge, for the tests of zero_edge.rs and zero_edge_not.rs. Original code.

use super::drawn::{length, one, sizes_of};
use super::{Sheet, text, with};
use pdf2sc_reader::sizes::{Size, Sizes, Unit};

/// Where the plate begins, y up. The sheet is 400 points high.
pub const LEFT: f64 = 120.0;
pub const LOW: f64 = 110.0;
/// The upper edge of a plate of 100 points.
const TOP: f64 = LOW + 100.0;

pub fn plate(x: f64, y: f64, wide: f64, high: f64) -> String {
    format!("1.4 w {x} {y} {wide} {high} re S 0.5 w\n")
}

fn path(points: &[[f64; 2]], from: [f64; 2]) -> String {
    let each = points.iter().enumerate().map(|(i, p)| {
        let way = if i == 0 { 'm' } else { 'l' };
        format!("{} {} {way} ", from[0] + p[0], from[1] + p[1])
    });
    each.collect::<String>() + "S\n"
}

fn wide(said: &str) -> f64 {
    let letters = said.chars().count() - 3 * said.matches("\\2").count();
    5.6 * letters as f64
}

/// A number that runs up along its line, which goes through these points, counted from the left end of the plate and its upper
/// edge. A line that goes down has the number below its end.
pub fn above(said: &str, points: &[[f64; 2]]) -> String {
    let [.., before, end] = points else {
        panic!("a line has two ends")
    };
    let off = if end[1] > before[1] {
        3.0
    } else {
        -3.0 - wide(said)
    };
    let (x, y) = (LEFT + end[0] + 3.5, TOP + end[1] + off);
    path(points, [LEFT, TOP]) + &format!("BT /F1 10 Tf 0 1 -1 0 {x} {y} Tm ({said}) Tj ET\n")
}

/// A level number left of the plate, at the end of a line through these points, counted from its lower left corner.
pub fn left(said: &str, points: &[[f64; 2]]) -> String {
    let end = points[points.len() - 1];
    let (x, y) = (LEFT + end[0] - 3.0 - wide(said), LOW + end[1] - 3.5);
    path(points, [LEFT, LOW]) + &text(said, x, y)
}

/// Numbers above the plate, each with how far its place is from the left end, in points.
pub fn row(numbers: &[(&str, f64)]) -> String {
    let one = |(said, x): &(&str, f64)| above(said, &[[*x, 4.0], [*x, 34.0]]);
    numbers.iter().map(one).collect()
}

/// The same left of it, from its lower edge.
pub fn side(numbers: &[(&str, f64)]) -> String {
    let one = |(said, y): &(&str, f64)| left(said, &[[-4.0, *y], [-34.0, *y]]);
    numbers.iter().map(one).collect()
}

/// And right of a plate that is so wide.
pub fn right(wide: f64, numbers: &[(&str, f64)]) -> String {
    let one = |(said, y): &(&str, f64)| {
        let line = path(&[[wide + 4.0, *y], [wide + 34.0, *y]], [LEFT, LOW]);
        line + &text(said, LEFT + wide + 37.0, LOW + y - 3.5)
    };
    numbers.iter().map(one).collect()
}

/// The two sizes that say the scale, and the name of the unit.
fn scale_of(unit: Unit) -> (&'static str, &'static str, &'static str) {
    match unit {
        Unit::Mm => ("97", "48.5", "MM"),
        Unit::Inch => ("1.940", ".970", "INCHES"),
    }
}

/// A sheet in this unit, on which two sizes with arrows say the scale: 2 points for 1 mm, or 100 for 1 inch.
pub fn sheet_in(unit: Unit, more: &str) -> Sheet {
    let (long, short, name) = scale_of(unit);
    let two = length(long, 60.0, 360.0, 194.0)
        + &length(short, 400.0, 360.0, 97.0)
        + &text(&format!("ALL DIMENSIONS IN {name}"), 60.0, 40.0);
    with(&(two + more))
}

/// What is read on it, without these two.
pub fn read_in(unit: Unit, more: &str) -> Sizes {
    let (long, short, _) = scale_of(unit);
    let mut all = sizes_of(&sheet_in(unit, more));
    for text in [long, short] {
        assert!(one(&all, text).sure(), "{:?}", one(&all, text));
    }
    all.sizes.retain(|s| s.text != long && s.text != short);
    all
}

/// The size with this text measures along `k` between these two places of the page.
pub fn at<'a>(all: &'a Sizes, text: &str, k: usize, want: [f64; 2]) -> &'a Size {
    let size = one(all, text);
    let [p, q] = size.points[..] else {
        panic!("{text} has no two ends: {size:?}")
    };
    let (mut ends, mut want) = ([p[k], q[k]], want);
    ends.sort_by(f64::total_cmp);
    want.sort_by(f64::total_cmp);
    let near = |i: usize| (ends[i] - want[i]).abs() < 0.3;
    assert!(near(0) && near(1), "{text}: {ends:?}, not {want:?}");
    assert!((p[1 - k] - q[1 - k]).abs() < 0.05, "{size:?}");
    assert_eq!(size.fits, Some(true), "{size:?}");
    size
}
