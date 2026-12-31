//! Before it saves views and sizes instead of a part, the page says what does not move or does not agree in the sketches (#359),
//! as the importer does in its report.
//! Provenance: original code.

#[path = "../../tests/common/mod.rs"]
mod common;

use common::sheet::{Drawing, across, box_of, down};
use pdf2sc_page::make::look;
use serde_json::{Value, json};

/// Three steps, 4 points for a mm, whose whole length has this number, and it comes last. The second view stands in no line with
/// them, so there is no part.
fn steps(whole: f64) -> Drawing {
    let corners = [
        [0.0, 0.0],
        [84.0, 0.0],
        [84.0, 15.0],
        [52.0, 15.0],
        [52.0, 28.0],
        [22.0, 28.0],
        [22.0, 40.0],
        [0.0, 40.0],
    ];
    let at = corners.map(|[x, y]: [f64; 2]| [100.0 + 4.0 * x, 300.0 - 4.0 * y]);
    let next = at.iter().cycle().skip(1);
    let mut solid: Vec<[f64; 4]> = at
        .iter()
        .zip(next)
        .map(|(a, b)| [a[0], a[1], b[0], b[1]])
        .collect();
    solid.extend(box_of(520.0, 330.0, 580.0, 420.0));
    let wide =
        |value, from: f64, to: f64| across(value, 100.0 + 4.0 * from, 100.0 + 4.0 * to, 320.0);
    let high = |value: f64| down(value, 300.0 - 4.0 * value, 300.0, 70.0);
    Drawing {
        solid,
        sizes: vec![
            wide(22.0, 0.0, 22.0),
            wide(30.0, 22.0, 52.0),
            wide(32.0, 52.0, 84.0),
            high(40.0),
            high(15.0),
            high(28.0),
            wide(whole, 0.0, 84.0),
        ],
        ..Drawing::new()
    }
}

/// The rows that the page shows.
fn told(sheet: &Drawing) -> Vec<String> {
    let asked = json!({"file": sheet.file(), "not_a_plate": true}).to_string();
    let said = look(asked.as_bytes());
    assert_eq!(said["state"], "cannot", "{said}");
    let rows = said["instead"]["told"].as_array().into_iter().flatten();
    let both = |row: &Value| {
        let text = |i: usize| row[i].as_str().map(String::from);
        text(1).filter(|more| !more.is_empty()).and(text(0))
    };
    rows.filter_map(both).collect()
}

/// It fits its own line within 1 %, so nothing else on the page asks about it.
#[test]
fn a_whole_length_that_is_not_the_sum_is_named_before_the_save() {
    let wrong = told(&steps(84.5));
    let row = "Check 84.5 mm: the sketch has 84 mm there";
    assert!(wrong.iter().any(|r| r == row), "{wrong:?}");
    let right = told(&steps(84.0));
    let row = "A change of 84 mm moves nothing: the others say it";
    assert!(right.iter().any(|r| r == row), "{right:?}");
    assert!(!right.iter().any(|r| r.starts_with("Check")), "{right:?}");
}

#[test]
fn a_view_that_no_size_moves_is_named_before_the_save() {
    let rows = told(&steps(84.0));
    let row = "View 2 has no dimension: it stays when a size is changed";
    assert!(rows.iter().any(|r| r == row), "{rows:?}");
}

/// The only size of the second view is wrong, so the view has no dimension: both are said.
#[test]
fn a_wrong_size_that_is_alone_in_its_view_is_named_before_the_save() {
    let front = box_of(100.0, 100.0, 420.0, 260.0);
    let right = box_of(500.0, 100.0, 580.0, 260.0);
    let sheet = Drawing {
        solid: [front, right].concat(),
        sizes: vec![
            across(80.0, 100.0, 420.0, 80.0),
            down(40.0, 100.0, 260.0, 60.0),
            across(25.0, 500.0, 580.0, 80.0),
        ],
        ..Drawing::new()
    };
    let rows = [
        "View 2 has no dimension: it stays when a size is changed",
        "25 mm is only in Parameters: it has no place in a sketch",
    ];
    assert_eq!(told(&sheet), rows);
}
