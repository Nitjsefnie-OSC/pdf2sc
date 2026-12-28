//! Numbered notes on a sheet: which texts are one list, so that no number in it becomes a size. What stands at a line, a
//! circle or a leader of its own is a size and never a note: a list ends there.
//! Provenance: port of `web/page/read-notes.js`, of this repository.

use super::arrows::far_end;
use super::assign::assign;
use super::geometry::{around, box_of, holds};
use super::ground::Ground;
use super::join::{Drawn, Item, candidates};
use super::run::Run;
use crate::shapes::{Point, distance};
use std::collections::HashSet;

/// "12. " or "3) " at the front: the number, and how many letters that is.
fn start(text: &str) -> Option<(u32, usize)> {
    let digits = text.bytes().take_while(u8::is_ascii_digit).count();
    let rest = &text[digits..];
    let known = (1..=2).contains(&digits) && rest.starts_with(['.', ')']);
    let ends = known && (rest.len() == 1 || rest[1..].starts_with(' '));
    let long = digits + rest.len().min(2);
    ends.then(|| Some((text[..digits].parse().ok()?, long)))?
}

fn same(a: &Run, b: &Run) -> bool {
    a.same_way(b) && (a.size - b.size).abs() < 0.15 * a.size
}

fn lettered(r: &Run) -> bool {
    let letters: Vec<bool> = r.text.chars().map(|c| c.is_ascii_alphabetic()).collect();
    letters.windows(2).any(|w| w[0] && w[1])
}

/// A number with words behind it. `left`: where the words begin.
struct Head {
    r: usize,
    words: usize,
    n: i64,
    left: f64,
}

struct Lists<'a> {
    runs: &'a [Run],
    /// The runs with a line of their own, and those that read as a whole size.
    own: &'a HashSet<usize>,
    plain: &'a HashSet<usize>,
}

impl Lists<'_> {
    /// The text behind this one on its line.
    fn next(&self, i: usize) -> Option<usize> {
        let r = &self.runs[i];
        let behind = |k: &usize| {
            let x = &self.runs[*k];
            *k != i
                && (x.y - r.y).abs() < 0.2 * r.size
                && x.x0 > r.x1
                && x.x0 - r.x1 < 4.0 * r.size
                && same(x, r)
        };
        let all = (0..self.runs.len()).filter(behind);
        let first = all.min_by(|a, b| self.runs[*a].x0.total_cmp(&self.runs[*b].x0));
        first.filter(|k| !self.own.contains(k))
    }

    fn heads(&self) -> Vec<Head> {
        let mut out = Vec::new();
        for (i, r) in self.runs.iter().enumerate() {
            let Some((n, long)) = start(&r.text).filter(|_| !self.own.contains(&i)) else {
                continue;
            };
            let words = if long < r.text.len() {
                Some(i)
            } else {
                self.next(i)
            };
            let Some(words) = words.filter(|w| lettered(&self.runs[*w])) else {
                continue;
            };
            let part = long as f64 / r.text.chars().count() as f64;
            let left = if words == i {
                r.x0 + (r.x1 - r.x0) * part
            } else {
                self.runs[words].x0
            };
            let n = i64::from(n);
            out.push(Head {
                r: i,
                words,
                n,
                left,
            });
        }
        out
    }

    /// Does the word NOTES stand above it?
    fn titled(&self, h: &Head) -> bool {
        let r = &self.runs[h.r];
        self.runs.iter().any(|o| {
            let up = o.text.to_uppercase();
            let word = up.strip_prefix("GENERAL ").unwrap_or(&up);
            ["NOTE", "NOTES", "NOTE:", "NOTES:"].contains(&word)
                && same(o, r)
                && o.y > r.y
                && o.y - r.y < 3.5 * r.size
                && (o.x0 - r.x0).abs() < 6.0 * r.size
        })
    }

    /// A list has a number 2 below a number 1 and so on, in one column.
    fn numbered(&self, h: &Head, heads: &[Head]) -> bool {
        let r = &self.runs[h.r];
        heads.iter().any(|o| {
            let q = &self.runs[o.r];
            let x = |i: usize| self.runs[i].x0;
            let apart = (r.x0 - q.x0).abs().min((x(h.words) - x(o.words)).abs());
            (o.n - h.n).abs() == 1
                && (o.n - h.n) as f64 * (r.y - q.y) > 0.0
                && (r.y - q.y).abs() < 16.0 * r.size
                && same(r, q)
                && apart < 0.8 * r.size
        })
    }

    /// The whole line, also when it is in pieces; then line by line down. A line that goes on below has words, or begins
    /// where the words began. A size that stands apart from the words, or below the number, is none of them.
    fn follow(&self, h: &Head, out: &mut HashSet<usize>) {
        let r = &self.runs[h.r];
        out.insert(h.r);
        let mut line = Some(h.words);
        for _ in 0..12 {
            let Some(first) = line else { break };
            out.insert(first);
            let mut last = first;
            while let Some(piece) = self.next(last) {
                let away = self.runs[piece].x0 - self.runs[last].x1 > 1.5 * r.size;
                if out.contains(&piece) || (self.plain.contains(&piece) && away) {
                    break;
                }
                out.insert(piece);
                last = piece;
            }
            let y = self.runs[first].y;
            let under = |k: &usize| {
                let o = &self.runs[*k];
                o.y < y - 0.8 * r.size
                    && y - o.y < 2.0 * r.size
                    && o.x0 > r.x0 - 0.3 * r.size
                    && o.x0 < h.left + 2.0 * r.size
                    && same(o, r)
            };
            let below = (0..self.runs.len())
                .filter(under)
                .max_by(|a, b| self.runs[*a].y.total_cmp(&self.runs[*b].y));
            line = below.filter(|k| {
                let o = &self.runs[*k];
                !self.own.contains(k)
                    && !out.contains(k)
                    && start(&o.text).is_none()
                    && ((o.x0 - h.left).abs() < 0.8 * r.size
                        || (h.words == h.r && lettered(o) && !self.plain.contains(k)))
            });
        }
    }

    fn all(&self) -> HashSet<usize> {
        let heads = self.heads();
        let mut out = HashSet::new();
        for h in &heads {
            if self.numbered(h, &heads) || self.titled(h) {
                self.follow(h, &mut out);
            }
        }
        out
    }
}

