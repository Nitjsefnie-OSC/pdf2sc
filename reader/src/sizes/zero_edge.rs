//! Sizes from one zero edge (#370): numbers in a row, each at the end of a thin line without arrows, and one of them is 0
//! (zero_rows.rs). Each number says how far its line is from that of the 0. Here each number finds its zero. The scale is the witness:
//! a number that does not fit keeps its place and is marked in the last step, and the others stay.
//! Provenance: original code; the rules are those of the issue.

use super::assign::{Done, Got};
use super::doubt::Doubt;
use super::join::{Drawn, Item};
use super::pairs::Pair;
use super::reading::Reading;
use super::scale::is_off;
use super::zero_lines::Stub;
use super::zero_rows::{Number, ONE, Rows};
use std::collections::HashMap;

/// So many numbers say together where their zero is, when no line stands there.
const VOTES: usize = 3;
/// More numbers in one row are not looked through for that.
const MOST: usize = 60;

/// The zero of a number, on the page, with its line when there is one.
struct Zero {
    at: f64,
    line: Option<[f64; 2]>,
    doubt: Option<Doubt>,
}

/// A number with the place that it measures.
pub struct Tie {
    pub item: usize,
    pub got: Got,
    pub fits: bool,
    pub doubt: Option<Doubt>,
}

impl Rows {
    /// The zero that this line is measured from, when the number fits one: that of its own row goes first. `voted`: where its own row
    /// says that its zero is, when no line stands there. A second zero that can be meant as well is a doubt.
    fn zero_that_fits(
        &self,
        n: &Number,
        line: &Stub,
        scale: f64,
        voted: Option<f64>,
    ) -> Option<Zero> {
        let away = |z: &Stub| (line.at - z.at).abs();
        let its_way = self.zeros.iter().filter(|(_, z)| z.k == line.k);
        let (own, other): (Vec<_>, Vec<_>) = its_way.partition(|(row, _)| *row == n.row);
        let fitting = |all: &[&(usize, Stub)]| -> Vec<Stub> {
            let all = all.iter().map(|z| z.1);
            all.filter(|z| !is_off(n.value, away(z), scale)).collect()
        };
        let its = fitting(&own);
        let is_own = !its.is_empty();
        let its = if is_own { its } else { fitting(&other) };
        let nearest = its.iter().min_by(|a, b| away(a).total_cmp(&away(b)))?;
        let is_apart = |at: f64| (at - nearest.at).abs() > ONE;
        let is_strange = if is_own {
            self.is_across(n.row, line.at, nearest, scale)
        } else {
            !own.is_empty() || voted.is_some_and(is_apart)
        };
        let doubt = if its.iter().any(|z| is_apart(z.at)) {
            Some(Doubt::TwoZeros)
        } else {
            is_strange.then_some(Doubt::OtherZero)
        };
        Some(Zero {
            at: nearest.at,
            line: Some(nearest.piece),
            doubt,
        })
    }

    /// Two views side by side are one row with two zeros. Does the way from this place to its zero lead over another zero of the row, or
    /// over a number that is measured from another one? Then it is likelier that the number fits this zero by chance. A number that
    /// passes over a zero itself says nothing about the others.
    fn is_across(&self, row: usize, at: f64, zero: &Stub, scale: f64) -> bool {
        let zeros = self.zeros.iter().filter(|z| z.0 == row);
        let zeros: Vec<f64> = zeros.map(|z| z.1.at).collect();
        let is_between = |p: f64, a: f64, b: f64| a.min(b) + ONE < p && p < a.max(b) - ONE;
        let passes = |a: f64, b: f64| zeros.iter().any(|z| is_between(*z, a, b));
        let of_another = |n: &Number| {
            let its = n.lines[0].at;
            let fits = |z: f64| !is_off(n.value, (its - z).abs(), scale);
            let clear = |z: &f64| fits(*z) && !passes(its, *z);
            is_between(its, at, zero.at) && !fits(zero.at) && zeros.iter().any(clear)
        };
        let mut numbers = self.numbers.iter().filter(|n| n.row == row);
        passes(at, zero.at) || numbers.any(of_another)
    }

    /// Where most numbers of a row say that their zero is, and with which scale. None when two places are as good.
    fn voted(&self, row: usize, scale: Option<f64>) -> Option<(f64, f64)> {
        let all: Vec<(f64, f64)> = self
            .numbers
            .iter()
            .filter(|n| n.row == row && !n.lines[0].short)
            .map(|n| (n.value, n.lines[0].at))
            .collect();
        if !(VOTES..=MOST).contains(&all.len()) {
            return None;
        }
        let mut scales: Vec<f64> = scale.into_iter().collect();
        if scale.is_none() {
            for (i, a) in all.iter().enumerate() {
                let by = |b: &(f64, f64)| ((a.0 - b.0) / (a.1 - b.1)).abs();
                let by = all[..i].iter().map(by);
                scales.extend(by.filter(|s| s.is_finite() && *s > 0.0));
            }
        }
        let mut best: Option<(usize, f64, f64)> = None;
        let mut second = 0;
        for by in scales {
            for (value, at) in &all {
                for zero in [at - value / by, at + value / by] {
                    let fits = |n: &&(f64, f64)| !is_off(n.0, (n.1 - zero).abs(), by);
                    let votes = all.iter().filter(fits).count();
                    match best {
                        Some(b) if (b.1 - zero).abs() < 2.0 * ONE => {
                            if votes > b.0 {
                                best = Some((votes, zero, by));
                            }
                        }
                        Some(b) if votes <= b.0 => second = second.max(votes),
                        _ => {
                            second = best.map_or(0, |b| b.0);
                            best = Some((votes, zero, by));
                        }
                    }
                }
            }
        }
        let (votes, zero, by) = best?;
        (votes >= VOTES && votes > second && 2 * votes > all.len()).then_some((zero, by))
    }

