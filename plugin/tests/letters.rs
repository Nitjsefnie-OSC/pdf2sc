//! Letters drawn as lines, as wide as the edges, do not stop the part: they are named and not built (#148).
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, L, across, box_of, down};
use common::{asked, size};
use pdf2sc_plugin::answers::thick;
use pdf2sc_plugin::build::plan::{Plan, plan};
use pdf2sc_plugin::file::read;
use serde_json::Value;

/// A plate of 100 x 60, 4 points for a mm, with one view.
fn plate(letters: &[L]) -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 100.0, 500.0, 340.0));
    d.solid.extend(letters);
    d.sizes.extend([
        across(100.0, 100.0, 500.0, 380.0),
        down(60.0, 100.0, 340.0, 60.0),
    ]);
    d
}

fn planned(sheet: &Value) -> Plan {
    let mut file = read(sheet.to_string().as_bytes()).ok().unwrap();
    file.plate = Some([300.0, 220.0]);
    thick(&mut file, 3.0);
    plan(&file).unwrap_or_else(|why| panic!("{why:?}"))
}

/// `T`, `H`, `L` and `E` as strokes, 14 points high.
fn strokes(x: f64, y: f64) -> Vec<L> {
    let all: [&[L]; 4] = [
        &[[0.0, 0.0, 8.0, 0.0], [4.0, 0.0, 4.0, 14.0]],
        &[
            [0.0, 0.0, 0.0, 14.0],
            [8.0, 0.0, 8.0, 14.0],
            [0.0, 7.0, 8.0, 7.0],
        ],
        &[[0.0, 0.0, 0.0, 14.0], [0.0, 14.0, 8.0, 14.0]],
        &[
            [0.0, 0.0, 0.0, 14.0],
            [0.0, 0.0, 8.0, 0.0],
            [0.0, 7.0, 6.0, 7.0],
            [0.0, 14.0, 8.0, 14.0],
        ],
    ];
    let mut out = Vec::new();
    for (i, letter) in all.iter().enumerate() {
        let by = x + 11.0 * i as f64;
        let moved = |l: &L| [l[0] + by, l[1] + y, l[2] + by, l[3] + y];
        out.extend(letter.iter().map(moved));
    }
    out
}

/// The outline of an `O` with 40 corners, outside and inside.
fn outlined(x: f64, y: f64) -> Vec<L> {
    let ring = |r: f64| {
        let at = move |i: u32| {
            let a = std::f64::consts::TAU * f64::from(i) / 40.0;
            [x + 4.0 + r * a.cos(), y + 7.0 + 1.7 * r * a.sin()]
        };
        (0..40).map(move |i| [at(i)[0], at(i)[1], at(i + 1)[0], at(i + 1)[1]])
    };
    ring(4.0).chain(ring(2.8)).collect()
}

#[test]
fn a_word_of_strokes_is_named_and_not_built() {
    let plan = planned(&plate(&strokes(250.0, 200.0)).file());
    let told = "11 lines inside of the front view, apart from its closed outlines";
    assert_eq!(plan.over.len(), 1);
    assert!(plan.over[0].starts_with(told), "{:?}", plan.over);
    let bare = planned(&plate(&[]).file());
    assert_eq!(plan.steps.len(), bare.steps.len());
}

/// "more lines than a simple part has" was all that was said about such a sheet.
#[test]
fn a_long_word_as_outlines_does_not_stop_the_part() {
    let at = |i: usize| {
        let (row, column) = (i / 12, i % 12);
        outlined(150.0 + 11.0 * column as f64, 150.0 + 30.0 * row as f64)
    };
    let word: Vec<L> = (0..24).flat_map(at).collect();
    assert!(word.len() > 1500);
    let plan = planned(&plate(&word).file());
    let told = format!("{} lines inside of the front view", word.len());
    assert_eq!(
        plan.over.len(),
        1,
        "each piece is short, and none is passed over in silence"
    );
    assert!(plan.over[0].starts_with(&told), "{:?}", plan.over);
}

/// Four slots in a row can be cut into the part: they need their sizes, as before.
#[test]
fn a_row_of_openings_is_no_word() {
    let slots: Vec<L> = (0..4)
        .flat_map(|i| {
            let x = 200.0 + 20.0 * f64::from(i);
            box_of(x, 200.0, x + 8.0, 230.0)
        })
        .collect();
    let mut sheet = plate(&slots).file();
    size(&mut sheet, "length", 3.0, &[], None);
    sheet["dimensions"][2]["name"] = "thickness".into();
    asked(
        &sheet,
        "an outline that is not one closed line of straight edges",
    );
}
