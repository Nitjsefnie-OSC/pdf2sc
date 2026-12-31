//! Which rounds of a sheet belong to a size (size_lines.rs). Original code.

use crate::shapes::Arc;
use crate::sight::Text;
use crate::size_lines::{Is, Lines};
use std::f64::consts::PI;

/// How many of these rounds a text shortly behind the left end of the first one takes.
fn taken(rounds: &[(f64, f64)]) -> usize {
    let arc = |&(from, sweep)| Arc {
        centre: [100.0, 100.0],
        radius: 40.0,
        from,
        sweep,
        off: 0.0,
    };
    let mut lines = Lines {
        all: Vec::new(),
        is: Vec::new(),
        rounds: rounds.iter().map(arc).collect(),
        round_is: vec![Is::Edge; rounds.len()],
    };
    let text = Text {
        text: "12".into(),
        at: [55.0, 95.0],
        along: [1.0, 0.0],
        width: 10.0,
        height: 10.0,
        unsure: false,
        parts: Vec::new(),
        by_shape: Vec::new(),
    };
    lines.at_texts(&[text]);
    lines.round_is.iter().filter(|is| **is != Is::Edge).count()
}

#[test]
fn half_a_round_is_held_by_its_other_half() {
    assert_eq!(taken(&[(0.0, PI)]), 1, "a loose end at a text");
    assert_eq!(taken(&[(0.0, PI), (0.0, PI)]), 2, "drawn twice");
    assert_eq!(taken(&[(0.0, PI), (PI, PI)]), 0);
}
