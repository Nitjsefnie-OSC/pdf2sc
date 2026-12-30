//! Two checks that need no scale. The numbers of a row add up to the number over all of them; and the same two edges have
//! the same number, in one view and in two that stand in line. Both look only at ties that were made, and both raise a doubt, never
//! a change.
//! Provenance: original code. That a size is given once and that a second one may not disagree is rule 158 of
//! docs/standards/RULES.md on the branch `issue-301-rules`; the sum of a row is school arithmetic.

use crate::doubt::Doubt;
use crate::drawn::Number;
use crate::geometry::{cross, dot, minus, unit};
use crate::places::{Place, Way};
use crate::scales::decimals;
use crate::whole::is_drawn;
use pdf2sc_sheet::{Point, Shows, Sort};

/// Two ends are one, in points.
const SAME: f64 = 1.0;
/// So far off can a value be that was converted and kept with six digits.
const NOISE: f64 = 1e-6;
/// No more rows are tried for one size.
const MOST_TRIES: usize = 2000;

/// A tied size between two tips: its number, its direction, and from where to where it goes along it.
struct Laid {
    number: usize,
    view: Option<usize>,
    way: Point,
    low: f64,
    high: f64,
    value: f64,
    /// Half of the last digit that is written.
    rounded: f64,
}

fn laid(numbers: &[&Number], places: &[Place], at: &[Option<usize>]) -> Vec<Laid> {
    let mut out = Vec::new();
    for (n, place) in at.iter().enumerate() {
        let Some(place) = place.map(|p| &places[p]) else {
            continue;
        };
        let reading = &numbers[n].reading;
        let is_length = place.span.shows == Shows::Length && place.way != Way::Leader;
        if !is_length || !is_drawn(numbers[n]) || reading.sort == Sort::Radius {
            continue;
        }
        let Some(mut way) = unit(minus(place.tips[1], place.tips[0])) else {
            continue;
        };
        if way[0] < -1e-6 || (way[0].abs() <= 1e-6 && way[1] < 0.0) {
            way = [-way[0], -way[1]];
        }
        let (a, b) = (dot(place.tips[0], way), dot(place.tips[1], way));
        out.push(Laid {
            number: n,
            view: place.span.view,
            way,
            low: a.min(b),
            high: a.max(b),
            value: reading.value.unwrap_or(0.0),
            rounded: 0.5
                * 10f64.powi(-(decimals(&reading.text, reading.value.unwrap_or(0.0)) as i32)),
        });
    }
    out
}

/// Walks from `at` to the end of `whole` over sizes that follow each other, and gives each row that gets there. False: the
/// tries are used up, and there may be more rows.
fn walk(
    all: &[Laid],
    whole: &Laid,
    at: f64,
    row: &mut Vec<usize>,
    found: &mut Vec<Vec<usize>>,
    tries: &mut usize,
) -> bool {
    if (at - whole.high).abs() <= SAME {
        if row.len() >= 2 {
            found.push(row.clone());
        }
        return true;
    }
    for (i, one) in all.iter().enumerate() {
        let follows = one.view == whole.view
            && cross(one.way, whole.way).abs() < 0.02
            && (one.low - at).abs() <= SAME
            && one.high <= whole.high + SAME
            && one.number != whole.number
            && !row.contains(&i);
        if !follows {
            continue;
        }
        if *tries >= MOST_TRIES {
            return false;
        }
        *tries += 1;
        row.push(i);
        let is_done = walk(all, whole, one.high, row, found, tries);
        row.pop();
        if !is_done {
            return false;
        }
    }
    true
}

/// Can the last digits of the members explain that a row differs from the size over all of it by so much? Three members or
/// more, and no more than one of the last digit of each. Some(true): their decimals alone do, and the size over all has the
/// mark. Some(false): only whole numbers do, less than one each, and each size of the row has it.
/// The rule: https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8198681222, and for whole numbers
/// https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8199953700 (docs/decisions/301-sanity.md).
fn rounded(members: &[&Laid], differs: f64) -> Option<bool> {
    if members.len() < 3 {
        return None;
    }
    let digits = |some: &dyn Fn(&Laid) -> bool| -> f64 {
        let of = members.iter().filter(|m| some(m));
        of.map(|m| 2.0 * m.rounded).sum()
    };
    if differs <= digits(&|m| m.rounded < 0.5) + 1e-9 {
        return Some(true);
    }
    (differs < digits(&|_| true) - 1e-9).then_some(false)
}

/// The doubts of the ties, each with the number that it is about. `at`: the place of each number, or none.
/// `in_line`: are these two views in one group?
pub fn checked(
    numbers: &[&Number],
    places: &[Place],
    at: &[Option<usize>],
    in_line: &dyn Fn(usize, usize) -> bool,
) -> Vec<(usize, Doubt)> {
    let all = laid(numbers, places, at);
    let mut out: Vec<(usize, Doubt)> = Vec::new();
    for whole in &all {
        let (mut found, mut tries) = (Vec::new(), 0);
        let is_done = walk(
            &all,
            whole,
            whole.low,
            &mut Vec::new(),
            &mut found,
            &mut tries,
        );
        if !is_done {
            out.push((whole.number, Doubt::RowNotChecked));
        }
        for row in found {
            let sum: f64 = row.iter().map(|i| all[*i].value).sum();
            let differs = (sum - whole.value).abs();
            if differs <= NOISE * (row.len() + 1) as f64 {
                continue;
            }
            let members: Vec<&Laid> = row.iter().map(|i| &all[*i]).collect();
            let (doubt, only_whole) = match rounded(&members, differs) {
                Some(decimals) => (Doubt::RowRounded { parts_say: sum }, decimals),
                None => (Doubt::RowOff { parts_say: sum }, false),
            };
            let parts = members.iter().map(|m| m.number).filter(|_| !only_whole);
            for n in parts.chain([whole.number]) {
                if !out.contains(&(n, doubt.clone())) {
                    out.push((n, doubt.clone()));
                }
            }
        }
    }
    for (i, a) in all.iter().enumerate() {
        for b in &all[i + 1..] {
            let (Some(v), Some(w)) = (a.view, b.view) else {
                continue;
            };
            let same_edges = (v == w || in_line(v, w))
                && cross(a.way, b.way).abs() < 0.02
                && (a.low - b.low).abs() <= SAME
                && (a.high - b.high).abs() <= SAME;
            if same_edges && (a.value - b.value).abs() > 2.0 * NOISE {
                let doubt = |says: f64| {
                    if v == w {
                        Doubt::SameEdges { says }
                    } else {
                        Doubt::OtherView { says }
                    }
                };
                out.push((a.number, doubt(b.value)));
                out.push((b.number, doubt(a.value)));
            }
        }
    }
    out
}
