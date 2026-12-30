//! What no drawing has ends with a clear message, and never in a factor of nothing or in a search without an end.
//! Provenance: original; the parts are made up here.

mod made;

use made::{plate, sheet};
use pdf2sc_measured::{Edges, Known, Lines, Refused, Sheet, Unit, Way, find};

fn refused(sheet: Sheet) -> Option<Refused> {
    find(&plate(1.0, 1.0, 1.0), &sheet).err()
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

#[test]
fn a_scale_a_page_or_a_frame_that_no_drawing_has_is_refused() {
    for scale in [0.0, -1.0, f64::NAN, f64::INFINITY, 1e-9] {
        let bad = Sheet {
            scale: Some(scale),
            ..sheet(1.0)
        };
        assert_eq!(refused(bad), Some(Refused::BadTitle), "{scale}");
    }
    for side in [0.0, -210.0, f64::NAN, 1e9] {
        let frame = Sheet {
            frame: Some([267.0, side]),
            ..sheet(1.0)
        };
        assert_eq!(refused(frame), Some(Refused::BadTitle), "frame {side}");
        let paper = Sheet {
            paper: Some([side, 210.0]),
            ..sheet(1.0)
        };
        assert_eq!(refused(paper), Some(Refused::BadTitle), "paper {side}");
    }
}

#[test]
fn a_typed_size_that_cannot_be_is_refused_and_asked_again() {
    for (long, is) in [
        (80.0, 0.0),
        (80.0, -80.0),
        (80.0, f64::NAN),
        (80.0, 1e-300),
        (0.0, 80.0),
        (f64::INFINITY, 80.0),
    ] {
        let known = Known {
            way: Way::Across,
            long,
            is,
            unit: Unit::Mm,
        };
        let bad = Sheet {
            known: Some(known),
            ..sheet(1.0)
        };
        assert_eq!(refused(bad), Some(Refused::BadKnown), "{long} {is}");
    }
    assert!(Refused::BadKnown.to_string().ends_with("Type it again."));
}

#[test]
fn many_rows_that_are_each_short_enough_are_too_much_together() {
    let row = Edges {
        way: Way::Across,
        at: (0..60).map(f64::from).collect(),
    };
    let lines = Lines {
        edges: vec![row; 40],
        error: 0.01,
        ..Lines::default()
    };
    assert_eq!(find(&lines, &sheet(1.0)), Err(Refused::TooMuch));
}
