//! Which lines close a shape by themselves (#78): what is left when each line with a loose end is taken away, again and
//! again, and what only joins two shapes. The lines of a size have loose ends or run from arrow to arrow, and an edge inside
//! of a view hides nothing.
//! Provenance: original code; plane geometry, and the usual way to find what hangs together in a graph.

use super::bridges::{bridges, join, root, stretches};
use super::meets::{NOTHING, Piece, items, met, wider};
use super::page::{Group, TOUCH};

pub type Bounds = [f64; 4];

#[derive(Default)]
pub struct Closed {
    /// All that touches each other is one shape.
    pub whole: Vec<Bounds>,
    /// What goes on from end to end is one, also when it stands on a side of another one, such as the frame of a sheet.
    pub parts: Vec<Bounds>,
    /// The lines that close nothing.
    pub loose: Group,
}

/// The boxes of what hangs together, each piece with its number in `of`. What is only a line closes nothing.
fn boxes(all: &[(usize, Bounds)], mut of: Vec<usize>) -> Vec<Bounds> {
    let mut out = vec![NOTHING; of.len()];
    for (at, b) in all {
        let r = root(&mut of, *at);
        out[r] = wider(out[r], *b);
    }
    out.retain(|b| (0..2).all(|k| b[k + 2] - b[k] > TOUCH));
    out
}

/// The shapes that the lines of these groups close together, or None when there are too many lines close to each other.
pub fn closed_shapes(groups: &[&Group]) -> Option<Closed> {
    let items = items(groups);
    if items.is_empty() {
        return Some(Closed::default());
    }
    let met = met(&items)?;
    let mut holds = vec![0usize; 2 * items.len()];
    let mut ends_on: Vec<Vec<usize>> = vec![Vec::new(); items.len()];
    for m in &met {
        holds[m.end] += 1;
        ends_on[m.on].push(m.end);
    }
    let mut stays = vec![true; items.len()];
    let loose = |i: usize, holds: &[usize]| {
        items[i].ends.is_some() && holds[2 * i].min(holds[2 * i + 1]) == 0
    };
    let mut next: Vec<usize> = (0..items.len()).filter(|i| loose(*i, &holds)).collect();
    while let Some(i) = next.pop() {
        if !std::mem::replace(&mut stays[i], false) {
            continue;
        }
        for &end in &ends_on[i] {
            holds[end] -= 1;
            if holds[end] == 0 && stays[end / 2] {
                next.push(end / 2);
            }
        }
    }
    let open: Vec<bool> = items.iter().map(|i| i.ends.is_some()).collect();
    let (all, mut place) = stretches(&open, &stays, &met);
    let bridge = bridges(&all, place.len());
    let mut loose = Group::default();
    let mut add = |piece: Piece| match piece {
        Piece::Line(l) => loose.lines.push(l),
        Piece::Arc(c) => loose.arcs.push(c),
    };
    let gone = items.iter().zip(&stays).filter(|(_, stays)| !**stays);
    gone.for_each(|(item, _)| add(item.part([0.0, 1.0])));
    // What stays, with its place for `whole` and with its own number for `parts`.
    let (mut kept, mut parts) = (Vec::new(), Vec::new());
    let mut of: Vec<usize> = (0..all.len() + items.len()).collect();
    // The stretches at the two ends of each item.
    let mut last: Vec<[Option<usize>; 2]> = vec![[None; 2]; items.len()];
    for (n, s) in all.iter().enumerate() {
        let piece = items[s.item].part(s.reach);
        if bridge[n] {
            add(piece);
            continue;
        }
        kept.push((s.places[0], piece.bounds()));
        parts.push((n, piece.bounds()));
        join(&mut place, s.places[0], s.places[1]);
        if s.reach[0] == 0.0 {
            last[s.item][0] = Some(n);
        } else if !bridge[n - 1] {
            join(&mut of, n - 1, n);
        }
        if s.reach[1] == 1.0 {
            last[s.item][1] = Some(n);
        }
    }
    for (i, item) in items.iter().enumerate().filter(|(i, _)| !open[*i]) {
        kept.push((2 * i, item.bounds()));
        parts.push((all.len() + i, item.bounds()));
    }
    for m in &met {
        for k in (0..2).filter(|k| m.at[*k]) {
            if let (Some(a), Some(b)) = (last[m.end / 2][m.end % 2], last[m.on][k]) {
                join(&mut of, a, b);
            }
        }
    }
    Some(Closed {
        whole: boxes(&kept, place),
        parts: boxes(&parts, of),
        loose,
    })
}

#[cfg(test)]
mod tests {
    use super::super::page::{Arc, near};
    use super::*;
    use std::f64::consts::TAU;

    fn whole(lines: &[[f64; 4]]) -> Vec<Bounds> {
        let group = Group {
            lines: lines.iter().map(|l| ([l[0], l[1]], [l[2], l[3]])).collect(),
            ..Group::default()
        };
        closed_shapes(&[&group]).unwrap().whole
    }

