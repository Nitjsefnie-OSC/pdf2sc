//! Hidden lines that a file has as single short strokes in a pen of their own (#201): the part is the same as with dashed lines.
//! Middle lines, outlines and dimension lines are none. All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, L, across, box_of, round};
use common::{asked, draw, told};
use pdf2sc_plugin::build::dashes::put_together;
use pdf2sc_plugin::build::page::{Group, Line, dist};
use std::f64::consts::TAU;
use std::sync::mpsc::channel;
use std::thread::spawn;
use std::time::Duration;

const M: f64 = 210.0;
const ALL: [f64; 3] = [0.3, 2.4, 4.5];

/// The strokes of a line from end to end, as programs draw them: half of a dash at each end, and between them these, each with
/// a gap of 3 points before it.
fn strokes([x, y, u, v]: L, dashes: &[f64]) -> Vec<L> {
    let long = (u - x).hypot(v - y);
    let at = |t: f64| [x + (u - x) * t / long, y + (v - y) * t / long];
    let piece = |a: f64, b: f64| [at(a)[0], at(a)[1], at(b)[0], at(b)[1]];
    let (mut out, mut from) = (vec![piece(0.0, 4.0)], 4.0);
    for dash in dashes.iter().cycle() {
        if from + 3.0 + dash > long - 4.0 {
            break;
        }
        out.push(piece(from + 3.0, from + 3.0 + dash));
        from += 3.0 + dash;
    }
    out.push(piece((from + 3.0).min(long - 1.0), long));
    out
}

/// A pin of 30 x 40 mm with a blind bore of 10 x 20 mm in its right end, 3 points for a mm, and its hidden lines.
fn bored() -> (Drawing, Vec<L>) {
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, M - 45.0, 220.0, M + 45.0));
    d.arcs.extend([45.0, 15.0].map(|r| [440.0, M, r, 0.0, TAU]));
    d.sizes.extend([
        across(40.0, 100.0, 220.0, 300.0),
        across(20.0, 160.0, 220.0, 320.0),
        round("diameter", 30.0, [90.0, M], 45.0, ALL),
        round("diameter", 10.0, [240.0, M], 15.0, ALL),
    ]);
    let hidden = vec![
        [160.0, M - 15.0, 220.0, M - 15.0],
        [160.0, M + 15.0, 220.0, M + 15.0],
        [160.0, M - 15.0, 160.0, M + 15.0],
    ];
    (d, hidden)
}

#[test]
fn single_strokes_are_the_same_as_dashed_lines() {
    let (mut dashed, hidden) = bored();
    let mut file = dashed.file();
    asked(&file, "");
    let single: Vec<L> = hidden.iter().flat_map(|l| strokes(*l, &[8.0])).collect();
    draw(&mut file, 0.7, "none", &single, &[]);
    dashed.dashed = hidden;
    let text = told(&dashed.file());
    assert!(text.contains("a bore, with the diameter"), "{text}");
    assert_eq!(told(&file), text);
    // The same when the file draws each dash twice.
    draw(&mut file, 0.7, "none", &single, &[]);
    assert_eq!(told(&file), text);
}

#[test]
fn a_short_middle_line_is_no_hidden_line() {
    // Long, short, long, as at a small hole.
    let one = |x: f64| [[x, x + 14.0], [x + 17.0, x + 21.0], [x + 24.0, x + 38.0]];
    let short = [100.0, 180.0, 260.0].into_iter().flat_map(one);
    let alone: Vec<L> = short.map(|[a, b]| [a, 160.0, b, 160.0]).collect();
    let mut beside = alone.clone();
    for y in [100.0, 120.0] {
        beside.extend(strokes([100.0, y, 300.0, y], &[8.0]));
    }
    for lines in [alone, beside] {
        let out = made(&lines);
        assert!(
            !out.dash && out.lines.len() == lines.len(),
            "{:?}",
            out.lines
        );
    }
}

