//! Arrow heads that are too slim, too small or too blurred for the ink alone: a head of six pixels on a line of four is a flat bump
//! in black and white, and no ramp. Here the grey of the picture is weighed across the line, step by step along it, to parts of a
//! pixel: a head is where that weight falls evenly towards the tip, on both sides alike, and ends at once at its back.
//! Provenance: original code. Weighing grey across a line is common practice.

use super::arrows::Arrow;
use super::grey::Grey;
use super::profile::{Profile, ramp};
use crate::shapes::Point;

/// What is seen along one line.
pub struct Weighed<'a> {
    pub pic: &'a Grey,
    pub paper: f64,
    pub cap: f64,
    pub p: &'a Profile,
    /// Steps of the profile where another line crosses.
    pub crossings: &'a [f64],
}

/// How much ink lies to each side of a place on the line, in pixels of full ink.
fn sides(pic: &Grey, paper: f64, at: Point, normal: Point, reach: f64) -> [f64; 2] {
    let dark = |s: f64| {
        let g = pic.between(at[0] + normal[0] * s, at[1] + normal[1] * s);
        ((paper - g) / paper).max(0.0)
    };
    let middle = dark(0.0) / 4.0;
    [-1.0, 1.0].map(|side| {
        let (mut sum, mut s) = (middle, 0.5);
        while s <= reach {
            let v = dark(side * s);
            if v < 0.06 {
                break;
            }
            sum += v / 2.0;
            s += 0.5;
        }
        sum
    })
}

fn part(mut all: Vec<f64>, share: f64) -> f64 {
    all.sort_by(f64::total_cmp);
    let at = (all.len() as f64 * share) as usize;
    all.get(at.min(all.len().saturating_sub(1)))
        .copied()
        .unwrap_or(0.0)
}