/// Does a line with an arrow at its far end, straight or with one bend, lead to this run? A line without an arrow counts when
/// it ends right before or behind the run, level with it. The sides of a box around the list and a line under a word do not.
fn led(ground: &Ground, r: &Run, drawn: &Drawn) -> bool {
    let arrows = &drawn.arrows;
    let tipped = |p: Point| {
        let here = arrows.tips.within(around(p, 40.0)).into_iter();
        here.map(|i| &arrows.all[i])
            .any(|a| distance(a.tip, p) < a.long + 1.0)
    };
    let area = box_of(&r.corners(1.1 * r.size));
    let beside = |p: Point, q: Point| {
        let ([x, y], [u, _]) = (r.local(p), r.local(q));
        let left = x <= r.x0 + 0.3 * r.size;
        let ends = if left {
            u < x - r.size
        } else {
            x >= r.x1 - 0.3 * r.size && u > x + r.size
        };
        y > r.low && y < r.high && ends
    };
    ground.lines_in(area).into_iter().any(|(i, [a, b])| {
        [(a, b), (b, a)].into_iter().any(|(here, far)| {
            holds(area, here, 0.0)
                && !holds(area, far, 0.0)
                && (beside(here, far)
                    || tipped(far)
                    || arrows
                        .ends
                        .within(around(far, 0.6))
                        .into_iter()
                        .any(|l| l != i && tipped(far_end(ground.lines[l].ends, far))))
        })
    })
}

/// Which items belong to a list of notes, by the numbers of their runs.
pub fn in_lists(items: &[Item], runs: &[Run], ground: &Ground, drawn: &Drawn) -> HashSet<usize> {
    let sure = items.iter().filter(|i| i.main.is_size() && !i.main.loose);
    let plain: HashSet<usize> = sure.map(|i| i.id).collect();
    let lists = |own: &HashSet<usize>| {
        let plain = &plain;
        Lists { runs, own, plain }.all()
    };
    // Only a page with a list needs to know what stands at a line.
    let first = lists(&HashSet::new());
    if !items.iter().any(|i| first.contains(&i.id)) {
        return HashSet::new();
    }
    // Each text by itself: the lines of a list right below each other are no callout that shares a leader.
    let list = candidates(items, None, drawn, ground).list;
    let mut own: HashSet<usize> = assign(items, &list, drawn, None, &[])
        .keys()
        .map(|i| items[*i].id)
        .collect();
    // A thread, a chamfer or a depth has no size to put at a line, but it can have a leader of its own.
    for i in items {
        let called = plain.contains(&i.id) || !i.main.is_size();
        if first.contains(&i.id)
            && called
            && start(&runs[i.id].text).is_none()
            && led(ground, &runs[i.id], drawn)
        {
            own.insert(i.id);
        }
    }
    let mut all = lists(&own);
    all.retain(|i| !own.contains(i));
    all
}
