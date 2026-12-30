//! Slice 7 (#314): two notes that stand close together, each with a leader of its own. What is not drawn in its view, a depth
//! or a thread, is never sure to be of the hole of the other note, wherever the leaders end and the rows stand.
//! Provenance: original code.

mod common;

use common::{Pad, doubts};
use pdf2sc_sheet::{Shows, Sort};
use pdf2sc_ties::{Doubt, Pen, STEPS, Solved, solve};

type Words = (&'static str, Sort, Option<f64>);
const THROUGH: Words = ("Ø10 THRU", Sort::Diameter, Some(10.0));
const TEN: Words = ("Ø10", Sort::Diameter, Some(10.0));
const EIGHT: Words = ("Ø8", Sort::Diameter, Some(8.0));
const THREAD: Words = ("M6x1-6H", Sort::Thread, None);
const DEEP: Words = ("↧ 12", Sort::Depth, Some(12.0));
const FLAT: Words = ("↧ 5", Sort::Depth, Some(5.0));

const HOLES: [[f64; 2]; 2] = [[160.0, 170.0], [240.0, 170.0]];

/// One note: its rows, the row at which its leader ends, and whether that is at the right end of the words.
#[derive(Clone, Debug)]
struct Note {
    rows: Vec<Vec<Words>>,
    led: usize,
    right: bool,
}

/// How wide a row is, in points: the pen of the tests takes 5 for a letter, and 4 are between two numbers.
fn wide(row: &[Words]) -> f64 {
    let letters: usize = row.iter().map(|w| w.0.chars().count()).sum();
    5.0 * letters as f64 + 4.0 * (row.len() - 1) as f64
}

/// A plate with two holes, and the first note at the first hole, the second at the second one. `at`: where the first row of
/// each note begins. Gives what was found, and the numbers of each note.
fn solved(
    notes: &[Note; 2],
    at: [[f64; 2]; 2],
    apart: f64,
    radii: [f64; 2],
) -> (Solved<Doubt>, [Vec<usize>; 2]) {
    let mut pad = Pad::new();
    pad.view([100.0, 100.0, 300.0, 240.0], &[]);
    let mut out = [Vec::new(), Vec::new()];
    for i in 0..2 {
        pad.ring(HOLES[i], radii[i], Pen::Thick);
        for (r, row) in notes[i].rows.iter().enumerate() {
            let (mut x, y) = (at[i][0], at[i][1] + apart * r as f64);
            if r == notes[i].led {
                let end = if notes[i].right {
                    x + wide(row) + 3.0
                } else {
                    x - 3.0
                };
                let [mx, my] = HOLES[i];
                let far = (end - mx).hypot(y - my);
                let way = [(end - mx) / far, (y - my) / far];
                let tip = [mx + radii[i] * way[0], my + radii[i] * way[1]];
                pad.arrow(tip, [-way[0], -way[1]]);
                pad.line(tip, [end, y], Pen::Thin);
            }
            for (words, sort, value) in row {
                let long = 5.0 * words.chars().count() as f64;
                out[i].push(pad.number([x + long / 2.0, y], 0.0, *sort, *value, words));
                x += long + 4.0;
            }
        }
    }
    pad.size(0, [100.0, 300.0], 240.0, 262.0, "100", 100.0);
    pad.size(1, [100.0, 240.0], 100.0, 80.0, "70", 70.0);
    (solve(&pad.sheet, STEPS).unwrap(), out)
}

fn hole(solved: &Solved<Doubt>, span: Option<usize>) -> Option<[f64; 2]> {
    match solved.places[span?].span.shows {
        Shows::Round { middle, .. } => Some(middle),
        _ => None,
    }
}

#[test]
fn a_depth_in_the_row_under_a_thread_goes_with_the_thread() {
    // Three rows with one left edge look like one note. The leaders end at the right, too far from the short last row.
    let first = Note {
        rows: vec![vec![THROUGH]],
        led: 0,
        right: true,
    };
    let second = Note {
        rows: vec![vec![THREAD], vec![DEEP]],
        led: 0,
        right: true,
    };
    let at = [[320.0, 60.0], [320.0, 74.0]];
    let (solved, notes) = solved(&[first, second], at, 14.0, [10.0, 5.0]);
    let tie = |n: usize| &solved.ties[n];
    assert!(tie(notes[0][0]).is_sure());
    for n in &notes[1] {
        let marks = doubts(tie(*n));
        assert_eq!(hole(&solved, tie(*n).value().span), Some(HOLES[1]), "{n}");
        assert_eq!(hole(&solved, tie(*n).others()[0].span), Some(HOLES[0]));
        assert!(marks.contains(&"as-good"), "{n}: {marks:?}");
    }
}

/// Each way to write a note with these rows: the leader at each row, at its left and at its right end.
fn each_way(all: &[Vec<Vec<Words>>]) -> Vec<Note> {
    let mut out = Vec::new();
    for rows in all {
        for led in 0..rows.len() {
            for right in [false, true] {
                let rows = rows.clone();
                out.push(Note { rows, led, right });
            }
        }
    }
    out
}

#[test]
fn nothing_is_sure_at_the_hole_of_the_other_note_wherever_the_leaders_end() {
    let drilled = each_way(&[
        vec![vec![THROUGH]],
        vec![vec![TEN, FLAT]],
        vec![vec![TEN], vec![FLAT]],
    ]);
    // The depth behind the thread, under it and above it; and behind and under a second diameter.
    let second = each_way(&[
        vec![vec![THREAD, DEEP]],
        vec![vec![THREAD], vec![DEEP]],
        vec![vec![DEEP], vec![THREAD]],
        vec![vec![EIGHT, DEEP]],
        vec![vec![EIGHT], vec![DEEP]],
    ]);
    let (mut wrong, mut lost, mut sure, mut tried) = (Vec::new(), Vec::new(), 0, 0);
    for (a, b) in drilled
        .iter()
        .flat_map(|a| second.iter().map(move |b| (a, b)))
    {
        for apart in [10.0, 12.0, 14.0] {
            let high = |note: &Note| apart * note.rows.len() as f64;
            let long = |note: &Note| note.rows.iter().map(|r| wide(r)).fold(0.0, f64::max);
            let (x, y) = (330.0, 40.0);
            let sides = [
                ("over", [[x, y], [x, y + high(a)]]),
                ("under", [[x, y + high(b)], [x, y]]),
                ("left of", [[x, y], [x + long(a) + 8.0, y]]),
                ("right of", [[x + long(b) + 8.0, y], [x, y]]),
            ];
            for (side, at) in sides {
                for radii in [[10.0, 5.0], [10.0, 8.0], [10.0, 10.0]] {
                    let (solved, notes) = solved(&[a.clone(), b.clone()], at, apart, radii);
                    for (i, n) in (0..2).flat_map(|i| notes[i].iter().map(move |n| (i, *n))) {
                        let tie = &solved.ties[n];
                        tried += 1;
                        if !tie.is_sure() {
                            if n == notes[0][0] && radii[0] != radii[1] {
                                lost.push(format!("number {n}: {a:?} {side} {b:?}, {apart}"));
                            }
                            continue;
                        }
                        sure += 1;
                        if hole(&solved, tie.value().span) != Some(HOLES[i]) {
                            wrong.push(format!(
                                "number {n}: {a:?} {side} {b:?}, {apart}, {radii:?}"
                            ));
                        }
                    }
                }
            }
        }
    }
    let shown = wrong.iter().take(5).cloned().collect::<Vec<_>>().join("\n");
    assert!(
        wrong.is_empty(),
        "{} of {tried} ({sure} sure):\n{shown}",
        wrong.len()
    );
    // And it does not only ask: where the holes differ, the diameter is sure.
    assert!(lost.is_empty(), "{} lost:\n{}", lost.len(), lost.join("\n"));
}

/// Two equal holes and two notes `Ø10` with a depth, one close under the other: they look like one note, and each can stand
/// at either leader. Gives whether both diameters are sure.
fn two_equal(depths: [Words; 2]) -> bool {
    let note = |depth: Words| Note {
        rows: vec![vec![TEN, depth]],
        led: 0,
        right: false,
    };
    let at = [[320.0, 60.0], [320.0, 70.0]];
    let (solved, notes) = solved(&depths.map(note), at, 10.0, [10.0, 10.0]);
    notes.iter().all(|n| solved.ties[n[0]].is_sure())
}

#[test]
fn two_equal_numbers_in_one_note_say_the_same_only_with_the_same_behind_them() {
    // The very same twice may change places, and nothing changes.
    assert!(two_equal([FLAT, FLAT]));
    assert!(!two_equal([FLAT, DEEP]));
}