    /// The scale that a row without a line at its zero says by itself.
    pub fn scale(&self) -> Option<f64> {
        let mut rows: Vec<usize> = self.numbers.iter().map(|n| n.row).collect();
        rows.dedup();
        rows.into_iter().find_map(|r| Some(self.voted(r, None)?.1))
    }

    /// Each number at its place, with the zero that it fits, or else with the nearest one of its row. New places go into `drawn`.
    pub fn tie(&self, scale: Option<f64>, drawn: &mut Drawn) -> Vec<Tie> {
        drawn.pairs.retain(|d| !d.row);
        // Only of the rows that have no line at their zero.
        let mut voted: HashMap<usize, Option<(f64, f64)>> = HashMap::new();
        for n in &self.numbers {
            if !self.zeros.iter().any(|z| z.0 == n.row) {
                let its = voted.entry(n.row);
                its.or_insert_with(|| self.voted(n.row, scale));
            }
        }
        let mut out = Vec::new();
        for n in &self.numbers {
            let fitting = scale.and_then(|by| {
                let its = voted.get(&n.row).copied().flatten().map(|v| v.0);
                let each = n.lines.iter();
                let mut real = each.filter_map(|l| Some((*l, self.zero_that_fits(n, l, by, its)?)));
                let (line, mut zero) = real.next()?;
                // The likelier line, with a mark when it fits at another one as well.
                if real.any(|(l, _)| (l.at - line.at).abs() > ONE) {
                    zero.doubt = Some(Doubt::TwoZeros);
                }
                Some((line, zero))
            });
            let own = |l: &Stub| {
                let own = self.zeros.iter().filter(|z| z.0 == n.row && z.1.k == l.k);
                own.map(|z| z.1)
                    .min_by(|a, b| (a.at - l.at).abs().total_cmp(&(b.at - l.at).abs()))
            };
            let placed = || {
                let (at, by) = voted.get(&n.row).copied().flatten()?;
                let line = *n
                    .lines
                    .iter()
                    .find(|l| !is_off(n.value, (l.at - at).abs(), by))?;
                let zero = Zero {
                    at,
                    line: None,
                    doubt: Some(Doubt::ZeroPlaced),
                };
                Some((line, zero))
            };
            let nearest = || {
                let line = *n.lines.first().filter(|l| !l.short)?;
                let zero = own(&line)?;
                let zero = Zero {
                    at: zero.at,
                    line: Some(zero.piece),
                    doubt: None,
                };
                Some((line, zero))
            };
            let found = fitting.or_else(placed).or_else(nearest);
            let Some((line, zero)) = found else { continue };
            let long = (line.at - zero.at).abs();
            if long < ONE {
                continue;
            }
            drawn.pairs.push(place_of(&line, &zero));
            out.push(Tie {
                item: n.item,
                got: Got::at_row(drawn.pairs.len() - 1),
                fits: scale.is_some_and(|by| !is_off(n.value, long, by)),
                doubt: zero.doubt,
            });
        }
        out
    }
}

/// From the line of the zero to that of the number, at one level that both lines reach, near the ends at the numbers.
fn place_of(line: &Stub, zero: &Zero) -> Pair {
    let own = line.piece;
    let both = zero.line.map(|z| [z[0].max(own[0]), z[1].min(own[1])]);
    let [low, high] = both.filter(|b| b[1] - b[0] > ONE).unwrap_or(own);
    let off = 2.0_f64.min((high - low) / 2.0);
    let level = if line.out > 0.0 {
        high - off
    } else {
        low + off
    };
    let point = |at: f64| {
        if line.k == 0 {
            [at, level]
        } else {
            [level, at]
        }
    };
    let sign = (line.at - zero.at).signum();
    let long = (line.at - zero.at).abs();
    Pair {
        p: point(zero.at),
        q: point(line.at),
        way: if line.k == 0 {
            [sign, 0.0]
        } else {
            [0.0, sign]
        },
        long,
        inside: true,
        gap: None,
        texts: Vec::new(),
        from: 0.0,
        to: long,
        shut: [true, true],
        of: [usize::MAX; 2],
        alone: false,
        none: false,
        row: true,
        circle: None,
        not: Vec::new(),
        beside: Vec::new(),
    }
}

/// Behind how many places a number of a row is for. The builder knows these words too (plugin/src/build/given.rs), and so does the page
/// (web/page/judge.js).
const PLACES: &str = " places from the zero";

/// Do these words of a size say only that?
pub fn says_places(word: &str) -> bool {
    let many = word.strip_suffix(PLACES);
    many.is_some_and(|n| n.chars().all(|c| c.is_ascii_digit()))
}

/// "2X 40" in a row: two places are at 40, and no length of 40 is there twice. What builds a part takes a count for equal lengths, so
/// it stands in the words.
pub fn as_places(main: &mut Reading) {
    if main.count > 1 {
        main.words.insert(0, format!("{}{PLACES}", main.count));
    }
    (main.count, main.counted) = (1, false);
}

/// Puts the rows into what was found at the arrows. A number that stands at arrows and fits there stays there.
pub fn put(ties: Vec<Tie>, items: &mut [Item], done: &mut Done, is_known: bool) {
    for tie in ties {
        let main = &mut items[tie.item].main;
        if tie.fits {
            // In a row the number before an X is a count: nothing there is as wide as it.
            main.either = None;
        }
        main.doubts.extend(tie.doubt);
        if !is_known {
            main.doubt(Doubt::ZeroUnproved);
        }
        done.insert(tie.item, tie.got);
    }
}
