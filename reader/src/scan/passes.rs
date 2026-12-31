//! Which heights of letters are read on a picture, and in which order. Each height takes time of its own, and the plugin has 30 seconds:
//! on a crowded sheet some heights are left out, but never the most common one.
//! Provenance: original code.

use super::crowd;
use super::grey::Piece;
use super::words::words_of;

/// Pieces of letters: each one is looked at alone, and 34 000 took 22 of the 30 seconds that the plugin has.
pub const MOST_LETTERS: usize = 8000;

/// A height, and the next smaller one that is read after it: what can be a letter of that one is left for it.
pub type Pass = (f64, Option<f64>);

/// The largest letters first. What was left for a height that turned out to be none is read at last, with the most common height.
fn in_order(heights: &[f64], first: f64) -> Vec<Pass> {
    let mut order = heights.to_vec();
    order.sort_by(|a, b| b.total_cmp(a));
    let next = order.iter().skip(1).copied().map(Some).chain([None]);
    let mut out: Vec<Pass> = order.iter().copied().zip(next).collect();
    if order.last() != Some(&first) {
        out.push((first, None));
    }
    out
}

/// `heights`: the most common one first. `pieces`: those that can be letters of a height, when they can be told apart at all.
/// `lines`: all pieces of lines, with those of the letters, so that a plan that fits is not refused later on. `spent`: how many pieces
/// were looked at before, on the same picture when it was smaller.
pub fn plan(
    heights: &[f64],
    [lines, spent]: [usize; 2],
    pieces: impl Fn(f64) -> Option<Vec<Piece>>,
) -> Vec<Pass> {
    let Some(&first) = heights.first() else {
        return Vec::new();
    };
    if heights.len() == 1 {
        return in_order(heights, first);
    }
    let seen = heights.iter().filter_map(|h| Some((*h, pieces(*h)?)));
    let mut seen: Vec<(f64, Vec<Piece>)> = seen.collect();
    if seen.first().is_none_or(|(h, _)| *h != first) {
        return in_order(&[first], first);
    }
    loop {
        let own: Vec<f64> = seen.iter().map(|(h, _)| *h).collect();
        let passes = in_order(&own, first);
        let count = |(cap, next): &Pass| {
            let list = seen.iter().find(|(h, _)| h == cap);
            list.map_or(0, |(_, list)| words_of(list, *cap, *next).taken.len())
        };
        let counts: Vec<usize> = passes.iter().map(count).collect();
        let all = spent + counts.iter().sum::<usize>();
        if own.len() == 1 || (all <= MOST_LETTERS && !crowd::too_much(lines, all)) {
            return passes;
        }
        // The one that takes the longest goes. That is small print, or the dirt of the scan.
        let others = passes.iter().zip(&counts).filter(|((h, _), _)| *h != first);
        let longest = others.max_by_key(|(_, n)| **n).map(|((h, _), _)| *h);
        seen.retain(|(h, _)| Some(*h) != longest);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// So many letters of this height, far from each other.
    fn letters(n: usize, high: usize) -> Vec<Piece> {
        let one = |i: usize| Piece {
            id: i as u16 + 1,
            x0: 4 * high * i,
            x1: 4 * high * i + high * 2 / 3,
            y0: 0,
            y1: high - 1,
            n: high * high / 4,
        };
        (0..n).map(one).collect()
    }

    fn of(counts: [usize; 3], work: [usize; 2]) -> Vec<Pass> {
        let heights = [20.0, 40.0, 10.0];
        plan(&heights, work, |cap| {
            let k = heights.iter().position(|h| *h == cap)?;
            Some(letters(counts[k], cap as usize))
        })
    }

    #[test]
    fn a_plain_sheet_is_read_height_by_height() {
        let all = [
            (40.0, Some(20.0)),
            (20.0, Some(10.0)),
            (10.0, None),
            (20.0, None),
        ];
        assert_eq!(of([60, 20, 50], [5_000, 0]), all);
    }

    #[test]
    fn a_crowded_sheet_loses_the_height_that_takes_the_longest_and_keeps_the_most_common_one() {
        assert_eq!(
            of([900, 100, 3_000], [12_000, 0]),
            [(40.0, Some(20.0)), (20.0, None)]
        );
        assert_eq!(of([3_400, 900, 3_000], [12_000, 0]), [(20.0, None)]);
        // Even when that one alone is too much: it is refused when it is read.
        assert_eq!(of([9_000, 900, 900], [5_000, 0]), [(20.0, None)]);
        // What a first look took counts too.
        assert_eq!(of([900, 100, 300], [12_000, 0]).len(), 4);
        assert_eq!(of([900, 100, 300], [12_000, 2_500]).len(), 2);
        assert_eq!(of([900, 100, 300], [12_000, 2_600]), [(20.0, None)]);
    }
}