impl Weighed<'_> {
    /// The heads on this line that `known` does not have yet.
    pub fn heads(&self, known: &[Arrow]) -> Vec<Arrow> {
        let (p, cap) = (self.p, self.cap);
        let n = p.out.len();
        let across = [-p.way[1], p.way[0]];
        let both: Vec<[f64; 2]> = (0..n)
            .map(|i| {
                let on = i as f64 - p.over;
                let at = [0, 1].map(|k| p.a[k] + p.way[k] * on);
                sides(self.pic, self.paper, at, across, 0.8 * cap)
            })
            .collect();
        let weight: Vec<f64> = both.iter().map(|b| b[0] + b[1]).collect();
        // How dark the line itself is: a grey line weighs less than a black one of the same width.
        let inked: Vec<f64> = weight.iter().copied().filter(|w| *w > 0.2).collect();
        if inked.len() < (0.6 * cap) as usize {
            return Vec::new();
        }
        let plain = part(inked, 0.3);
        let limit = 1.25 * plain + 0.25;
        let wall = |i: usize| p.out[i].abs() >= 1.6 * cap || weight[i] > 4.0 * plain + 0.2 * cap;
        let mut out = Vec::new();
        let mut i = 0;
        while i < n {
            if weight[i] <= limit || wall(i) {
                i += 1;
                continue;
            }
            let more = (i..n)
                .take_while(|k| weight[*k] > limit && !wall(*k))
                .count();
            let j = i + more - 1;
            if let Some(a) = self.head([i, j], &weight, &both, plain)
                && known
                    .iter()
                    .chain(&out)
                    .all(|o| (o.s - a.s).abs() > 0.6 * cap)
            {
                out.push(a);
            }
            i = j + 1;
        }
        out
    }

    /// The head in a run of steps that weigh more than the line, if it is one.
    fn head(
        &self,
        [i, j]: [usize; 2],
        weight: &[f64],
        both: &[[f64; 2]],
        plain: f64,
    ) -> Option<Arrow> {
        let (p, cap) = (self.p, self.cap);
        let n = (j - i + 1) as f64;
        if n < 0.3 * cap || n > 3.2 * cap {
            return None;
        }
        // Blur makes the back a short slope of its own: the head is measured from its front to where it weighs most.
        let top = (i..=j).max_by(|a, b| weight[*a].total_cmp(&weight[*b]))?;
        let back = if top - i > j - top { j } else { i };
        let (from, to) = (
            top.min(if back == j { i } else { j }),
            top.max(if back == j { i } else { j }),
        );
        let most = weight[top];
        if (top as f64 - back as f64).abs() > 0.15 * cap + 2.5
            || most < plain + (0.05 * cap).max(1.0)
        {
            return None;
        }
        // A slash or a dot on the line is a hill, as long up as down. A head is long up, and short down.
        // Towards the tip it goes on falling below what the line weighs, where the run has ended already.
        let ahead: isize = if back == j { -1 } else { 1 };
        let front = if back == j { i } else { j };
        let at = |d: isize| {
            front
                .checked_add_signed(ahead * d)
                .and_then(|k| weight.get(k))
        };
        let falls =
            |d: &isize| matches!((at(*d - 1), at(*d)), (Some(a), Some(b)) if b < a && *b > 0.0);
        let on = (1..(cap as isize)).take_while(falls).count();
        let (rise, fall) = ((to - from + on) as f64, (top as f64 - back as f64).abs());
        if rise < 0.3 * cap || rise < 2.5 * fall {
            return None;
        }
        let r = ramp(weight, from, to)?;
        if r.fit < 0.85 || !(0.07..1.4).contains(&r.slope.abs()) || (r.slope > 0.0) != (back == j) {
            return None;
        }
        // Both sides of the line carry it. A line that meets this one from one side grows the same way, on that side alone.
        // The line itself can lie a little to one side of the middle that was fitted: only what is more than the line counts.
        let own = |k: usize| {
            part(
                both.iter().map(|b| b[k]).filter(|v| *v > 0.05).collect(),
                0.3,
            )
        };
        let own = [own(0), own(1)];
        let more = |b: &[f64; 2]| [0, 1].map(|k| (b[k] - own[k]).max(0.0));
        let sum = |k: usize| both[i..=j].iter().map(|b| more(b)[k]).sum::<f64>();
        let (left, right) = (sum(0), sum(1));
        // And at each step alike: a stroke that crosses aslant is first on one side, then on the other.
        let apart: f64 = both[from..=to]
            .iter()
            .map(|b| (more(b)[0] - more(b)[1]).abs())
            .sum();
        let all: f64 = both[from..=to]
            .iter()
            .map(|b| more(b)[0] + more(b)[1])
            .sum();
        if left.min(right) < 0.33 * left.max(right) || apart > 0.55 * all {
            return None;
        }
        // Behind it its line goes on, no heavier than before.
        let away: isize = if back == j { 1 } else { -1 };
        let behind = (2..(0.5 * cap) as isize + 2)
            .filter_map(|d| weight.get(back.checked_add_signed(away * d)?));
        let behind: Vec<f64> = behind.copied().collect();
        let lined = behind
            .iter()
            .filter(|w| **w > 0.5 * plain && **w <= 1.25 * plain + 0.25);
        if behind.len() < (0.3 * cap) as usize || (lined.count() as f64) < 0.8 * behind.len() as f64
        {
            return None;
        }
        // Next to a line that crosses, blur grows towards it; a head falls towards it.
        let beside =
            |k: usize| (1..4).any(|d| p.out.get(k + d).is_some_and(|v| v.abs() >= 1.6 * cap));
        let before = |k: usize| (1..4).any(|d| k >= d && p.out[k - d].abs() >= 1.6 * cap);
        if (back == j && beside(j)) || (back == i && before(i)) {
            return None;
        }
        // The tip stands at the middle of the line that it touches, or where the slope comes to nothing.
        let front = front as f64;
        let near = self.crossings.iter().copied();
        let near = near.filter(|c| (c - r.zero).abs() < 0.5 * cap && (c - front).abs() < 0.5 * cap);
        let stop = near.min_by(|a, b| (a - front).abs().total_cmp(&(b - front).abs()));
        let size = (top as f64 - stop.unwrap_or(r.zero)).abs();
        if size < 0.4 * cap || size > 3.4 * cap || most > 1.2 * size {
            return None;
        }
        let s = stop.unwrap_or(r.zero) - p.over;
        Some(Arrow {
            tip: [0, 1].map(|k| p.a[k] + p.way[k] * s),
            way: if r.slope > 0.0 {
                p.way.map(|v| -v)
            } else {
                p.way
            },
            long: size,
            wide: most,
            line: plain,
            stop: stop.is_some(),
            fit: r.fit,
            s,
            weighed: true,
        })
    }
}
