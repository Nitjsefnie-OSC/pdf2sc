//! Small shapes in another pen or color than the edges (#361): holes, slots, steps, notches and bosses of 0.5 to 6 mm on the paper. What
//! the pen or the color leaves out of the part has to stand in the report, however small it is, or there is no part. Original code.

use crate::small_drawn_tests::{COLORS, Dice, Drawn, MM, SHAPES, Shape, Small};
use crate::small_plates_tests::{PLATES, Plate, Said, Way, said};
use std::collections::HashMap;

/// The reports of the plates without a small shape, each made once.
#[derive(Default)]
struct Plain(HashMap<(Plate, Way), Said>);

#[derive(Debug, PartialEq)]
enum Is {
    /// There is no part of the plate alone either.
    Nothing,
    NoPart(String),
    /// New rows in the report.
    Told(Vec<String>),
    /// A part with the same report as the plate alone.
    Silent,
}

impl Plain {
    fn look(&mut self, plate: Plate, how: Way, small: &[Small]) -> Is {
        let solid = plate.solid();
        let plain = self.0.entry((plate, how));
        let plain = plain.or_insert_with(|| said(plate.sheet(""), how, &solid));
        let Ok(plain) = plain else {
            return Is::Nothing;
        };
        let more: String = small.iter().map(|s| s.painted(plate.deep())).collect();
        let rows = match said(plate.sheet(&more), how, &solid) {
            Ok(rows) => rows,
            Err(why) => return Is::NoPart(why),
        };
        let is_new = |r: &&String| !plain.contains(r);
        let mut new: Vec<String> = rows.iter().filter(is_new).cloned().collect();
        if let Way::Painted(dots) = how
            && new.is_empty()
            && small.iter().all(|s| s.is_in_an_edge(dots))
        {
            // The row that each report about a picture has.
            let says_so = |r: &&String| r.contains("of two pixels or less");
            new = rows.iter().filter(says_so).cloned().collect();
        }
        if new.is_empty() {
            Is::Silent
        } else {
            Is::Told(new)
        }
    }
}

