//! The sizes that no text gives, as one list (#201): what is measured, and when nobody may measure. All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down, round};
use pdf2sc_plugin::assume::{assume, is_measured};
use pdf2sc_plugin::build::plan::{Which, plan_with};
use pdf2sc_plugin::file::{File, Kind, read};
use pdf2sc_plugin::measured::measure;

const X: f64 = 50.0;
const Y: f64 = 150.0;
const WHOLE: f64 = std::f64::consts::TAU;
const HOLES: usize = 45;

/// How far each hole is from the left edge, in mm: no two are as far apart as two others.
fn places() -> Vec<f64> {
    (0..HOLES)
        .map(|i| 8.0 + 6.0 * i as f64 + 0.1 * (i % 7) as f64)
        .collect()
}

/// A plate of 300 x 20 x 10 mm, 2 points for a mm, with 45 holes of 3 mm that have no place, and one of 5 mm without any size.
fn many() -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(X, Y, X + 600.0, Y + 40.0));
    d.solid.extend(box_of(700.0, Y, 720.0, Y + 40.0));
    for x in places() {
        d.arcs.push([X + 2.0 * x, Y + 20.0, 3.0, 0.0, WHOLE]);
    }
    d.arcs.push([X + 580.0, Y + 20.0, 5.0, 0.0, WHOLE]);
    d.dashed
        .extend([15.0, 17.0, 23.0, 25.0].map(|y| [700.0, Y + y, 720.0, Y + y]));
    let first = [X + 2.0 * places()[0], Y + 20.0];
    d.sizes.extend([
        across(300.0, X, X + 600.0, 300.0),
        down(20.0, Y, Y + 40.0, 30.0),
        across(10.0, 700.0, 720.0, 300.0),
        round("diameter", 3.0, first, 3.0, [0.3, 2.4, 4.5]).times(HOLES as u32),
    ]);
    d
}

fn seen(d: &Drawing) -> File {
    let mut file = read(d.file().to_string().as_bytes()).ok().unwrap();
    file.unread = Some(Vec::new());
    file
}

#[test]
fn all_that_is_missing_is_one_list_and_makes_the_part() {
    let mut file = seen(&many());
    // By itself nothing measures so many, nor a round.
    assert!(assume(&mut file, true).is_err());
    assert_eq!(file.dimensions.len(), 4);
    let all = measure(&mut file, true).unwrap();
    let all: Vec<usize> = all.iter().map(|t| t.size).collect();
    // 46 places along it, one across it, and one diameter.
    assert!(all.len() > 40, "{}", all.len());
    assert!(all.iter().all(|i| is_measured(&file.dimensions[*i])));
    assert!(file.dimensions[..4].iter().all(|d| !is_measured(d)));
    let of = |kind: Kind| -> Vec<f64> {
        let all = all.iter().map(|i| &file.dimensions[*i]);
        all.filter(|d| d.kind == kind)
            .filter_map(|d| d.value)
            .collect()
    };
    assert_eq!(of(Kind::Diameter), [5.0]);
    let lengths = of(Kind::Length);
    for x in places() {
        // A neat number within the error of the measuring is taken.
        let right = |l: &f64| (l - x).abs() < 0.25 || (300.0 - l - x).abs() < 0.25;
        assert!(lengths.iter().any(right), "{x} is not in {lengths:?}");
    }
    assert!(plan_with(&file, Which::None).is_ok());
}

#[test]
fn nobody_measures_where_the_sheet_forbids_it_or_was_not_read() {
    let mut told = seen(&many());
    told.texts.push("DO NOT SCALE DRAWING".into());
    let mut alone = seen(&many());
    alone.unread = None;
    let mut stretched = many();
    stretched.sizes[1].value = 23.0;
    for mut file in [told, alone, seen(&stretched)] {
        let why = measure(&mut file, true).err().expect("a question");
        assert!(
            why.about.contains("not taken from the lines"),
            "{}",
            why.about
        );
        assert_eq!(file.dimensions.len(), 4, "nothing stays in the file");
    }
}

#[test]
fn a_part_that_measuring_does_not_help_gets_none() {
    let mut d = many();
    // An angle is no part for this builder, whatever is measured.
    d.solid.push([X + 100.0, Y, X + 110.0, Y + 40.0]);
    let mut file = seen(&d);
    assert!(measure(&mut file, true).is_err());
    assert_eq!(file.dimensions.len(), 4);
    assert!(file.dimensions.iter().all(|d| !d.in_the_middle));
}