#[test]
fn a_ring_that_a_line_runs_into_comes_to_an_end() {
    // Two of the three ends at the corner touch the third one, but not each other.
    let lines = [
        [0.03, 0.0, 10.0, 0.0],
        [0.0, 0.0, 0.0, 0.6],
        [0.0, 0.6, -0.5, 0.3],
        [-0.5, 0.3, -0.03, 0.0],
    ];
    let (send, done) = channel();
    spawn(move || send.send(made(&lines)));
    let out = done.recv_timeout(Duration::from_secs(20));
    let out = out.expect("it goes around for ever");
    assert!(!out.dash && out.lines.len() == 4);
}

fn group(width: f64, lines: &[L]) -> Group {
    let line = |l: &L| -> Line { ([l[0], l[1]], [l[2], l[3]]) };
    Group {
        width,
        lines: lines.iter().map(line).collect(),
        ..Group::default()
    }
}

/// What becomes of these strokes beside a wider pen.
fn made(lines: &[L]) -> Group {
    let mut all = [group(1.4, &[[0.0, 0.0, 500.0, 0.0]]), group(0.7, lines)];
    put_together(&mut all);
    assert!(!all[0].dash && all[0].lines.len() == 1);
    let [_, out] = all;
    out
}

const LONG: L = [100.0, 100.0, 300.0, 100.0];

#[test]
fn a_line_ends_at_a_corner_and_goes_on_over_a_gap() {
    // Two lines that meet at a corner, and one aslant from there.
    let all = [
        LONG,
        [300.0, 100.0, 300.0, 200.0],
        [300.0, 100.0, 360.0, 60.0],
    ];
    let single: Vec<L> = all.iter().flat_map(|l| strokes(*l, &[8.0])).collect();
    let out = made(&single);
    assert!(
        out.dash && !out.chain && out.lines.len() == 3,
        "{:?}",
        out.lines
    );
    for l in all {
        let same = |(a, b): &Line| {
            let (p, q) = ([l[0], l[1]], [l[2], l[3]]);
            dist(*a, p) + dist(*b, q) < 0.01 || dist(*a, q) + dist(*b, p) < 0.01
        };
        assert!(out.lines.iter().any(same), "{l:?}");
    }
}

#[test]
fn a_hidden_round_in_straight_strokes_is_a_circle() {
    // Every fifth stroke of 60 is left out.
    let on = |i: u32| {
        let t = f64::from(i) / 60.0 * TAU;
        [200.0 + 40.0 * t.cos(), 200.0 + 40.0 * t.sin()].map(|v| (v / 0.12).round() * 0.12)
    };
    let there = (0..60).filter(|i| i % 5 != 4);
    let single: Vec<L> = there
        .map(|i| [on(i)[0], on(i)[1], on(i + 1)[0], on(i + 1)[1]])
        .collect();
    let out = made(&single);
    assert!(out.dash && out.lines.is_empty() && out.arcs.len() == 1);
    let c = out.arcs[0];
    assert!(c.whole() && (c.radius - 40.0).abs() < 0.1 && dist(c.centre, [200.0, 200.0]) < 0.1);
}

#[test]
fn what_is_no_dashed_line_stays_as_it_is() {
    let stays = |lines: &[L]| {
        let out = made(lines);
        assert!(
            !out.dash && out.lines.len() == lines.len(),
            "{:?}",
            out.lines
        );
    };
    // A middle line: long and short strokes take turns.
    stays(&strokes(LONG, &[14.0, 4.0]));
    // A dimension line in the same pen.
    let mut all = strokes(LONG, &[8.0]);
    all.push([100.0, 130.0, 300.0, 130.0]);
    stays(&all);
    // The teeth of a comb: equal pieces in a row, and each one goes on at a corner.
    let tooth = |i: u32| {
        let (a, b) = (100.0 + 12.0 * f64::from(i), 104.0 + 12.0 * f64::from(i));
        [
            [a, 60.0, b + 4.0, 60.0],
            [b + 4.0, 60.0, b + 4.0, 90.0],
            [a, 90.0, a, 60.0],
        ]
    };
    stays(&(0..9).flat_map(tooth).collect::<Vec<L>>());
    // The only pen, or the widest one, draws the outlines.
    let mut one = [group(0.7, &strokes(LONG, &[8.0]))];
    put_together(&mut one);
    assert!(!one[0].dash);
}
