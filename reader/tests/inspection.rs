//! Numbers in circles for an inspection (#366): the sizes are the same with them as without, and what only looks like one stays what
//! it is. Original code, own made-up sheets.

mod common;

use common::drawn::{leader, length, round, sizes_of, strokes, two};
use common::{text, with};
use pdf2sc_reader::sizes::{Doubt, Kind, Sizes, Why};
use std::f64::consts::TAU;

/// How the circle is drawn.
#[derive(Clone, Copy, Debug)]
enum Drawn {
    Curve,
    /// Two halves, each a path of its own.
    Halves,
    Strokes,
}

const RED: &str = "1 0 0 RG 1 0 0 rg\n";
const BLACK: &str = "0 0 0 RG 0 0 0 rg\n";

fn half(x: f64, y: f64, r: f64, up: f64) -> String {
    let (k, v) = (0.5523 * r, up * r);
    let (w, e) = (x - r, x + r);
    format!(
        "{e} {y} m {e} {} {} {} {x} {} c {} {} {w} {} {w} {y} c S\n",
        y + up * k,
        x + k,
        y + v,
        y + v,
        x - k,
        y + v,
        y + up * k
    )
}

fn circle(x: f64, y: f64, r: f64, how: Drawn) -> String {
    match how {
        Drawn::Curve => round(x, y, r),
        Drawn::Halves => half(x, y, r, 1.0) + &half(x, y, r, -1.0),
        Drawn::Strokes => (0..24)
            .map(|k| {
                let at = |k: i32| {
                    let a = TAU * f64::from(k) / 24.0;
                    (x + r * a.cos(), y + r * a.sin())
                };
                let ((a, b), (c, d)) = (at(k), at(k + 1));
                format!("{a:.3} {b:.3} m {c:.3} {d:.3} l S\n")
            })
            .collect(),
    }
}

/// The radius of the circle around this number: as tight as inspectors' programs draw it, so a 1 has a smaller one than a 4.
fn wide(number: &str) -> f64 {
    match number {
        "1" => 5.1,
        "11" => 6.5,
        _ if number.len() > 1 => 7.6,
        _ => 5.8,
    }
}

fn mark(number: &str, x: f64, y: f64, how: Drawn) -> String {
    let half = 2.78 * number.len() as f64;
    circle(x, y, wide(number), how) + &text(number, x - half, y - 3.5)
}

/// What a person reads: each size and note with all that is known about it.
fn said(all: &Sizes) -> Vec<String> {
    let sizes = all.sizes.iter().map(|s| {
        format!(
            "{:?} {} {:?} {:?} {}x {:?} {:?} {:?} {:?}",
            s.kind, s.text, s.value, s.tolerance, s.count, s.points, s.fits, s.words, s.doubts
        )
    });
    let notes = all
        .notes
        .iter()
        .map(|n| format!("{} {}x {:?}", n.text, n.count, n.doubts));
    let mut out: Vec<String> = sizes.chain(notes).collect();
    out.sort();
    out
}

fn read(content: &str) -> Sizes {
    sizes_of(&with(content))
}

/// A plate of 100 x 60 with a length, a round with its count, and a length with two limits above each other.
fn plate() -> String {
    let limits =
        length("", 60.0, 100.0, 60.0) + &text("30.1", 80.0, 113.0) + &text("29.9", 80.0, 103.0);
    two() + &length("40", 60.0, 220.0, 80.0) + &leader("4X \\33020", 300.0, 200.0, 20.0) + &limits
}

/// Beside the text of the length 40, which goes from 95 to 106 and is 7 high from 223 on.
fn beside_40(number: &str, side: &str, gap: f64) -> [f64; 2] {
    let far = wide(number) + gap;
    match side {
        "left" => [95.0 - far, 226.5],
        "right" => [106.2 + far, 226.5],
        "above" => [100.5, 230.5 + far],
        _ => [100.5, 219.0 - far],
    }
}

#[test]
fn a_circle_on_each_side_changes_no_size() {
    let plain = read(&plate());
    assert_eq!(plain.sizes.len(), 5, "{:#?}", plain.sizes);
    for how in [Drawn::Curve, Drawn::Halves, Drawn::Strokes] {
        for color in [BLACK, RED] {
            for side in ["left", "right", "above", "below"] {
                for gap in [0.0, 1.0, 3.0] {
                    for number in ["7", "12"] {
                        let [x, y] = beside_40(number, side, gap);
                        let all = read(&(plate() + color + &mark(number, x, y, how)));
                        let case = format!("{number} {side} {gap} {how:?} {color}");
                        assert_eq!(said(&all), said(&plain), "{case}");
                        assert_eq!(all.numbered.len(), 1, "{case}");
                        assert_eq!(all.numbered[0].number, number, "{case}");
                        assert_eq!(all.numbered[0].beside.as_deref(), Some("40"), "{case}");
                    }
                }
            }
        }
    }
}

