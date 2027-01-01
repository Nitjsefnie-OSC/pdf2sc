//! Short strokes in the pen of the edges that can be a dash, a middle line or an edge (undecided.rs): a right part is never called
//! different for them, and what is proven stays as strict as on a sheet without them.
//! Provenance: original code.

mod dashed;

use dashed::{K, dashes, sheet, verdict};
use pdf2sc_check::check::words;
use pdf2sc_check::flat::Path;
use pdf2sc_check::geo::P2;
use pdf2sc_check::given::{Given, Kind, Place, Size, Stroke};
use pdf2sc_check::part::{Body, block, rod};
use pdf2sc_check::verdict::{Finding, State, Verdict, Weight};

const CHAINS: [[f64; 4]; 3] = [
    [10.0, 2.0, 2.0, 2.0],
    [12.0, 3.0, 3.0, 3.0],
    [8.0, 2.0, 1.0, 2.0],
];
/// Where the hole stands in the block of 90 x 40 x 50 mm.
const AT: P2 = [30.0, 20.0];

fn drilled(wide: f64) -> Vec<Body> {
    let hole = rod(2, AT, [wide, wide], 0.0, 50.0, true);
    vec![block(90.0, 40.0, 50.0), hole]
}

/// The middle of the hole in the view from above.
fn middle(given: &Given) -> P2 {
    let area = given.views[1].area;
    [area.left + K * AT[0], area.bottom - K * AT[1]]
}

/// The sheet of a block with one hole, whose middle lines are dashes of their own: `over` points over the circle and over the views.
fn with_middles(
    (drawn, part): (&[Body], &[Body]),
    wide: f64,
    (chain, over, pen): (&[f64], f64, f64),
) -> Given {
    let mut given = sheet(drawn, part, pen, true);
    let (c, out) = (middle(&given), K * wide / 2.0 + over);
    let line = |a: P2, b: P2| dashes(Path::Line { a, b }, pen, chain);
    let mut more = line([c[0] - out, c[1]], [c[0] + out, c[1]]);
    more.extend(line([c[0], c[1] - out], [c[0], c[1] + out]));
    for (view, at) in [(0, AT[0]), (2, AT[1])] {
        let a = given.views[view].area;
        let x = a.left + K * at;
        more.extend(line([x, a.top - over], [x, a.bottom + over]));
    }
    given.strokes.extend(more);
    given.sizes.push(Size {
        kind: Kind::Diameter,
        value: Some(wide),
        step: 0.1,
        count: 1,
        view: 1,
        place: Place::Round {
            middle: c,
            radius: K * wide / 2.0,
        },
        not_to_scale: false,
        words: format!("\u{d8}{wide}"),
    });
    given
}

/// Sentences that are false on the sheet of a right part, whatever their weight.
fn false_sentences(given: &Given, verdict: &Verdict) -> Vec<String> {
    let bad = |f: &&Finding| {
        let line = matches!(
            f,
            Finding::Line { .. } | Finding::Unsure { .. } | Finding::Dashes { .. }
        );
        line || f.weight() == Weight::Ask
    };
    let only = Verdict {
        findings: verdict.findings.iter().filter(bad).cloned().collect(),
        exact: verdict.exact,
    };
    words(given, &only)
}

fn wrong_in(diameters: impl Iterator<Item = f64>, overs: &[f64], pens: &[f64]) -> Vec<String> {
    let mut out = Vec::new();
    for wide in diameters {
        let bodies = drilled(wide);
        for chain in &CHAINS {
            for &over in overs {
                for &pen in pens {
                    let given = with_middles((&bodies, &bodies), wide, (chain, over, pen));
                    let said = false_sentences(&given, &verdict(&given).0);
                    if !said.is_empty() {
                        let style = format!("{chain:?}, {over} over, {pen}");
                        out.push(format!("{wide} mm, {style}: {said:?}"));
                    }
                }
            }
        }
    }
    out
}

/// A part of the class: the diameters at which an earlier rule lost the cross of the hole, and some beside them.
#[test]
fn the_middle_lines_of_a_hole_make_no_difference_at_any_diameter() {
    let some = [
        4.0, 4.5, 5.4, 5.8, 7.1, 7.5, 7.9, 8.0, 8.2, 11.0, 11.1, 14.2, 20.0,
    ];
    let wrong = wrong_in(some.into_iter(), &[3.0, 5.0, 7.0], &[0.5, 0.82, 1.0]);
    assert!(wrong.is_empty(), "{} {wrong:#?}", wrong.len());
}

/// All of it: 4 to 20 mm by 0.1, 9660 sheets. By hand: cargo test --release -p pdf2sc-check --test undecided -- --ignored
#[test]
#[ignore = "the whole class takes some minutes"]
fn the_middle_lines_make_no_difference_in_the_whole_class() {
    let all = (40..=200).map(|n| f64::from(n) / 10.0);
    let wrong = wrong_in(all, &[3.0, 4.0, 5.0, 6.0, 7.0], &[0.5, 0.82, 0.9, 1.0]);
    assert!(wrong.is_empty(), "{} {wrong:#?}", wrong.len());
}

/// What is proven stays as strict: a wrong length and an edge that is not drawn are questions beside such dashes too.
#[test]
fn a_proven_difference_is_a_question_beside_undecided_strokes() {
    for wide in [4.5, 7.9, 8.0, 11.1] {
        let right = drilled(wide);
        let mut longer = right.clone();
        longer[0] = block(91.0, 40.0, 50.0);
        for chain in &CHAINS {
            for pen in [0.82, 0.9, 1.0] {
                let style = (&chain[..], 5.0, pen);
                let given = with_middles((&right, &longer), wide, style);
                let state = verdict(&given).0.state();
                assert_eq!(state, State::Asked, "a length, {wide}, {style:?}");
                let mut given = with_middles((&right, &right), wide, style);
                let top = given.views[0].area.top;
                let on_top = |s: &Stroke| {
                    let at = [0.0, 1.0].map(|t| (s.path.at(t)[1] - top).abs());
                    at.iter().all(|off| *off < 0.01)
                };
                given.strokes.retain(|s| !on_top(s));
                let state = verdict(&given).0.state();
                assert_eq!(state, State::Asked, "an edge, {wide}, {style:?}");
            }
        }
    }
}