fn all_shapes(
    plates: &[Plate],
    how: &[Way],
    sizes: &[f64],
    widths: &[f64],
    colors: &[&'static str],
) -> Vec<String> {
    let mut plain = Plain::default();
    let mut wrong = Vec::new();
    for plate in plates.iter().copied() {
        for how in how {
            for shape in SHAPES {
                for size in sizes {
                    for width in widths {
                        for color in colors {
                            for drawn in [Drawn::Whole, Drawn::Broken, Drawn::Dashed] {
                                let small = Small {
                                    shape,
                                    at: [130.0, 215.0],
                                    size: size * MM,
                                    width: *width,
                                    color,
                                    drawn,
                                };
                                if plain.look(plate, *how, &[small]) == Is::Silent {
                                    wrong.push(format!("{plate:?} {how:?} {small:?}"));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    wrong
}

const PENS: [f64; 2] = [0.2, 1.0];

/// The square holes, slots and rounds that a review of #407 found left out without a row.
#[test]
fn a_small_hole_or_slot_in_another_pen_has_a_row() {
    let mut plain = Plain::default();
    let shapes = [
        (Shape::Square, 4.4),
        (Shape::Square, 5.8),
        (Shape::Square, 9.0),
        (Shape::Slot, 4.4),
        (Shape::Slot, 5.8),
        (Shape::Hole, 3.0),
    ];
    for plate in [Plate::Step, Plate::Across] {
        for (shape, size) in shapes {
            for width in PENS {
                let small = Small {
                    shape,
                    at: [130.0, 215.0],
                    size,
                    width,
                    color: COLORS[0],
                    drawn: Drawn::Whole,
                };
                let is = plain.look(plate, Way::Taken, &[small]);
                assert!(
                    matches!(is, Is::NoPart(_) | Is::Told(_)),
                    "{plate:?} {small:?} {is:?}"
                );
            }
        }
    }
}

#[test]
fn no_small_shape_is_lost_in_silence() {
    let ways = [Way::Pdf, Way::Taken];
    let wrong = all_shapes(&[Plate::Step], &ways, &[0.5, 3.0], &PENS[1..], &COLORS[..1]);
    assert!(wrong.is_empty(), "{}: {:#?}", wrong.len(), wrong);
}

#[test]
fn no_small_shape_on_a_picture_is_lost_in_silence() {
    let ways = [Way::Painted(100)];
    let wrong = all_shapes(&[Plate::Wide], &ways, &[0.5, 2.0], &PENS[1..], &COLORS[..1]);
    assert!(wrong.is_empty(), "{}: {:#?}", wrong.len(), wrong);
}

#[test]
fn small_shapes_by_chance_are_not_lost_in_silence() {
    let wrong = by_chance(60, 361, &[Way::Pdf, Way::Taken], false);
    assert!(wrong.is_empty(), "{}: {:#?}", wrong.len(), wrong);
}

/// `cargo test --release -p pdf2sc-importer --lib small_shapes_tests -- --ignored --nocapture`, and so for the next two.
#[test]
#[ignore = "takes minutes"]
fn all_small_shapes_in_a_pdf() {
    let wrong = all_shapes(
        &[Plate::Step, Plate::Across, Plate::Black, Plate::Wide],
        &[Way::Pdf, Way::Taken],
        &[0.5, 1.0, 2.0, 3.0, 6.0],
        &[0.2, 0.36, 1.0],
        &COLORS[..2],
    );
    assert!(wrong.is_empty(), "{}: {:#?}", wrong.len(), wrong);
}

#[test]
#[ignore = "takes minutes"]
fn all_small_shapes_on_a_picture() {
    let wrong = all_shapes(
        &[Plate::Wide, Plate::Blue],
        &[100, 200, 300].map(Way::Painted),
        &[0.5, 1.0, 2.0, 3.0, 6.0],
        &[0.36, 1.0],
        &COLORS[..2],
    );
    assert!(wrong.is_empty(), "{}: {:#?}", wrong.len(), wrong);
}

/// So many sheets with one or two small shapes, every other one with another pen: how each kind of sheet ends, and what was lost.
fn by_chance(many: usize, seed: u64, how: &[Way], show: bool) -> Vec<String> {
    let mut dice = Dice(seed);
    let mut plain = Plain::default();
    let mut wrong = Vec::new();
    let mut counts = std::collections::BTreeMap::new();
    for n in 0..many {
        let how = dice.pick(how);
        // The others give no part as painted pictures.
        let plate = match how {
            Way::Painted(_) => dice.pick(&PLATES[5..]),
            _ => dice.pick(&PLATES),
        };
        let count = dice.pick(&[1, 2]);
        let small: Vec<Small> = (0..count).map(|_| dice.small(plate, n % 2 == 1)).collect();
        let is = plain.look(plate, how, &small);
        let what = match &is {
            Is::Nothing => "nothing",
            Is::NoPart(_) => "no part",
            Is::Told(_) => "told",
            Is::Silent => "SILENT",
        };
        *counts.entry((format!("{how:?}"), what)).or_insert(0) += 1;
        if show {
            println!(
                "{n} {what} {plate:?} {how:?} {small:?} {}",
                match &is {
                    Is::Told(rows) => rows.join(" | "),
                    Is::NoPart(why) => why.clone(),
                    _ => String::new(),
                }
            );
        }
        if is == Is::Silent {
            wrong.push(format!("{n} {plate:?} {how:?} {small:?}"));
        }
    }
    println!("{counts:#?}");
    wrong
}

/// It prints what comes of each sheet.
#[test]
#[ignore = "takes minutes"]
fn many_small_shapes_by_chance() {
    let ways = [
        Way::Pdf,
        Way::Taken,
        Way::Pdf,
        Way::Taken,
        Way::Painted(100),
        Way::Painted(150),
        Way::Painted(200),
        Way::Painted(300),
    ];
    let wrong = by_chance(1200, 407, &ways, true);
    assert!(wrong.is_empty(), "{}: {:#?}", wrong.len(), wrong);
}
