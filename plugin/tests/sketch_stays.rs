//! A view that stays as it is drawn, whole or in part, is named, and nothing is promised for it (#359). The sheets are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, L, P, across, box_of, down};
use pdf2sc_plugin::file::read;
use pdf2sc_plugin::sketches::{Called, Sketches, go_on, rows};
use serde_json::Value;
use std::f64::consts::TAU;
use std::time::{Duration, Instant};

struct Seen {
    rows: Vec<[String; 2]>,
    sketches: Vec<Value>,
}

/// All sizes are in Parameters.
fn seen(sheet: &Drawing) -> Seen {
    let mut file = sheet.file();
    // A large sheet when the views need one.
    let far = |k: usize| {
        sheet
            .solid
            .iter()
            .map(|l| l[k].max(l[k + 2]))
            .fold(0.0, f64::max)
    };
    for (k, side) in ["width", "height"].into_iter().enumerate() {
        let is = file["drawing"]["page"][side].as_f64().unwrap();
        file["drawing"]["page"][side] = is.max(far(k) + 100.0).into();
    }
    let file = read(file.to_string().as_bytes()).ok().unwrap();
    let names = (0..sheet.sizes.len()).map(|i| Some(format!("size_{i}")));
    let called = Called {
        names: names.collect(),
        ..Called::default()
    };
    let all = Sketches::new(&file, false).unwrap();
    let all = all.with_sizes(&file, called);
    let size = |i: usize| format!("{} mm", sheet.sizes[i].value);
    let told = all.told();
    Seen {
        rows: [
            rows(&told, &size, false),
            go_on(&told).into_iter().collect(),
        ]
        .concat(),
        sketches: all.features(5).0,
    }
}

impl Seen {
    fn says(&self, what: &str) -> bool {
        self.rows.iter().any(|row| row.concat().contains(what))
    }

    /// How many dimensions of this sketch move it when their number changes.
    fn drives(&self, view: usize) -> usize {
        let all = self.sketches[view]["sketch"]["constraints"].as_array();
        let own = |c: &&Value| c["param"].is_string();
        all.unwrap().iter().filter(own).count()
    }
}

/// A plate of 100 x 60 mm with its upper left corner here, 4 points for a mm, and so many notches of 1 x 2 mm in its upper edge.
fn comb([x, y]: P, notches: usize) -> Vec<L> {
    let mut at = vec![[x, y]];
    for i in 0..notches {
        let left = x + 8.0 + 8.0 * i as f64;
        let right = left + 4.0;
        at.extend([[left, y], [left, y + 8.0], [right, y + 8.0], [right, y]]);
    }
    at.extend([[x + 400.0, y], [x + 400.0, y + 240.0], [x, y + 240.0]]);
    let next = at.iter().cycle().skip(1);
    let line = |(a, b): (&P, &P)| [a[0], a[1], b[0], b[1]];
    at.iter().zip(next).map(line).collect()
}

fn plate(notches: usize) -> Drawing {
    Drawing {
        solid: comb([100.0, 160.0], notches),
        sizes: vec![
            across(100.0, 100.0, 500.0, 440.0),
            down(60.0, 160.0, 400.0, 60.0),
        ],
        ..Drawing::new()
    }
}

#[test]
fn a_view_with_too_many_places_says_that_no_size_moves_it() {
    let few = seen(&plate(10));
    assert_eq!(few.drives(0), 2);
    assert!(few.says("the outline follows"), "{:?}", few.rows);
    let many = seen(&plate(40));
    assert_eq!(many.drives(0), 0);
    assert!(many.says("View 1 stays as it is drawn"), "{:?}", many.rows);
    // Nothing follows here, no other size says these, and the places have sizes.
    for wrong in ["the outline follows", "the others say", "no size: "] {
        assert!(!many.says(wrong), "{wrong}: {:?}", many.rows);
    }
    assert!(many.says("100 mm, 60 mm"), "{:?}", many.rows);
}