/// The count, the sign of the diameter and the two limits stay with their size, wherever the circle stands.
#[test]
fn a_circle_takes_nothing_from_a_count_a_sign_or_limits() {
    let plain = read(&plate());
    // The note begins at 363, on the line 196.5. The limits go from 80 to 100, on the lines 113 and 103: one size, named by the first.
    let places = [
        ("5", 380.0, 188.0, "20"),
        ("5", 398.5 + 6.8, 200.0, "20"),
        ("5", 380.0, 212.0, "20"),
        ("6", 73.0, 111.5, "30.1"),
        ("6", 107.0, 111.5, "30.1"),
        ("6", 107.0, 117.0, "30.1"),
        ("6", 107.0, 106.0, "30.1"),
    ];
    for (number, x, y, of) in places {
        let all = read(&(plate() + &mark(number, x, y, Drawn::Curve)));
        assert_eq!(said(&all), said(&plain), "{number} at {x} {y}");
        let beside = all.numbered[0].beside.as_deref().unwrap_or_default();
        assert!(beside.contains(of), "{number} at {x} {y}: {beside}");
    }
}

/// A number in a circle beside a radius with its count was read as a diameter: a wrong part was near. The radius is a radius, and no
/// diameter comes out.
#[test]
fn a_circle_at_a_radius_with_a_count_makes_no_diameter() {
    let (x, y, r) = (300.0, 200.0, 20.0);
    let (s, k) = (r * 0.5_f64.sqrt(), 0.5523 * r * 0.5_f64.sqrt());
    let (near, far, low, up) = (x + s, x + s + k, y - s, y + s);
    let (a, b) = (low + k, up - k);
    let corner = format!("{near} {low} m {far} {a} {far} {b} {near} {up} c S\n");
    let (tip, end, back, above, below) = (x + r, x + r + 40.0, x + r + 7.0, y + 1.2, y - 1.2);
    let arrow =
        format!("{tip} {y} m {end} {y} l S {tip} {y} m {back} {above} l {back} {below} l f\n");
    let sheet = two() + &corner + &arrow + &text("4X R10", end + 3.0, y - 3.5);
    let plain = read(&sheet);
    let is_radius = |all: &Sizes| {
        let mut radii = all.sizes.iter().filter(|s| s.kind == Kind::Radius);
        radii.any(|s| s.value == Some(10.0) && s.count == 4)
    };
    assert!(is_radius(&plain), "{:#?}", plain.sizes);
    // The note goes from 363 to about 401, on the line 196.5.
    for (x, y) in [
        (355.0, 208.0),
        (408.0, 200.0),
        (380.0, 212.0),
        (380.0, 187.0),
    ] {
        for number in ["7", "12"] {
            for how in [Drawn::Curve, Drawn::Halves, Drawn::Strokes] {
                let all = read(&(sheet.clone() + &mark(number, x, y, how)));
                let case = format!("{number} at {x} {y} {how:?}");
                assert!(is_radius(&all), "{case}: {:#?}", all.sizes);
                let is_round = |s: &pdf2sc_reader::sizes::Size| s.kind == Kind::Diameter;
                assert!(!all.sizes.iter().any(is_round), "{case}: {:#?}", all.sizes);
                assert_eq!(said(&all), said(&plain), "{case}");
            }
        }
    }
}

/// Sizes from one zero edge: the numbers stand at the ends of their thin lines, and each circle beyond its number.
fn from_zero(marks: bool) -> String {
    let mut s = two() + "150 60 100 150 re S\n";
    for (i, (said, up)) in [("0", 0.0), ("20", 40.0), ("45", 90.0), ("75", 150.0)]
        .into_iter()
        .enumerate()
    {
        let (y, long) = (60.0 + up, 5.56 * said.len() as f64);
        s += &format!("0.5 w 120 {y} m 147 {y} l S 1 w\n");
        s += &text(said, 117.0 - long, y - 3.5);
        if marks && i > 0 {
            s += &mark(&(i + 20).to_string(), 117.0 - long - 9.0, y, Drawn::Curve);
        }
    }
    s
}

