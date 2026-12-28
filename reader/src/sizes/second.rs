//! The second unit of a size, right above or below it: 25.40 over 1.000.
//! Provenance: port of `secondUnit` in `web/page/read-join.js`, of this repository. Two numbers that are the same only when the
//! inches are rounded stay two sizes here, and both are asked about.

use super::Unit;
use super::doubt::{Doubt, Later};
use super::join::Item;
use super::run::over;

fn digits(item: &Item) -> i32 {
    let part = item.main.text.split_once(['.', ',']);
    part.map_or(0, |(_, p)| p.chars().count() as i32)
}

/// A whole number in brackets can be a count.
fn may_count(text: &str) -> bool {
    let inner = text
        .trim()
        .strip_prefix('(')
        .and_then(|t| t.strip_suffix(')'));
    inner.is_some_and(|t| !t.trim().is_empty() && t.trim().bytes().all(|c| c.is_ascii_digit()))
}

fn can_be_one(i: &Item) -> bool {
    i.main.is_size() && i.main.value.is_some() && !i.main.has(Later::Depth)
}

/// Takes the runs out of `items` that are only the second unit of another one, and gives their numbers. The size that stays
/// covers both.
pub fn second_units(items: &mut Vec<Item>, unit: Option<Unit>) -> Vec<usize> {
    let mut gone = vec![false; items.len()];
    for i in 0..items.len() {
        for k in 0..items.len() {
            if i == k || gone[i] || gone[k] || !can_be_one(&items[i]) || !can_be_one(&items[k]) {
                continue;
            }
            // `i` in millimeters and `k` in inches.
            let (a, b) = (&items[i], &items[k]);
            let (Some(mm), Some(inch)) = (a.main.value, b.main.value) else {
                continue;
            };
            if (a.run.y - b.run.y).abs() > 2.0 * a.run.size
                || !a.run.same_way(&b.run)
                || over(&a.run, &b.run) < 0.0
            {
                continue;
            }
            // Square brackets say that it is a second unit: then only the last digit is rounded, .8 [.03].
            let bracket = [a, b].iter().any(|x| x.run.text.contains(['[', ']']));
            let miss = (mm / 25.4 - inch).abs();
            let kinds = a.main.sort != b.main.sort && a.main.signed && b.main.signed;
            if miss > 0.6 * 10_f64.powi(-digits(b)) || kinds || (unit.is_none() && !bracket) {
                continue;
            }
            if !bracket && miss > 0.03 * inch {
                if a.main.sort == b.main.sort && inch < 1.0 && digits(b) > 1 {
                    let (one, two) = (a.run.text.clone(), b.run.text.clone());
                    items[i].main.doubt(Doubt::Rough(two));
                    items[k].main.doubt(Doubt::Rough(one));
                }
                continue;
            }
            let own = unit.unwrap_or(if b.run.text.starts_with('[') {
                Unit::Mm
            } else {
                Unit::Inch
            });
            let (main, other) = if own == Unit::Mm { (i, k) } else { (k, i) };
            gone[other] = true;
            let second = items[other].clone();
            let main = &mut items[main];
            if unit.is_none() {
                main.main.unit.get_or_insert(own);
            }
            let r = &mut main.run;
            (r.x0, r.x1) = (r.x0.min(second.run.x0), r.x1.max(second.run.x1));
            (r.low, r.high) = (r.low.min(second.run.low), r.high.max(second.run.high));
            r.row = None;
            r.from.extend(&second.run.from);
            if may_count(&second.run.text) {
                main.main.doubt(Doubt::NotYet(Later::Count));
            }
            // What only the other one says is not lost with it.
            let more = |d: &Doubt| *d != Doubt::SquareBrackets && !main.main.doubts.contains(d);
            if second.main.doubts.iter().any(more) {
                main.main.doubt(Doubt::OtherSays(second.run.text));
            }
        }
    }
    let ids = items.iter().zip(&gone).filter(|(_, g)| **g);
    let ids = ids.map(|(i, _)| i.id).collect();
    let mut left = gone.into_iter();
    items.retain(|_| !left.next().unwrap_or(false));
    ids
}
