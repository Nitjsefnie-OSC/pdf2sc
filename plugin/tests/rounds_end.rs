//! A count and CENTERED at a place that only the outermost point of a round gives (#91, #92, #93): the plan is made, and it
//! always comes to an end.
//! Provenance: original code.

mod common;

use common::{asked, built, draw, rectangle, sheet, size, told};
use serde_json::{Value, json};
use std::f64::consts::{FRAC_PI_2, PI};

type P = [f64; 2];

fn long(file: &mut Value, mm: f64, a: P, b: P) {
    size(file, "length", mm, &[a, b], None);
}

/// A plate of 60 x 20 x 10 with a half round R10 on the middle of its top, 5 points for a mm. Its total width is not written.
/// Sizes: a flat place, from its end of the plate to the middle of the round, the height of the flat places, the thickness, and
/// the radius. `flipped`: from the right end and not from the left one.
fn bump(flipped: bool) -> Value {
    let mut file = sheet();
    let x = |mm: f64| 200.0 + 5.0 * if flipped { 60.0 - mm } else { mm };
    let mut edges = vec![
        [400.0, 400.0, 500.0, 400.0],
        [500.0, 400.0, 500.0, 500.0],
        [500.0, 500.0, 200.0, 500.0],
        [200.0, 500.0, 200.0, 400.0],
        [200.0, 400.0, 300.0, 400.0],
    ];
    edges.extend(rectangle(200.0, 200.0, 500.0, 250.0));
    edges.extend([300.0, 400.0].map(|x| [x, 200.0, x, 250.0]));
    draw(
        &mut file,
        1.4,
        "none",
        &edges,
        &[[350.0, 400.0, 50.0, PI, PI]],
    );
    long(&mut file, 20.0, [x(0.0), 520.0], [x(20.0), 520.0]);
    long(&mut file, 30.0, [x(0.0), 540.0], [x(30.0), 540.0]);
    long(&mut file, 20.0, [520.0, 400.0], [520.0, 500.0]);
    long(&mut file, 10.0, [520.0, 200.0], [520.0, 250.0]);
    let round = [[300.0, 400.0], [350.0, 350.0], [400.0, 400.0]];
    size(&mut file, "radius", 10.0, &round, None);
    file
}

#[test]
fn a_count_at_a_flat_place_beside_a_round_holds_for_the_other_one() {
    for flipped in [false, true] {
        let mut file = bump(flipped);
        asked(&file, "a place without a size");
        file["dimensions"][0]["count"] = json!(2);
        let words = "counts for 2 equal places of the front view";
        built(&file, words);
        assert_eq!(told(&file).matches(words).count(), 1);
        // The total width follows, and another one does not add up.
        for (mm, right) in [(60.0, true), (61.0, false)] {
            let mut other = file.clone();
            long(&mut other, mm, [200.0, 560.0], [500.0, 560.0]);
            if right {
                built(&other, "a plate of");
            } else {
                asked(&other, "do not add up");
            }
        }
        file["dimensions"][0]["count"] = json!(3);
        asked(&file, "3 times, and 2 in the front view");
    }
}

/// A plate of 60 x 20 x 10 with a round left end, whose middle has the size, and a window of 20 x 8 in the middle.
fn tongue() -> Value {
    let mut file = sheet();
    let mut edges = vec![
        [250.0, 400.0, 500.0, 400.0],
        [500.0, 400.0, 500.0, 500.0],
        [500.0, 500.0, 250.0, 500.0],
    ];
    edges.extend(rectangle(300.0, 430.0, 400.0, 470.0));
    edges.extend(rectangle(200.0, 200.0, 500.0, 250.0));
    let end = [250.0, 450.0, 50.0, FRAC_PI_2, PI];
    draw(&mut file, 1.4, "none", &edges, &[end]);
    let walls = [300.0, 400.0].map(|x| [x, 200.0, x, 250.0]);
    draw(&mut file, 0.7, "dash", &walls, &[]);
    long(&mut file, 20.0, [300.0, 520.0], [400.0, 520.0]);
    long(&mut file, 50.0, [250.0, 540.0], [500.0, 540.0]);
    long(&mut file, 8.0, [520.0, 430.0], [520.0, 470.0]);
    long(&mut file, 6.0, [520.0, 470.0], [520.0, 500.0]);
    long(&mut file, 10.0, [520.0, 200.0], [520.0, 250.0]);
    let round = [[250.0, 400.0], [200.0, 450.0], [250.0, 500.0]];
    size(&mut file, "radius", 10.0, &round, None);
    file
}

#[test]
fn centered_in_a_view_with_a_round_end_places_the_window() {
    let mut file = tongue();
    asked(&file, "a place without a size");
    file["dimensions"][0]["words"] = json!("CENTERED");
    let words = "is CENTERED: it lies evenly about the middle";
    built(&file, words);
    assert_eq!(told(&file).matches(words).count(), 1);
}
