//! Letters drawn as lines, as wide as the edges, do not stop the part: they are named and not built (#148).
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, L, across, box_of, down, round};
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

/// `N`, `X`, `K` and `Z` with strokes at 45 degrees, 10 points high.
fn slanted(x: f64, y: f64) -> Vec<L> {
    let all: [&[L]; 4] = [
        &[
            [0.0, 0.0, 0.0, 10.0],
            [0.0, 0.0, 10.0, 10.0],
            [10.0, 10.0, 10.0, 0.0],
        ],
        &[[0.0, 0.0, 10.0, 10.0], [0.0, 10.0, 10.0, 0.0]],
        &[
            [0.0, 0.0, 0.0, 10.0],
            [0.0, 5.0, 5.0, 0.0],
            [0.0, 5.0, 5.0, 10.0],
        ],
        &[
            [0.0, 0.0, 10.0, 0.0],
            [10.0, 0.0, 0.0, 10.0],
            [0.0, 10.0, 10.0, 10.0],
        ],
    ];
    let mut out = Vec::new();
    for (i, letter) in all.iter().enumerate() {
        let by = x + 14.0 * i as f64;
        out.extend(
            letter
                .iter()
                .map(|l| [l[0] + by, l[1] + y, l[2] + by, l[3] + y]),
        );
    }
    out
}

/// The plate with a hole. Only its thickness is typed: nobody has said that it is one flat plate.
fn with_hole(letters: &[L]) -> Drawing {
    let mut d = plate(letters);
    let hole = [180.0, 260.0];
    d.arcs
        .push([hole[0], hole[1], 20.0, 0.0, std::f64::consts::TAU]);
    d.sizes.extend([
        round("diameter", 10.0, hole, 20.0, [0.3, 2.4, 4.5]).words("THRU"),
        across(20.0, 100.0, 180.0, 360.0),
        down(20.0, 260.0, 340.0, 80.0),
    ]);
    d
}

/// Letters are no hatching, however many of their lines go aslant: the plate is no section because of them.
#[test]
fn slanted_and_curved_letters_make_no_section() {
    let round: Vec<L> = (0..5)
        .flat_map(|i| outlined(250.0 + 11.0 * f64::from(i), 200.0))
        .collect();
    for word in [slanted(250.0, 200.0), round] {
        let sheet = with_hole(&word).file();
        let mut file = read(sheet.to_string().as_bytes()).ok().unwrap();
        thick(&mut file, 3.0);
        let plan = plan(&file).unwrap_or_else(|why| panic!("{why:?}"));
        let told = format!("{} lines inside of the front view", word.len());
        assert_eq!(plan.over.len(), 1, "{:?}", plan.over);
        assert!(plan.over[0].starts_with(&told), "{:?}", plan.over);
    }
}

/// Hatching as thick as the edges, in four fields that it does not fill to their sides, is no word: it stays a question.
#[test]
fn fields_of_hatching_are_no_word() {
    let stroke = |x: f64| [x, 210.0, x + 10.0, 200.0];
    let field = |i: u32| [0.0, 4.0, 8.0].map(|by| stroke(220.0 + 30.0 * f64::from(i) + by));
    let hatching: Vec<L> = (0..4).flat_map(field).collect();
    let sheet = with_hole(&hatching).file();
    let mut file = read(sheet.to_string().as_bytes()).ok().unwrap();
    thick(&mut file, 3.0);
    assert!(plan(&file).is_err());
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
