//! The finder on small made-up sheets, one answer each: when it is sure, when it asks, and what it can never see.
//! Provenance: original; the parts are made up here.

use pdf2sc_measured::{
    By, Doubt, Edges, Found, Known, Lines, Refused, Round, Sheet, Unit, find, named,
};

const A4: [f64; 2] = [297.0, 210.0];
/// The usual frame of an A4 sheet that lies: 20 mm free at the left, 10 mm elsewhere.
const A4_FRAME: [f64; 2] = [267.0, 190.0];

/// A plate 80 x 50 x 8 with two holes of 6, or the same numbers in another unit: `one` mm for each, drawn at `k`.
fn plate(one: f64, k: f64, stretch: f64) -> Lines {
    let across = |places: &[f64]| places.iter().map(|p| 30.0 + p * one * k).collect();
    let up = |places: &[f64]| {
        places
            .iter()
            .map(|p| 40.0 + p * one * k * stretch)
            .collect()
    };
    Lines {
        edges: vec![
            Edges {
                way: pdf2sc_measured::Way::Across,
                at: across(&[0.0, 80.0, 10.0, 70.0]),
            },
            Edges {
                way: pdf2sc_measured::Way::Up,
                at: up(&[0.0, 50.0, 10.0, 40.0]),
            },
            Edges {
                way: pdf2sc_measured::Way::Across,
                at: across(&[100.0, 108.0]),
            },
        ],
        rounds: vec![
            Round {
                wide: 6.0 * one * k,
                high: 6.0 * one * k * stretch,
                arc: false
            };
            2
        ],
        error: 0.01,
        ..Lines::default()
    }
}

fn sheet(print: f64) -> Sheet {
    Sheet {
        unit: Some(Unit::Mm),
        scale: Some(1.0),
        paper: Some(A4),
        frame: Some(A4_FRAME.map(|side| side * print)),
        ..Sheet::default()
    }
}

fn doubts(found: &Found) -> Vec<Doubt> {
    named(&found.factor).collect()
}

fn near(a: f64, b: f64) -> bool {
    (a / b - 1.0).abs() < 2e-3
}

fn found(lines: &Lines, sheet: &Sheet) -> Found {
    find(lines, sheet).unwrap()
}

#[test]
fn a_page_as_it_was_drawn_is_sure_and_each_length_is_its_neat_number() {
    let found = found(&plate(1.0, 1.0, 1.0), &sheet(1.0));
    assert!(found.is_sure(), "{:?}", doubts(&found));
    assert!(near(found.factor.value().k, 1.0));
    assert_eq!(found.by, By::Frame);
    assert_eq!(found.paper, Some("A4"));
    let neat: Vec<f64> = found.sizes.iter().filter_map(|s| s.neat).collect();
    assert_eq!(neat.len(), found.sizes.len());
    // One size for each edge, to the edge that gives the plainest number: a chain that places them all.
    assert!(
        neat.contains(&50.0) && neat.contains(&10.0) && neat.contains(&8.0) && neat.contains(&6.0)
    );
}

#[test]
fn a_page_that_was_printed_to_fit_is_found_with_its_factor() {
    let found = found(&plate(1.0, 0.97, 1.0), &sheet(0.97));
    assert!(found.is_sure(), "{:?}", doubts(&found));
    assert!(near(found.factor.value().k, 0.97));
    assert!(near(found.print.unwrap(), 0.97));
    assert!(found.round);
}

#[test]
fn without_a_scale_it_is_a_question_and_the_true_factor_is_among_the_answers() {
    let found = found(
        &plate(1.0, 0.97, 1.0),
        &Sheet {
            scale: None,
            ..sheet(0.97)
        },
    );
    assert!(!found.is_sure());
    assert!(doubts(&found).contains(&Doubt::ScaleNotNamed));
    assert!(doubts(&found).contains(&Doubt::DoubleOrHalf));
    assert!(
        (found.factor.value().k - 1.0).abs() < 1e-9 && !found.round,
        "nothing names a scale, so the paper is taken as it is"
    );
    let all = found.factor.others().iter();
    assert!(all.clone().any(|f| near(f.k, 0.97)));
    assert!(
        all.clone().any(|f| near(f.k, 0.97 * 2.0)),
        "the half of each length is as round"
    );
}