/// A front view with all sizes, and the view from the right with only its own width, or with nothing.
fn two_views(width: bool) -> Drawing {
    let front = box_of(100.0, 100.0, 420.0, 260.0);
    let right = box_of(500.0, 100.0, 580.0, 260.0);
    let mut out = Drawing {
        solid: [front, right].concat(),
        sizes: vec![
            across(80.0, 100.0, 420.0, 80.0),
            down(40.0, 100.0, 260.0, 60.0),
        ],
        ..Drawing::new()
    };
    if width {
        out.sizes.push(across(20.0, 500.0, 580.0, 80.0));
    }
    out
}

#[test]
fn a_view_without_a_dimension_is_named_beside_one_that_moves() {
    let bare = seen(&two_views(false));
    assert_eq!([bare.drives(0), bare.drives(1)], [2, 0]);
    assert!(bare.says("View 2 has no dimension"), "{:?}", bare.rows);
    // Two of them stand in one row.
    let mut three = two_views(false);
    three.solid.extend(box_of(100.0, 340.0, 420.0, 420.0));
    let three = seen(&three);
    assert!(three.says("2 views have no dimension"), "{:?}", three.rows);
    // With a size it has its own row about the places that stay.
    let both = seen(&two_views(true));
    assert!(!both.says("no dimension"), "{:?}", both.rows);
    assert!(both.says("of view 2 "), "{:?}", both.rows);
}

/// 98 places in a grid that is a little askew, with so many lines between them.
fn web(lines: usize) -> Drawing {
    let place = |i: usize| {
        let slip = (i * i % 7) as f64;
        let (column, row) = ((i % 14) as f64, (i / 14) as f64);
        [120.0 + 27.0 * column + slip, 170.0 + 33.0 * row + slip]
    };
    let all = (1..50).flat_map(|by| (0..98).map(move |i| (i, (i + by) % 98)));
    let line = |(a, b): (usize, usize)| {
        let (a, b) = (place(a), place(b));
        [a[0], a[1], b[0], b[1]]
    };
    let end =
        |k: usize, far: fn(f64, f64) -> f64| (1..98).fold(place(0)[k], |m, i| far(m, place(i)[k]));
    let [left, top] = [0, 1].map(|k| end(k, f64::min));
    let [right, low] = [0, 1].map(|k| end(k, f64::max));
    Drawing {
        solid: all.take(lines).map(line).collect(),
        sizes: vec![
            across((right - left) / 4.0, left, right, 440.0),
            down((low - top) / 4.0, top, low, 60.0),
        ],
        ..Drawing::new()
    }
}

fn is_soon(name: &str, sheet: &Drawing, views: usize) -> Seen {
    let start = Instant::now();
    let seen = seen(sheet);
    let took = start.elapsed();
    println!("{name}: {took:?}");
    assert_eq!(seen.sketches.len(), views, "{name}");
    assert!(took < Duration::from_secs(20), "{name}: {took:?}");
    seen
}

/// A drawing is hostile input: a view with few places, and thousands of lines or rounds between them.
#[test]
fn a_dense_view_ends_soon_and_says_that_it_stays() {
    let web = is_soon("web", &web(3900), 1);
    assert!(web.says("View 1 stays as it is drawn"), "{:?}", web.rows);
    let mut rounds = plate(20);
    for i in 0..3000 {
        let at = [
            150.0 + 40.0 * (i % 8) as f64,
            230.0 + 40.0 * (i / 8 % 4) as f64,
        ];
        let r = 2.0 + 0.004 * i as f64;
        rounds.arcs.push([at[0], at[1], r, 0.0, TAU]);
    }
    is_soon("rounds", &rounds, 1);
}

/// Each of them alone is allowed. The simple view beside them still follows its sizes.
#[test]
fn many_full_views_end_soon_too() {
    let mut sheet = two_views(false);
    for i in 0..24 {
        let at = [
            100.0 + 500.0 * f64::from(i % 5),
            700.0 + 400.0 * f64::from(i / 5),
        ];
        sheet.solid.extend(comb(at, 23));
        sheet
            .sizes
            .push(across(100.0, at[0], at[0] + 400.0, at[1] - 20.0));
    }
    let seen = is_soon("combs", &sheet, 26);
    assert!(seen.says("the outline follows"), "{:?}", seen.rows);
}
