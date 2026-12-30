//! One size that a person types: it names the factor, whichever way its line runs, and what speaks against it is said.
//! Provenance: original; the parts are made up here.

mod made;

use made::{doubts, found, near, plate, sheet};
use pdf2sc_measured::{By, Doubt, Edges, Found, Known, Lines, Of, Sheet, Unit, Way, say};

fn known(way: Way, long: f64, is: f64) -> Option<Known> {
    let unit = Unit::Mm;
    Some(Known {
        way,
        long,
        is,
        unit,
    })
}

fn only(known: Option<Known>) -> Sheet {
    Sheet {
        known,
        ..Sheet::default()
    }
}

#[test]
fn one_typed_size_settles_it() {
    let typed = only(known(Way::Across, 80.0 * 0.97, 80.0));
    let found = found(&plate(1.0, 0.97, 1.0), &typed);
    assert!(found.is_sure(), "{:?}", doubts(&found));
    assert_eq!(found.by, By::Known);
    assert!(near(found.factor.value().k, 0.97));
}

#[test]
fn one_typed_size_is_not_enough_when_nothing_shows_that_the_page_is_level() {
    let mut lines = plate(1.0, 0.97, 1.0);
    lines.rounds.clear();
    let found = found(&lines, &only(known(Way::Across, 80.0 * 0.97, 80.0)));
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
    let found = found(&lines, &only(known(Way::Across, 8.0 * 0.97, 8.0)));
    assert!(!found.is_sure());
    assert!(doubts(&found).contains(&Doubt::KnownTooShort));
}

/// What the lines measure for the edges that run up.
fn heights(found: &Found) -> Vec<f64> {
    let up = |of: Of| matches!(of, Of::Edge { group: 1, .. });
    let all = found.sizes.iter().filter(|s| up(s.of));
    all.map(|s| s.measured).collect()
}

#[test]
fn a_typed_height_on_a_stretched_page_comes_back_as_it_was_typed() {
    // The plate 80 x 50, and its circles show that the page is 1.02 longer up.
    let lines = plate(1.0, 1.0, 1.02);
    let by_height = found(&lines, &only(known(Way::Up, 51.0, 50.0)));
    assert!(by_height.is_sure(), "{:?}", doubts(&by_height));
    assert!(near(by_height.stretch, 1.02));
    assert!(near(by_height.factor.value().k, 1.0));
    let up = heights(&by_height);
    assert!(up.iter().any(|h| (h - 50.0).abs() < 0.05), "{up:?}");
    let by_width = found(&lines, &only(known(Way::Across, 80.0, 80.0)));
    assert!(by_width.is_sure());
    assert!(near(by_width.factor.value().k, by_height.factor.value().k));
}

#[test]
fn a_typed_height_is_levelled_also_where_too_few_lengths_could_speak_against_it() {
    // Only 80 x 50 and two circles: at a wrong factor no other one stands out, so it would be sure and wrong.
    let edges = |way: Way, long: f64| Edges {
        way,
        at: vec![0.0, long],
    };
    let lines = Lines {
        edges: vec![edges(Way::Across, 80.0), edges(Way::Up, 51.0)],
        ..plate(1.0, 1.0, 1.02)
    };
    let found = found(&lines, &only(known(Way::Up, 51.0, 50.0)));
    assert!(found.is_sure(), "{:?}", doubts(&found));
    assert!(near(found.factor.value().k, 1.0), "{:?}", found.factor);
    let up = heights(&found);
    assert!((up[0] - 50.0).abs() < 0.05, "{up:?}");
}

#[test]
fn a_typed_size_that_lies_aslant_on_a_stretched_page_stays_a_question() {
    let typed = only(known(Way::Free, 71.0, 70.0));
    let stretched = found(&plate(1.0, 1.0, 1.02), &typed);
    assert!(!stretched.is_sure());
    assert!(doubts(&stretched).contains(&Doubt::KnownAslant));
    let said = say(&stretched, &typed);
    let why = "the size of 70 mm that you typed lies aslant, and this page is longer one way than the other. Take one that runs straight across or up.";
    assert!(said.rows[0].contains(why), "{}", said.rows[0]);
    assert!(said.question.is_some());
    // On a level page it does not matter which way a line runs.
    let level = found(&plate(1.0, 1.0, 1.0), &only(known(Way::Free, 70.0, 70.0)));
    assert!(level.is_sure(), "{:?}", doubts(&level));
}

#[test]
fn a_typed_size_that_does_not_fit_the_lengths_is_named_and_not_the_title_block() {
    // The plate at 1:1, and 43 typed at its line of 50: 80, 10 and 8 would be 68.8, 8.6 and 6.88.
    let sheet = Sheet {
        known: known(Way::Up, 50.0, 43.0),
        ..sheet(1.0)
    };
    let found = found(&plate(1.0, 1.0, 1.0), &sheet);
    assert!(doubts(&found).contains(&Doubt::ScaleAgainstLines));
    let said = say(&found, &sheet);
    let why = "the size of 43 mm that you typed does not fit the lengths, which are round at another size. All sizes go by the size of 43 mm that you typed.";
    assert!(said.rows[0].ends_with(why), "{}", said.rows[0]);
    assert!(said.question.is_some());
}

#[test]
fn a_title_block_that_says_another_factor_than_the_typed_size_gets_a_row() {
    let rows = |is: f64, sheet: Sheet| {
        let sheet = Sheet {
            known: known(Way::Across, 80.0, is),
            ..sheet
        };
        let found = found(&plate(1.0, 1.0, 1.0), &sheet);
        assert!(found.is_sure(), "{:?}", doubts(&found));
        say(&found, &sheet).rows
    };
    // The half is as round, so only the title block speaks against it.
    let said = rows(40.0, sheet(1.0));
    assert_eq!(
        said,
        [
            "Measured from the lines: the sheet has no sizes. All of them go by the size of 40 mm that you typed.",
            "check this: by the scale 1:1 from the title block and the frame, the size that you typed would be about 80 mm, and not 40 mm. The size that you typed was taken.",
        ]
    );
    // Quiet when they agree.
    assert_eq!(rows(80.0, sheet(1.0)).len(), 1);
}
