//! A count whose equal places lie side by side, so that two of them share an end that has no size yet (#91): stairs, along the
//! paper and up it, and ribs with gaps between them (#157). The first form with a total width stopped the whole plugin.
//! Provenance: original code.

mod common;

use common::{asked, built, draw, lines_of, rectangle, sheet, size, told};
use serde_json::{Value, json};

type P = [f64; 2];

const EACH: f64 = 20.0;
const RISE: f64 = 10.0;

fn long(file: &mut Value, mm: f64, a: P, b: P) -> usize {
    size(file, "length", mm, &[a, b], None)
}

/// Stairs, 5 points for a mm: each step 20 long and 10 high, 15 deep. Only the total width and the thickness have a size.
fn stairs(steps: usize, flipped: bool) -> Value {
    let mut file = sheet();
    let wide = EACH * steps as f64;
    let x = |mm: f64| 200.0 + 5.0 * if flipped { wide - mm } else { mm };
    let y = |mm: f64| 500.0 - 5.0 * mm;
    let mut outline = vec![[x(wide), y(0.0)], [x(0.0), y(0.0)]];
    for i in 0..steps {
        let high = y(RISE * (i + 1) as f64);
        outline.push([x(EACH * i as f64), high]);
        outline.push([x(EACH * (i + 1) as f64), high]);
    }
    let mut edges = lines_of(&outline);
    let right = 200.0 + 5.0 * wide;
    edges.extend(rectangle(200.0, 200.0, right, 275.0));
    edges.extend(
        (1..steps)
            .map(|i| x(EACH * i as f64))
            .map(|x| [x, 200.0, x, 275.0]),
    );
    draw(&mut file, 1.4, "none", &edges, &[]);
    long(&mut file, wide, [200.0, 560.0], [right, 560.0]);
    long(
        &mut file,
        15.0,
        [right + 20.0, 200.0],
        [right + 20.0, 275.0],
    );
    file
}

/// The length of one step, from its left end on the page, with a count.
fn along(file: &mut Value, step: usize, count: usize) {
    let from = 200.0 + 5.0 * EACH * step as f64;
    let n = long(file, EACH, [from, 520.0], [from + 5.0 * EACH, 520.0]);
    file["dimensions"][n]["count"] = json!(count);
}

/// The height of each step from the floor.
fn heights(file: &mut Value, steps: usize) {
    for i in 1..=steps {
        let (mm, at) = (RISE * i as f64, 700.0 + 20.0 * i as f64);
        long(file, mm, [at, 500.0], [at, 500.0 - 5.0 * mm]);
    }
}

#[test]
fn equal_steps_that_share_an_end_are_built() {
    for steps in [3, 4] {
        for flipped in [false, true] {
            for at in 0..steps {
                let mut file = stairs(steps, flipped);
                heights(&mut file, steps);
                asked(&file, "a place without a size");
                along(&mut file, at, steps);
                // The tallest step stands between two walls like a rib, and there is one such: so it counts as a side.
                let what = if at == if flipped { 0 } else { steps - 1 } {
                    "straight sides of the outline"
                } else {
                    "places"
                };
                let words = format!("counts for {steps} equal {what} of the front view");
                built(&file, &words);
                assert_eq!(told(&file).matches(&words).count(), 1);
            }
        }
    }
}

#[test]
fn a_total_or_a_count_that_does_not_fit_is_a_question() {
    let mut file = stairs(3, false);
    heights(&mut file, 3);
    along(&mut file, 0, 3);
    let mut other = file.clone();
    other["dimensions"][0]["value"] = json!(61.0);
    asked(&other, "do not add up");
    for count in [2, 4] {
        file["dimensions"][5]["count"] = json!(count);
        asked(&file, &format!("{count} times, and 3 in the front view"));
    }
}

#[test]
fn equal_steps_up_the_paper_are_built_too() {
    for flipped in [false, true] {
        for at in 0..3 {
            let mut file = stairs(3, flipped);
            along(&mut file, 1, 3);
            long(&mut file, 30.0, [740.0, 500.0], [740.0, 350.0]);
            asked(&file, "a place without a size");
            let from = 500.0 - 5.0 * RISE * at as f64;
            let n = long(&mut file, RISE, [720.0, from], [720.0, from - 50.0]);
            file["dimensions"][n]["count"] = json!(3);
            // The lowest step lies between the floor and its own top, like a rib.
            let what = if at == 0 {
                "straight sides of the outline"
            } else {
                "places"
            };
            let words = format!("counts for 3 equal {what} of the front view");
            built(&file, &words);
        }
    }
}

