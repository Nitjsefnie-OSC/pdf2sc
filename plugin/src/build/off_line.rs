//! A size that a middle line gives a place with (#383), and whose number is not as long as its line: it says "check this". The second
//! check of the importer (slices/11-check/src/exact.rs) names such a number on every sheet. The web page and the panel do not run it, and
//! the slack of `sane.rs` is wider, so for these places the builder itself says it, as strictly as that check. The part is not changed.
//! Provenance: original code; plane geometry. The margins are those of `exact.rs`, and go when the page runs the check.

use super::not_to_scale::{no_witness, sizes};
use super::open_notes::CHECK_THESE;
use super::page::{MARK_OFF, near};
use super::plan::Plan;
use super::sane::rounded;
use super::scale::scale;
use super::sheet::{Length, Marked, Sheet};
use crate::assume::is_measured;
use crate::file::{File, Unit};
use crate::measure::tidy;

/// Behind the name of the size.
pub const OFF_ITS_LINE: &str = "does not fit its line, which is";
/// Points: what the places of a file are off by as they are written, and the slack where fewer than three lengths say how exact it is.
const GRAIN: f64 = 0.012;
const UNKNOWN: f64 = 0.2;
/// Share by which sizes that agree on a scale may differ in it, as after rounding.
const AS_ROUNDED: f64 = 0.02;
/// Share by which the scale of the file may differ from theirs.
const THE_SAME: f64 = 0.002;

/// How many mm of the part a point of the page is. The file has it from one size, and that one can have been corrected since: where
/// most lengths agree on another one, that one counts. None of it comes from the part.
pub fn agreed(sheet: &Sheet, by: f64) -> f64 {
    let long = sheet.sizes.iter().filter_map(|m| match m {
        Marked::Length(_, mm, _, [a, b]) if (a - b).abs() > 1.0 => Some(((a - b).abs(), *mm)),
        _ => None,
    });
    let mut long: Vec<(f64, f64)> = long.map(|(points, mm)| (mm / points, points)).collect();
    long.sort_by(|a, b| a.0.total_cmp(&b.0));
    // The middle one, a long one counting for more: rounding shows least there, and one wrong size does not move it.
    let half = long.iter().map(|l| l.1).sum::<f64>() / 2.0;
    let mut sum = 0.0;
    let middle = long.iter().find(|l| {
        sum += l.1;
        sum >= half
    });
    let Some((middle, _)) = middle.copied() else {
        return by;
    };
    let fits = |k: f64, share: f64| (k / middle - 1.0).abs() < share;
    let most: Vec<_> = long.iter().filter(|l| fits(l.0, AS_ROUNDED)).collect();
    if fits(by, THE_SAME) || most.len() < 2 || 2 * most.len() <= long.len() {
        return by;
    }
    // All that agree say it more exactly than one that is rounded.
    let squares = |of: fn(f64) -> f64| most.iter().map(|(k, p)| of(*k) * p * p).sum::<f64>();
    squares(|k| k) / squares(|_| 1.0)
}

/// Where the lines of this view end and its rounds have their middles, along the paper's k.
fn places(sheet: &Sheet, view: usize, k: usize) -> Vec<f64> {
    let shown = &sheet.views[view];
    let parts = [&shown.seen, &shown.hidden];
    let ends = parts.iter().flat_map(|all| &all.lines);
    let ends = ends.flat_map(|l| [l.0[k], l.1[k]]);
    let middles = parts.iter().flat_map(|all| &all.arcs).map(|c| c.centre[k]);
    ends.chain(middles).collect()
}

/// Whether a length ends at a middle line of the outline where the part has nothing (middle_line.rs).
pub fn from_the_middle(sheet: &Sheet, view: usize, k: usize, ends: [f64; 2]) -> bool {
    let bounds = sheet.views[view].bounds;
    let middle = (bounds[k] + bounds[k + 2]) / 2.0;
    let at = |e: f64| near(e, middle, MARK_OFF);
    let is_empty = || !places(sheet, view, k).into_iter().any(at);
    sheet.evens.contains(&(view, k)) && ends.into_iter().any(at) && is_empty()
}