    const ROOF: [[f64; 4]; 3] = [
        [0.0, 0.0, 9.0, 0.0],
        [9.0, 0.0, 0.0, 9.0],
        [0.0, 9.0, 0.0, 0.0],
    ];

    #[test]
    fn the_lines_of_a_size_are_no_closed_shape_and_an_outline_is_one() {
        // Two rows of sizes between the same two extension lines, which go on behind them.
        let sizes = [
            [0.0, 0.0, 0.0, 50.0],
            [90.0, 0.0, 90.0, 50.0],
            [0.0, 20.0, 40.0, 20.0],
            [40.0, 20.0, 90.0, 20.0],
            [0.0, 44.0, 90.0, 44.0],
        ];
        assert!(whole(&sizes).is_empty());
        // Also when each line is there twice.
        assert!(whole(&[sizes, sizes].concat()).is_empty());
        assert_eq!(whole(&ROOF), [[0.0, 0.0, 9.0, 9.0]]);
    }

    #[test]
    fn a_line_between_two_closed_arrows_is_no_shape_with_them() {
        let far = ROOF.map(|[a, b, c, d]| [90.0 - a, b, 90.0 - c, d]);
        let arrows = [[0.0, 0.0, 9.0, 9.0], [81.0, 0.0, 90.0, 9.0]];
        // From tip to tip, from base to base, in two pieces, and through both of them.
        for line in [
            vec![[0.0, 0.0, 90.0, 0.0]],
            vec![[4.5, 4.5, 85.5, 4.5]],
            vec![[9.0, 0.0, 45.0, 0.0], [45.0, 0.0, 81.0, 0.0]],
            vec![[0.0, 4.0, 90.0, 4.0]],
        ] {
            let all = [&ROOF[..], &far[..], &line[..]].concat();
            assert_eq!(whole(&all), arrows, "{line:?}");
        }
        // With a second line it is one shape.
        let more = [[9.0, 0.0, 81.0, 0.0], [0.0, 9.0, 90.0, 9.0]];
        let one = whole(&[&ROOF[..], &far[..], &more[..]].concat());
        assert_eq!(one, [[0.0, 0.0, 90.0, 9.0]]);
    }

    #[test]
    fn a_round_is_as_large_as_it_is_and_a_line_can_end_on_it() {
        // Half of a circle that begins between the outermost places, with its straight side and an edge to its middle.
        let arc = |from: f64, sweep: f64| Arc {
            centre: [200.0, 200.0],
            radius: 100.0,
            from,
            sweep,
            id: 0,
        };
        let circle = Group {
            arcs: vec![arc(0.2, TAU)],
            ..Group::default()
        };
        let [b] = closed_shapes(&[&circle]).unwrap().whole[..] else {
            panic!("one shape")
        };
        assert!(
            b.iter()
                .zip([100.0, 100.0, 300.0, 300.0])
                .all(|(a, b)| near(*a, b, 0.01))
        );
        let half = arc(0.2, TAU / 2.0);
        let [p, q] = half.ends();
        let lines = [
            (p, q),
            ([200.0, 200.0], half.at(1.3)),
            ([200.0, 200.0], half.at(4.0)),
        ];
        let group = Group {
            arcs: vec![half],
            lines: lines[..2].to_vec(),
            ..Group::default()
        };
        assert_eq!(closed_shapes(&[&group]).unwrap().whole.len(), 1);
        assert_eq!(met(&items(&[&group])).unwrap().len(), 6);
        let beside = Group {
            lines: lines[1..].to_vec(),
            ..group
        };
        assert!(closed_shapes(&[&beside]).unwrap().whole.is_empty());
    }

    #[test]
    fn a_loose_end_takes_only_its_own_line_away() {
        let tail = [[9.0, 0.0, 30.0, 0.0], [30.0, 0.0, 40.0, 9.0]];
        let all = [&ROOF[..], &tail[..]].concat();
        assert_eq!(whole(&all), [[0.0, 0.0, 9.0, 9.0]]);
    }

    #[test]
    fn what_stands_on_the_side_of_another_shape_is_one_of_its_own_too() {
        let group = |lines: &[[f64; 4]]| Group {
            lines: lines.iter().map(|l| ([l[0], l[1]], [l[2], l[3]])).collect(),
            ..Group::default()
        };
        let frame = [
            [0.0, -50.0, 90.0, -50.0],
            [90.0, -50.0, 90.0, 50.0],
            [90.0, 50.0, 0.0, 50.0],
            [0.0, 50.0, 0.0, -50.0],
        ];
        let found = closed_shapes(&[&group(&ROOF), &group(&frame)]).unwrap();
        assert_eq!(found.whole, [[0.0, -50.0, 90.0, 50.0]]);
        assert_eq!(found.parts.len(), 2);
    }
}