#[test]
fn without_any_witness_the_paper_is_taken_as_it_is_in_mm() {
    // Sixteenths of an inch, printed at 0.93: the lengths say so, and a text on such a sheet is read in inches.
    let inches = [0.0, 0.4375, 1.3125, 2.0625, 3.6875, 5.1875];
    let lines = Lines {
        edges: vec![Edges {
            way: pdf2sc_measured::Way::Across,
            at: inches.map(|p| p * 25.4 * 0.93).to_vec(),
        }],
        error: 0.01,
        ..Lines::default()
    };
    let found = found(&lines, &Sheet::default());
    assert_eq!(found.texts_in, Unit::Inch);
    assert!(!found.is_sure() && !found.unit.is_sure());
    assert!((found.factor.value().k - 1.0).abs() < 1e-9);
    assert_eq!(*found.unit.value(), Unit::Mm);
    assert!(!found.sizes.is_empty() && found.sizes.iter().all(|s| s.neat.is_none()));
}

#[test]
fn without_a_frame_a_stated_scale_is_taken_and_not_sure() {
    let found = found(
        &plate(1.0, 1.0, 1.0),
        &Sheet {
            frame: None,
            ..sheet(1.0)
        },
    );
    assert!(!found.is_sure());
    assert!(doubts(&found).contains(&Doubt::NoFrame));
    assert!(
        near(found.factor.value().k, 1.0),
        "the first guess is the page as it was drawn"
    );
}

#[test]
fn a_frame_that_is_also_the_half_of_a_larger_paper_is_a_question() {
    // Letter with a quarter inch free is exactly half of ANSI C with half an inch free.
    let letter = Sheet {
        unit: Some(Unit::Inch),
        scale: Some(1.0),
        paper: Some([279.4, 215.9]),
        frame: Some([266.7, 203.2]),
        ..Sheet::default()
    };
    let found = found(&plate(2.54, 1.0, 1.0), &letter);
    assert!(!found.is_sure());
    assert!(doubts(&found).contains(&Doubt::PaperNotClear));
}

#[test]
fn a_scale_that_would_make_half_mm_of_whole_mm_is_noticed() {
    // Drawn 1:1, and the title block says 2:1: 25, 15 and 7 would be 12.5, 7.5 and 3.5.
    let lines = Lines {
        edges: vec![Edges {
            way: pdf2sc_measured::Way::Across,
            at: vec![0.0, 25.0, 40.0, 47.0, 82.0],
        }],
        lone: [15.0, 7.0, 21.0]
            .map(|long| pdf2sc_measured::Lone {
                way: pdf2sc_measured::Way::Up,
                long,
            })
            .to_vec(),
        error: 0.01,
        ..Lines::default()
    };
    let found = found(
        &lines,
        &Sheet {
            scale: Some(2.0),
            ..sheet(1.0)
        },
    );
    assert!(!found.is_sure());
    assert!(doubts(&found).contains(&Doubt::ScaleAgainstLines));
    assert!(
        near(found.factor.value().k, 1.0),
        "the first guess is where the lengths are plain"
    );
}

#[test]
fn a_scale_that_lies_towards_larger_numbers_cannot_be_seen() {
    // Drawn 1:1, and the title block says 1:2: 160, 100 and 16 are as round as 80, 50 and 8. No reader of lines can know.
    let found = found(
        &plate(1.0, 1.0, 1.0),
        &Sheet {
            scale: Some(0.5),
            ..sheet(1.0)
        },
    );
    assert!(found.is_sure());
    assert!(near(found.factor.value().k, 0.5));
}

#[test]
fn one_typed_size_settles_it() {
    let lines = plate(1.0, 0.97, 1.0);
    let known = Known {
        long: 80.0 * 0.97,
        is: 80.0,
        unit: Unit::Mm,
    };
    let found = found(
        &lines,
        &Sheet {
            known: Some(known),
            ..Sheet::default()
        },
    );
    assert!(found.is_sure(), "{:?}", doubts(&found));
    assert_eq!(found.by, By::Known);
    assert!(near(found.factor.value().k, 0.97));
}

#[test]
fn one_typed_size_is_not_enough_when_nothing_shows_that_the_page_is_level() {
    let mut lines = plate(1.0, 0.97, 1.0);
    lines.rounds.clear();
    let known = Known {
        long: 80.0 * 0.97,
        is: 80.0,
        unit: Unit::Mm,
    };
    let found = found(
        &lines,
        &Sheet {
            known: Some(known),
            ..Sheet::default()
        },
    );
    assert!(!found.is_sure());
    assert_eq!(doubts(&found), vec![Doubt::StretchNotClear]);
    assert!(near(found.factor.value().k, 0.97));
}

