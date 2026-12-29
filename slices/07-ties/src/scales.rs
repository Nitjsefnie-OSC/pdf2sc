//! The second witness of a tie, and the scales that are tried: number × scale is the length on the paper. The views that
//! stand in line have one scale. Each number at a place where it stands proposes one, and the few that most numbers
//! propose are tried side by side.
//! Provenance: original code. The tolerance of a length (a CAD program draws exactly, a tip can stand a little beside its
//! line) and the idea that the longer line says the scale more exactly are from `reader/src/sizes/witness/length.rs` on the
//! branch `issue-301-ties` of this repository. That a number agrees when it is equal after rounding to its places is rule
//! 161 of docs/standards/RULES.md on the branch `issue-301-rules`.

use crate::assign::Work;
use pdf2sc_sheet::View;

/// Of a length, as a share and in points.
const TIGHT: f64 = 0.006;
const SLIP: f64 = 0.7;
/// So many scales of one group of views are tried, and "none".
pub const MOST: usize = 4;

/// How many digits stand behind the point of the first number of the words. A fraction is exact.
pub fn decimals(text: &str) -> u32 {
    if text.contains('/') {
        return 4;
    }
    let mut count = None;
    for c in text.chars() {
        match (c, count) {
            ('.' | ',', None) => count = Some(0),
            (d, Some(n)) if d.is_ascii_digit() => count = Some(n + 1),
            (d, None) if d.is_ascii_digit() => {}
            (_, Some(n)) if n > 0 => break,
            (_, Some(_)) => count = None,
            _ => {}
        }
    }
    count.unwrap_or(0).min(6)
}

/// Is the number as long as the line? `scale`: points of the page for one unit of the number.
pub fn fits(value: f64, decimals: u32, long: f64, scale: f64) -> bool {
    let rounded = 0.5 * 10f64.powi(-(decimals as i32));
    (value * scale - long).abs() <= TIGHT * long + SLIP + rounded * scale * 1.02
}

/// For each view the group of views that it is in line with, as the lowest number of a view of the group.
pub fn groups(views: &[View]) -> Vec<usize> {
    let mut of: Vec<usize> = (0..views.len()).collect();
    fn root(of: &mut [usize], mut i: usize) -> usize {
        while of[i] != i {
            of[i] = of[of[i]];
            i = of[i];
        }
        i
    }
    for (i, view) in views.iter().enumerate() {
        for j in view.in_line.iter().copied().filter(|j| *j < views.len()) {
            let (a, b) = (root(&mut of, i), root(&mut of, j));
            of[a.max(b)] = a.min(b);
        }
    }
    (0..views.len()).map(|i| root(&mut of, i)).collect()
}

/// A number at a place where it stands, with a length on the paper.
#[derive(Clone, Copy, Debug)]
pub struct Pair {
    pub number: usize,
    pub value: f64,
    pub decimals: u32,
    pub long: f64,
}

/// A scale that is tried.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tried {
    /// Points of the page for one unit of the numbers.
    pub scale: f64,
    /// The sheet names it.
    pub said: bool,
}

fn same(a: f64, b: f64) -> bool {
    (a / b - 1.0).abs() < 0.012
}

/// The scales of one group of views that are worth a try: those that the most numbers propose, the most first, and those
/// that the sheet names. One number alone proposes nothing: it always fits its own line.
pub fn proposed(pairs: &[Pair], said: &[f64], work: &mut Work) -> Vec<Tried> {
    let mut out: Vec<Tried> = Vec::new();
    if work.spend((pairs.len() * pairs.len()) as u64) {
        // For each pair the numbers that agree with its scale, and the scale that their longest lines give together.
        let mut seeds: Vec<(usize, f64)> = Vec::new();
        for seed in pairs.iter().filter(|p| p.value > 0.0 && p.long > 1.0) {
            let scale = seed.long / seed.value;
            let mut by: Vec<&Pair> = Vec::new();
            for p in pairs
                .iter()
                .filter(|p| p.value > 0.0 && fits(p.value, p.decimals, p.long, scale))
            {
                match by.iter_mut().find(|b| b.number == p.number) {
                    Some(b) if p.long > b.long => *b = p,
                    Some(_) => {}
                    None => by.push(p),
                }
            }
            let (long, value): (f64, f64) = by
                .iter()
                .fold((0.0, 0.0), |s, p| (s.0 + p.long, s.1 + p.value));
            seeds.push((by.len(), long / value));
        }
        seeds.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.total_cmp(&b.1)));
        for (count, scale) in seeds {
            if count >= 2 && out.len() < MOST && !out.iter().any(|o| same(o.scale, scale)) {
                out.push(Tried { scale, said: false });
            }
        }
    }
    for s in said.iter().filter(|s| **s > 0.0) {
        match out.iter_mut().find(|o| same(o.scale, *s)) {
            Some(o) => o.said = true,
            None => out.push(Tried {
                scale: *s,
                said: true,
            }),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_digits_behind_the_point() {
        assert_eq!(decimals("Ø0.406 THRU"), 3);
        assert_eq!(decimals("12,5"), 1);
        assert_eq!(decimals("4X Ø11"), 0);
        assert_eq!(decimals("1 1/2"), 4);
        assert_eq!(decimals("R5."), 0);
    }

    #[test]
    fn a_number_fits_when_it_is_the_length_after_rounding() {
        // 13/32 inch is written as .406; at 72 points for one inch it is drawn 29.25 points long.
        assert!(fits(0.406, 3, 29.25, 72.0));
        assert!(!fits(0.5, 3, 29.25, 72.0));
        assert!(fits(120.0, 0, 340.2, 2.8346));
        assert!(!fits(125.0, 0, 340.2, 2.8346));
    }

    #[test]
    fn two_numbers_propose_a_scale_and_one_does_not() {
        let pair = |number, value: f64, long| Pair {
            number,
            value,
            decimals: 1,
            long,
        };
        let mut work = Work::new(10_000);
        let pairs = [pair(0, 30.0, 60.0), pair(1, 12.5, 25.0), pair(2, 7.0, 49.0)];
        let found = proposed(&pairs, &[], &mut work);
        assert_eq!(found.len(), 1);
        assert!((found[0].scale - 2.0).abs() < 1e-9);
        assert!(proposed(&pairs[2..], &[], &mut work).is_empty());
        let named = proposed(&pairs[2..], &[7.0], &mut work);
        assert_eq!(
            named,
            vec![Tried {
                scale: 7.0,
                said: true
            }]
        );
    }
}