/// How long the line of a length is, in points. A mark names a line or the middle of a round, and that one is more exact.
fn line_of(sheet: &Sheet, (_, _, k, ends): &Length) -> f64 {
    let views = 0..sheet.views.len();
    let all: Vec<f64> = views.flat_map(|v| places(sheet, v, *k)).collect();
    let [a, b] = ends.map(|e| {
        let here = all.iter().copied().filter(|at| near(*at, e, MARK_OFF));
        let nearest = here.min_by(|p, q| (p - e).abs().total_cmp(&(q - e).abs()));
        nearest.unwrap_or(e)
    });
    (a - b).abs()
}

/// mm: half of the last digit that stands there, as `last_digit` of the check has it.
fn half(file: &File, i: usize) -> f64 {
    let decimals = rounded(file, i);
    if decimals > 0.0 {
        return decimals;
    }
    let text = file.dimensions[i].text.as_deref().unwrap_or_default();
    let under = text.split_once('/').and_then(|(_, under)| {
        let digits = under.split(|c: char| !c.is_ascii_digit()).next()?;
        digits.parse::<f64>().ok().filter(|n| *n > 0.0)
    });
    0.5 * file.drawing.unit.map_or(1.0, Unit::factor) / under.unwrap_or(1.0)
}

/// The sizes by which such a place goes and whose number their line does not say, each with how long the line is in mm.
fn off(file: &File, plan: &Plan) -> Vec<(usize, f64)> {
    let sheet = &plan.sheet;
    if sheet.evens.is_empty() || no_witness(file).is_some() {
        return Vec::new();
    }
    let Some(by) = scale(&file.drawing).map(|by| agreed(sheet, by)) else {
        return Vec::new();
    };
    let factor = file.drawing.unit.map_or(1.0, Unit::factor);
    let not_to_scale = sizes(file);
    // Only the number that stands there: one that shares what its chain lacks is another one.
    let is_written = |l: &Length| {
        let its = file.dimensions.get(l.0).filter(|d| !is_measured(d));
        let value = its.and_then(|d| d.value);
        value.is_some_and(|v| near(v * factor, l.1, 1e-6)) && !not_to_scale.contains(&l.0)
    };
    let all = sheet.lengths().filter(is_written);
    let all: Vec<(Length, f64)> = all.map(|l| (l, line_of(sheet, &l))).collect();
    let far = |(l, long): &(Length, f64)| (long - l.1 / by).abs();
    let mut sorted: Vec<f64> = all.iter().map(far).collect();
    sorted.sort_by(f64::total_cmp);
    let larger = file.drawing.larger.unwrap_or(1.0);
    let exact = match sorted.len() {
        0..3 => UNKNOWN * larger,
        n => (GRAIN * larger).max(4.0 * sorted[n / 2]),
    };
    let is_its = |(size, _, k, ends): &Length| {
        let at_line = |v: usize| from_the_middle(sheet, v, *k, *ends);
        plan.even.contains(size) || (0..sheet.views.len()).any(at_line)
    };
    let is_off = |one: &&(Length, f64)| {
        let digit = half(file, one.0.0) / by + GRAIN * larger;
        is_its(&one.0) && far(one) > exact.max(digit)
    };
    let off = all.iter().filter(is_off);
    off.map(|(l, long)| (l.0, long * by)).collect()
}

/// The plan, and "check this" at each of these sizes: in the importer and on the page by `rounded`, in the panel by `assumed`.
pub fn held_to_its_line(file: &File, mut plan: Plan) -> Plan {
    let unit = file.drawing.unit.unwrap_or(Unit::Mm);
    for (i, mm) in off(file, &plan) {
        let digit = 2.0 * half(file, i);
        let long = tidy((mm / digit).round() * digit / unit.factor(), 4);
        let why = format!("{OFF_ITS_LINE} {long} {} long", unit.sign());
        plan.assumed
            .push(format!("{CHECK_THESE}{{{i}}}, because it {why}"));
        plan.rounded
            .push((i, format!("{{{i}}} {why}: check the number")));
    }
    plan
}