#[test]
fn a_typed_size_on_a_short_line_of_a_coarse_scan_is_not_enough() {
    let lines = Lines {
        error: 0.25,
        ..plate(1.0, 0.97, 1.0)
    };
    let known = Known {
        long: 8.0 * 0.97,
        is: 8.0,
        unit: Unit::Mm,
    };
    let found = found(
        &lines,
        &Sheet {
            known: Some(known),
            ..Sheet::default()
        },
    );
    assert!(!found.is_sure());
    assert!(doubts(&found).contains(&Doubt::KnownTooShort));
}

#[test]
fn a_scanner_that_stretches_is_seen_by_the_circles() {
    let stretched = Sheet {
        frame: Some([A4_FRAME[0], A4_FRAME[1] * 1.02]),
        paper: Some([297.0, 214.2]),
        ..sheet(1.0)
    };
    let found = found(&plate(1.0, 1.0, 1.02), &stretched);
    assert!(near(found.stretch, 1.02), "{}", found.stretch);
    assert!(found.is_sure(), "{:?}", doubts(&found));
    assert!(near(found.factor.value().k, 1.0));
}

#[test]
fn the_unit_is_found_when_the_other_one_is_clearly_worse() {
    let letter = Sheet {
        scale: Some(1.0),
        paper: Some([279.4, 215.9]),
        frame: Some([254.0, 190.5]),
        ..Sheet::default()
    };
    // 0.8 x 0.5 x 0.08 in with holes of 0.06 in, drawn ten times as large: tenths of an inch, and no round mm.
    let found = found(
        &plate(0.254, 1.0, 1.0),
        &Sheet {
            scale: Some(10.0),
            ..letter
        },
    );
    assert_eq!(*found.unit.value(), Unit::Inch);
    assert!(found.unit.is_sure());
}

#[test]
fn lengths_that_are_not_round_are_a_question_also_on_a_page_as_it_was_drawn() {
    let lines = Lines {
        edges: vec![Edges {
            way: pdf2sc_measured::Way::Across,
            at: vec![0.0, 23.37, 61.82, 88.19],
        }],
        lone: [17.43, 9.61]
            .map(|long| pdf2sc_measured::Lone {
                way: pdf2sc_measured::Way::Up,
                long,
            })
            .to_vec(),
        error: 0.01,
        ..Lines::default()
    };
    // The frame and the title block say 1:1 as drawn, and no length confirms it: a frame can look like that by chance.
    let found = found(&lines, &sheet(1.0));
    assert!(!found.is_sure());
    assert_eq!(doubts(&found), vec![Doubt::NotRound]);
    assert!(!found.round);
    assert!(
        (found.factor.value().k - 1.0).abs() < 1e-9,
        "the first guess is what the witnesses say"
    );
    assert!(
        found
            .sizes
            .iter()
            .all(|s| s.unit == Unit::Mm && s.neat.is_none())
    );
    assert!(
        found
            .sizes
            .iter()
            .any(|s| (s.measured - 17.43).abs() < 0.02)
    );
}

#[test]
fn a_stated_scale_alone_is_sure_only_when_that_is_switched_on() {
    let no_frame = Sheet {
        frame: None,
        ..sheet(0.97)
    };
    assert!(!found(&plate(1.0, 0.97, 1.0), &no_frame).is_sure());
    let trusting = found(
        &plate(1.0, 0.97, 1.0),
        &Sheet {
            trust_fit: true,
            ..no_frame
        },
    );
    assert!(trusting.is_sure());
    assert_eq!(trusting.by, By::Fit);
    assert!(near(trusting.factor.value().k, 0.97));
}

#[test]
fn a_broken_sheet_ends_with_a_clear_message() {
    let mut lines = plate(1.0, 1.0, 1.0);
    lines.edges[0].at[1] = f64::NAN;
    assert_eq!(find(&lines, &sheet(1.0)), Err(Refused::NoNumber));
    let mut lines = plate(1.0, 1.0, 1.0);
    lines.edges[0].at = vec![1.0; 500];
    assert_eq!(find(&lines, &sheet(1.0)), Err(Refused::TooMuch));
    let lines = Lines {
        error: 0.0,
        ..plate(1.0, 1.0, 1.0)
    };
    assert_eq!(find(&lines, &sheet(1.0)), Err(Refused::NoError));
    let nothing = Lines {
        error: 0.1,
        ..Lines::default()
    };
    assert_eq!(find(&nothing, &sheet(1.0)), Err(Refused::Nothing));
    assert!(Refused::Nothing.to_string().ends_with('.'));
}
