//! A sheet that lies on its side, on its head or a little askew is read as the upright one (#201). All sheets are made here.
//! Original code.

mod common;

use common::drawn::{length, two};
use common::{Sheet, text};
use pdf2sc_reader::{Drawing, Page, Turn};

const WIDE: f64 = 600.0;
const HIGH: f64 = 400.0;

/// The sheet of `two` with a frame and a third length, turned by so many degrees against the clock, on a page that holds it.
fn turned(degrees: f64) -> Sheet {
    let frame = "20 20 m 580 20 l S 580 20 m 580 380 l S 580 380 m 20 380 l S 20 380 m 20 20 l S\n";
    let content = two() + &length("75", 60.0, 200.0, 150.0) + frame;
    let (sin, cos) = degrees.to_radians().sin_cos();
    let quarter = (degrees / 90.0).round() as i64;
    let (box_, x, y) = match quarter {
        0 => ("0 0 600 400", 0.0, 0.0),
        1 => ("0 0 400 600", HIGH, 0.0),
        2 => ("0 0 600 400", WIDE, HIGH),
        _ => ("0 0 400 600", 0.0, WIDE),
    };
    Sheet {
        content: format!(
            "{cos:.7} {sin:.7} {:.7} {cos:.7} {x} {y} cm\n{content}",
            -sin
        ),
        box_,
        ..Sheet::default()
    }
}

fn upright(sheet: &Sheet) -> (Page, Option<Turn>) {
    Drawing::open(sheet.bytes())
        .unwrap()
        .read_upright(0)
        .unwrap()
}

/// Each size with its ends, to a point of the page.
fn sizes(page: &Page) -> Vec<(String, Option<bool>, Vec<[f64; 2]>)> {
    let all = page.sizes().unwrap().sizes;
    let mut all: Vec<_> = all
        .into_iter()
        .map(|s| (s.text, s.fits, s.points))
        .collect();
    all.sort_by(|a, b| a.0.cmp(&b.0));
    all
}

#[test]
fn an_upright_sheet_stays_as_it_is() {
    let (page, turn) = upright(&turned(0.0));
    assert_eq!(turn, None);
    assert_eq!((page.width, page.height), (WIDE, HIGH));
}

#[test]
fn a_sheet_that_lies_is_the_same_as_the_upright_one() {
    let right = sizes(&upright(&turned(0.0)).0);
    assert_eq!(right.len(), 3);
    for (degrees, quarters) in [
        (90.0, 1),
        (180.0, 2),
        (270.0, 3),
        (1.5, 0),
        (-2.0, 0),
        (91.0, 1),
    ] {
        let (page, turn) = upright(&turned(degrees));
        let turn = turn.unwrap();
        assert_eq!(turn.quarters, quarters, "{degrees}");
        let off = degrees - (degrees / 90.0f64).round() * 90.0;
        assert!(
            (turn.askew.to_degrees() - off).abs() < 0.02,
            "{degrees}: {turn:?}"
        );
        let got = sizes(&page);
        assert_eq!(got.len(), 3, "{degrees}");
        // A page that is askew is larger when it stands upright: all places move together.
        let by = [0, 1].map(|k| got[0].2[0][k] - right[0].2[0][k]);
        for (a, b) in got.iter().zip(&right) {
            assert_eq!((&a.0, a.1), (&b.0, Some(true)), "{degrees}");
            for (p, q) in a.2.iter().zip(&b.2) {
                let near = (0..2).all(|k| (p[k] - q[k] - by[k]).abs() < 0.2);
                assert!(near, "{degrees}: {p:?}, {q:?}");
            }
        }
    }
}

#[test]
fn what_nobody_can_be_sure_of_is_not_turned() {
    // Half of the letters lie one way and half another way.
    let mut half = turned(90.0);
    for i in 0..4 {
        let x = 300 + 20 * i;
        half.content += &format!("BT /F1 10 Tf 0 1 -1 0 {x} 80 Tm (LETTERS THAT LIE) Tj ET\n");
    }
    assert_eq!(upright(&half).1, None);
    // Slanted lines, and letters that are level.
    let mut slanted = turned(0.0);
    slanted.content = text("ALL DIMENSIONS IN MM", 60.0, 60.0);
    for i in 0..5 {
        slanted.content += &format!("50 {} m 550 {} l S\n", 100 + 40 * i, 110 + 40 * i);
    }
    assert_eq!(upright(&slanted).1, None);
    // More than a sheet lies askew by accident.
    assert_eq!(upright(&turned(8.0)).1, None);
}
