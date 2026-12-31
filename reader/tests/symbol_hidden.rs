//! A tapered pin seen from its wide end has the shape of the projection symbol, but its small circle is hidden and drawn in
//! dashes: read as a symbol it says the wrong way, on a PDF and on pictures (#360). Original code.
#![cfg(feature = "picture")]

mod common;
#[path = "common/pictures.rs"]
mod pictures;

use common::symbol::{LAYOUTS, Layout, PENS, SIZES, hidden_sheet};
use pictures::{QUALITIES, read_as};

/// Points: dash and gap of hidden lines, from dashes twice as long as their gaps to dashes that are more than four times as long as their gaps.
const DASHES: [[f64; 2]; 3] = [[3.0, 1.5], [4.0, 1.0], [6.0, 1.3]];

#[test]
fn a_hidden_small_circle_is_no_symbol_on_pictures() {
    // One layout with the narrow end near the circles, and one with the wide end; the dashes that were read most often.
    let few = |l: &Layout| ["right-narrow", "below-wide"].contains(&l.name);
    none_is_read(LAYOUTS.into_iter().filter(few), &DASHES[1..]);
}

#[test]
#[ignore = "all 1,728 cases, some minutes: cargo test --release --all-features --test symbol_hidden -- --ignored"]
fn no_hidden_small_circle_at_all_is_a_symbol() {
    none_is_read(LAYOUTS.into_iter(), &DASHES);
}

fn none_is_read(layouts: impl Iterator<Item = Layout>, dashes: &[[f64; 2]]) {
    let mut cases = Vec::new();
    for layout in layouts {
        for (pen_name, pen) in PENS {
            for (size, radius) in SIZES {
                for middle in [false, true] {
                    for &dash in dashes {
                        let name = format!("{}/{pen_name}/{size}/{middle}/{dash:?}", layout.name);
                        let sheet = hidden_sheet(layout, radius, pen, middle, dash);
                        cases.push((name, sheet.bytes()));
                    }
                }
            }
        }
    }
    let wrong: Vec<String> = std::thread::scope(|scope| {
        let parts = cases.chunks(cases.len().div_ceil(3));
        let all: Vec<_> = parts
            .map(|part| {
                scope.spawn(move || {
                    let mut out = Vec::new();
                    for (name, pdf) in part {
                        for q in QUALITIES {
                            if let Some(says) = read_as(pdf, q).projection() {
                                out.push(format!("{name} [{}] {says}", q.name()));
                            }
                        }
                    }
                    out
                })
            })
            .collect();
        all.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    let count = cases.len() * QUALITIES.len();
    assert!(
        wrong.is_empty(),
        "{} of {count} read as a symbol:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}