#[test]
fn sizes_from_a_zero_edge_are_the_same_with_circles() {
    let (plain, all) = (read(&from_zero(false)), read(&from_zero(true)));
    assert_eq!(said(&all), said(&plain));
    let pairs: Vec<_> = all
        .numbered
        .iter()
        .map(|n| (n.number.as_str(), n.beside.as_deref()))
        .collect();
    assert_eq!(
        pairs,
        [("23", Some("75")), ("22", Some("45")), ("21", Some("20"))],
        "from the top of the page"
    );
}

/// Lengths in rows, and as many circles as asked for. They can begin later, and one can be missing.
fn rows(circles: usize, first: usize, without: Option<usize>) -> String {
    let mut s = two();
    for i in 0..30 {
        let (row, column) = (i / 5, i % 5);
        let (x, y) = (30.0 + 110.0 * column as f64, 80.0 + 40.0 * row as f64);
        let long = 40.0 + 2.0 * i as f64 % 10.0;
        let said = format!("{}", long / 2.0);
        s += &format!("{x} {y} m {} {y} l S\n", x + long);
        for (at, way) in [(x, -1.0), (x + long, 1.0)] {
            let back = at - 7.0 * way;
            s += &format!("{at} {} m {at} {} l S\n", y - 12.0, y + 4.0);
            s += &format!("{at} {y} m {back} {} l {back} {} l f\n", y + 1.2, y - 1.2);
        }
        s += &text(&said, x + long / 2.0 - 5.0, y + 3.0);
        if i < circles && Some(i) != without {
            let number = (first + i).to_string();
            let end = x + long / 2.0 - 5.0 + 5.56 * said.replace('.', "").len() as f64;
            let end = end + if said.contains('.') { 2.78 } else { 0.0 };
            s += &mark(&number, end + 1.0 + wide(&number), y + 6.5, Drawn::Curve);
        }
    }
    s
}

#[test]
fn one_to_thirty_circles_change_no_size() {
    let plain = read(&rows(0, 1, None));
    assert_eq!(plain.sizes.len(), 32);
    for (circles, first, without) in [
        (1, 1, None),
        (2, 1, None),
        (3, 1, None),
        (9, 1, None),
        (30, 1, None),
        (30, 14, None),
        (12, 1, Some(4)),
    ] {
        let all = read(&rows(circles, first, without));
        let case = format!("{circles} from {first} without {without:?}");
        assert_eq!(said(&all), said(&plain), "{case}");
        let there = circles - usize::from(without.is_some());
        assert_eq!(all.numbered.len(), there, "{case}");
        assert!(all.numbered.iter().all(|n| n.beside.is_some()), "{case}");
    }
}

/// The digits as strokes too: nobody has to read them to see that they are no size.
#[test]
fn circles_with_drawn_digits_change_no_size() {
    let plain = read(&plate());
    let three = |color: &str| {
        let places = [
            ("3", 117.0, 226.5),
            ("4", 405.5, 200.0),
            ("2", 107.5, 111.5),
        ];
        let one = |(n, x, y): (&str, f64, f64)| round(x, y, 6.5) + &strokes(n, x - 2.0, y - 4.0);
        plate() + color + &places.map(one).concat()
    };
    for color in [BLACK, RED] {
        let mut all = read(&three(color));
        // Nobody has read them, so each size beside one says that, and nothing else changes.
        let asks: Vec<usize> = (all.sizes.iter_mut().map(|s| &mut s.doubts))
            .map(|d| d.extract_if(.., |d| *d == Doubt::UnreadSign).count())
            .collect();
        assert_eq!(asks.iter().sum::<usize>(), 3, "{color}: {asks:?}");
        assert_eq!(said(&all), said(&plain), "{color}");
        assert_eq!(all.numbered.len(), 3, "{color}");
    }
}

/// One or two can be an M or an L in a circle, which change what a size means: they are not passed over.
#[test]
fn one_or_two_drawn_signs_in_circles_still_ask() {
    let one = |n: &str, x: f64, y: f64| round(x, y, 6.5) + &strokes(n, x - 2.0, y - 4.0);
    let first = plate() + &one("3", 114.0, 226.5);
    for drawn in [first.clone(), first + &one("4", 405.5, 200.0)] {
        let all = read(&drawn);
        assert!(all.numbered.is_empty());
        let its = all.sizes.iter().find(|s| s.text.contains("40")).unwrap();
        assert!(!its.sure(), "{its:#?}");
    }
}