/// A block 15 deep, 5 points for a mm: its outline in mm, and the view from above with a line at each of its corners.
fn block(outline: &[P]) -> Value {
    let mut file = sheet();
    let x = |mm: f64| 200.0 + 5.0 * mm;
    let page: Vec<P> = outline
        .iter()
        .map(|p| [x(p[0]), 500.0 - 5.0 * p[1]])
        .collect();
    let mut edges = lines_of(&page);
    let mut across: Vec<f64> = page.iter().map(|p| p[0]).collect();
    across.sort_by(f64::total_cmp);
    across.dedup();
    let right = across[across.len() - 1];
    edges.extend(rectangle(200.0, 200.0, right, 275.0));
    let inside = &across[1..across.len() - 1];
    edges.extend(inside.iter().map(|x| [*x, 200.0, *x, 275.0]));
    draw(&mut file, 1.4, "none", &edges, &[]);
    let wide = (right - 200.0) / 5.0;
    long(&mut file, wide, [200.0, 560.0], [right, 560.0]);
    let at = right + 20.0;
    long(&mut file, 15.0, [at, 200.0], [at, 275.0]);
    for (i, mm) in [10.0, 30.0].into_iter().enumerate() {
        let at = 700.0 + 20.0 * i as f64;
        long(&mut file, mm, [at, 500.0], [at, 500.0 - 5.0 * mm]);
    }
    file
}

/// 12 mm with a count, at the place so many times 12 mm from the left end.
fn twelve(mut file: Value, place: usize, count: usize) -> Value {
    let from = 200.0 + 60.0 * place as f64;
    let n = long(&mut file, 12.0, [from, 520.0], [from + 60.0, 520.0]);
    file["dimensions"][n]["count"] = json!(count);
    file
}

#[test]
fn a_count_over_ribs_and_gaps_is_taken_when_it_fits_all_of_them() {
    let mut outline = vec![[60.0, 0.0], [0.0, 0.0]];
    for i in 0..5 {
        let high = if i % 2 == 0 { 30.0 } else { 10.0 };
        outline.extend([i, i + 1].map(|n| [12.0 * n as f64, high]));
    }
    let comb = block(&outline);
    asked(&comb, "a place without a size");
    for place in 0..5 {
        let of_its_kind = if place % 2 == 0 { 3 } else { 2 };
        let words = "counts for 5 equal straight sides of the outline of the front view";
        built(&twelve(comb.clone(), place, 5), words);
        // The count of the ribs alone leaves the gaps open.
        asked(
            &twelve(comb.clone(), place, of_its_kind),
            "a place without a size",
        );
        for count in [4, 6] {
            let words = format!("{count} times, and {of_its_kind} in the front view");
            asked(&twelve(comb.clone(), place, count), &words);
        }
    }
}

#[test]
fn an_upper_and_a_lower_side_with_the_same_ends_are_one() {
    let mut file = stairs(1, false);
    heights(&mut file, 1);
    file["dimensions"][0]["count"] = json!(2);
    asked(&file, "2 times, and 1 in the front view");
}

#[test]
fn a_count_that_fits_two_kinds_of_places_is_a_question() {
    // A rib with a flat top, a gap, and a rib with a roof: two ribs, and two straight sides.
    let roof = [
        [24.0, 10.0],
        [24.0, 20.0],
        [30.0, 30.0],
        [36.0, 20.0],
        [36.0, 0.0],
    ];
    let mut outline = vec![[0.0, 0.0], [0.0, 30.0], [12.0, 30.0], [12.0, 10.0]];
    outline.extend(roof);
    let mut file = twelve(block(&outline), 0, 2);
    asked(&file, "a count that fits the equal ribs or gaps, and also");
    // The size for reference at the other rib gives its place, and then the count is not needed.
    long(&mut file, 6.0, [320.0, 540.0], [350.0, 540.0]);
    long(&mut file, 20.0, [740.0, 500.0], [740.0, 400.0]);
    let (from, to) = ([320.0, 520.0], [380.0, 520.0]);
    size(
        &mut file,
        "length",
        12.0,
        &[from, to],
        Some("for reference"),
    );
    built(&file, "is for reference only, and it is taken because");
}