/// The notes of the sheet have a number each. The circles go on beyond them, and stand at sizes: they are no signs of these notes.
#[test]
fn a_numbered_note_makes_no_circle_at_a_size_a_sign_of_it() {
    let note = text("NOTES:", 300.0, 72.0) + &text("1. BREAK ALL EDGES", 300.0, 60.0);
    let plain = read(&(rows(0, 1, None) + &note));
    let all = read(&(rows(6, 1, None) + &note));
    assert_eq!(said(&all), said(&plain));
    assert_eq!(all.numbered.len(), 6);
}

/// EDGES .012 is a size, and not the edge 12 (a circle of these has the number 12).
#[test]
fn a_fraction_in_a_note_names_no_circle() {
    let note = text("DEBURR EDGES .012", 300.0, 60.0);
    let plain = read(&(rows(0, 1, None) + &note));
    let all = read(&(rows(30, 1, None) + &note));
    assert_eq!(said(&all), said(&plain));
    assert_eq!(all.numbered.len(), 30);
}

#[test]
fn a_hole_with_a_number_beside_it_stays_a_hole() {
    let hole = round(100.0, 170.0, 6.0) + "88 170 m 112 170 l S 100 158 m 100 182 l S\n";
    let all = read(&(plate() + &hole + &text("5", 110.0, 172.0)));
    assert!(all.numbered.is_empty(), "{:#?}", all.numbered);
    assert!(all.sizes.iter().any(|s| s.text == "5"));
    // Also when a number stands in the middle of its centre lines.
    let all = read(&(plate() + &hole + &text("5", 97.2, 166.5)));
    assert!(all.numbered.is_empty(), "{:#?}", all.numbered);
}

#[test]
fn the_head_of_a_screw_in_a_view_is_no_number() {
    let head = |x: f64| {
        let at = |k: u32| {
            let a = TAU * f64::from(k) / 6.0;
            (x + 3.0 * a.cos(), 170.0 + 3.0 * a.sin())
        };
        let side = |k: u32| {
            let ((a, b), (c, d)) = (at(k), at(k + 1));
            format!("{a:.3} {b:.3} m {c:.3} {d:.3} l S\n")
        };
        round(x, 170.0, 6.0) + &(0..6).map(side).collect::<String>()
    };
    let all = read(&(plate() + &head(100.0) + &head(130.0) + &head(160.0)));
    assert!(all.numbered.is_empty(), "{:#?}", all.numbered);
}

#[test]
fn letters_and_item_numbers_with_a_line_stay_what_they_are() {
    // The letter of a detail or a datum in a circle.
    let letter = round(117.0, 226.5, 6.5) + &text("B", 113.6, 223.0);
    assert!(read(&(plate() + &letter)).numbered.is_empty());
    // Numbers of parts, each with a line into the view.
    let item = |n: &str, x: f64| {
        mark(n, x, 270.0, Drawn::Curve) + &format!("{x} {} m {x} 190 l S\n", 270.0 - wide(n))
    };
    let all = read(&(plate() + &item("1", 200.0) + &item("2", 230.0) + &item("3", 290.0)));
    assert!(all.numbered.is_empty(), "{:#?}", all.numbered);
    let circled = |l: &&pdf2sc_reader::sizes::Left| l.why == Why::Letter;
    assert_eq!(all.left.iter().filter(circled).count(), 3);
}

/// The same number at two places is the sign of a note or of a part, and the person is asked as before. But no size is glued to it.
#[test]
fn a_number_that_is_there_twice_is_not_passed_over() {
    let twice = mark("7", 113.0, 226.5, Drawn::Curve) + &mark("7", 113.0, 111.5, Drawn::Curve);
    let all = read(&(plate() + &twice));
    assert!(all.numbered.is_empty(), "{:#?}", all.numbered);
    assert!(all.sizes.iter().any(|s| s.text == "40"));
    assert!(!all.sizes.iter().any(|s| s.text == "7"));
}

/// The builder gets no circle of these: none is an edge or a hole.
#[test]
fn the_circles_are_no_lines_of_a_view() {
    for how in [Drawn::Curve, Drawn::Halves, Drawn::Strokes] {
        let count = |content: &str| {
            let mut page = with(content).read().unwrap();
            let sizes = page.sizes().unwrap();
            page.without_numbers(&sizes.numbered);
            (page.lines.len(), page.arcs.len())
        };
        let marks = mark("7", 113.0, 226.5, how) + &mark("8", 380.0, 212.0, how);
        assert_eq!(count(&(plate() + &marks)), count(&plate()), "{how:?}");
    }
}
