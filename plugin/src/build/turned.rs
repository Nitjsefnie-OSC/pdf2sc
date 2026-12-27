//! Turned parts: the half of the side view above its middle, turned once around, and the hollows that a
//! hatched section shows cut out of it. Grooves are part of the outline.
//! Provenance: original code, the same rules as tools/roundtrip/rebuild.py of this repository.

use super::corners::{Side, Spot};
use super::follows::on_a_turned_part;
use super::num::Num;
use super::page::{Group, Line, Role, TOUCH, View, circle, dist, near};
use super::places::Solver;
use super::steps::{How, Script};
use super::{Draft, Given, Res, measured, stop};
use crate::file::Kind;
use std::cell::RefCell;
use std::collections::BTreeSet;

/// An end view without the marks of a section line, which stand outside of its circle but may touch it, and how many these are.
pub fn without_marks(v: View) -> (View, usize) {
    let widest = v.arcs.iter().max_by(|a, b| a.radius.total_cmp(&b.radius));
    let Some(c) = widest.filter(|c| c.whole()).copied() else {
        return (v, 0);
    };
    let beyond = |p: [f64; 2]| {
        (p[1] - c.centre[1]).abs() > c.radius - 0.5 && (p[0] - c.centre[0]).abs() < c.radius
    };
    let outside = |(a, b): &Line| {
        beyond(*a) && beyond(*b) && beyond([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0])
    };
    if v.lines.is_empty() || !v.lines.iter().all(outside) {
        return (v, 0);
    }
    let mut clean = View::new(Vec::new(), &v.arcs);
    (clean.dashed, clean.middles) = (v.dashed, v.middles);
    (clean, v.lines.len())
}

/// The number of the view of a turned part from its side: no arcs in it, and nothing but circles about one
/// middle in the others.
pub fn turned_view(views: &[View]) -> Option<usize> {
    let mut flat = (0..views.len()).filter(|i| views[*i].arcs.is_empty());
    let side = flat.next().filter(|_| views.len() <= 3)?;
    if flat.next().is_some() {
        return None;
    }
    let middle = |v: &View| (v.y0 + v.y1) / 2.0;
    let round = |v: &View| {
        v.lines.is_empty()
            && v.arcs
                .iter()
                .all(|c| c.whole() && dist(c.centre, v.arcs[0].centre) < 0.6)
            && near(middle(v), middle(&views[side]), 1.0)
    };
    let mut ends = (0..views.len()).filter(|i| *i != side);
    ends.all(|i| round(&views[i])).then_some(side)
}

/// The side view of a turned part is the front view, and the others show its ends. `first`: in first-angle projection.
pub fn turned_roles(views: &mut [View], side: usize, first: bool) {
    let middle = views[side].x0;
    for (k, v) in views.iter_mut().enumerate() {
        v.role = match (k == side, (v.x1 < middle) != first) {
            (true, _) => Role::Front,
            (_, true) => Role::Left,
            (_, false) => Role::Right,
        };
    }
}

/// Whether a line goes aslant as hatching does. The places of a file can be rounded, to about 0.12 of a point.
pub fn aslant((a, b): &Line) -> bool {
    near((a[0] - b[0]).abs(), (a[1] - b[1]).abs(), 0.25)
}

/// How many slanted lines of a section does this view have?
pub fn hatching(groups: &[Group], side: &View) -> usize {
    let slanted = |(a, b): &Line| {
        aslant(&(*a, *b))
            && dist(*a, *b) > 0.7
            && side.holds(a)
            && side.holds(b)
            && !side.lines.contains(&(*a, *b))
    };
    let whole = groups.iter().filter(|g| !g.dash);
    let lines = whole.flat_map(|g| &g.lines);
    lines.filter(|l| slanted(l)).count()
}

/// The diameters of a profile in words, from left to right.
fn diameters(profile: &[Spot]) -> String {
    let mut wide: Vec<String> = Vec::new();
    for [_, r] in profile.iter().filter(|p| p[1].value > 0.0) {
        let text = r.times(2.0).text();
        if wide.last() != Some(&text) {
            wide.push(text);
        }
    }
    match wide.as_slice() {
        [one] => format!("with the diameter {one}"),
        _ => format!("with the diameters {} from left to right", wide.join(", ")),
    }
}

/// The diameters by their half width on the page.
struct Known {
    all: Vec<(f64, Num)>,
    shown: RefCell<BTreeSet<usize>>,
}

impl Known {
    fn radius(&self, on_page: f64) -> Res<Num> {
        let off = |i: &usize| (self.all[*i].0 - on_page).abs();
        let best = (0..self.all.len()).min_by(|a, b| off(a).total_cmp(&off(b)));
        let best = best.filter(|i| off(i) < TOUCH).ok_or_else(|| {
            let about = format!("{} wide in the side view", measured(2.0 * on_page));
            stop("a diameter without a size", &about)
        })?;
        self.shown.borrow_mut().insert(best);
        Ok(self.all[best].1.clone())
    }
}

/// Straight sides from place to place, without those that have no length, and one side for two that go on
/// in the same direction.
fn polygon(places: Vec<[Num; 2]>) -> Vec<Side> {
    let same = |a: &[Num; 2], b: &[Num; 2]| {
        (a[0].value - b[0].value).abs() < 1e-6 && (a[1].value - b[1].value).abs() < 1e-6
    };
    let mut all: Vec<[Num; 2]> = Vec::new();
    for p in places {
        if all.last().is_some_and(|q| same(q, &p)) {
            continue;
        }
        let on = |k: usize, n: &[[Num; 2]]| n[0][k] == n[1][k] && n[1][k] == p[k];
        if all.len() > 1 && (0..2).any(|k| on(k, &all[all.len() - 2..])) {
            all.pop();
        }
        all.push(p);
    }
    if all.len() > 1 && same(&all[0], &all[all.len() - 1]) {
        all.pop();
    }
    let next = |i: usize| all[(i + 1) % all.len()].clone();
    (0..all.len())
        .map(|i| Side::Line(all[i].clone(), next(i)))
        .collect()
}

/// Whether a bore with this diameter ends so far from an end of the part where it is open. The part goes by the lengths of
/// the drawing, and a depth only says one of them once more. `ends`: where the part begins and ends.
fn is_so_deep(bore: &[Vec<[Num; 2]>], ends: [f64; 2], wide: f64, depth: f64) -> bool {
    let is = |p: &&[Num; 2]| (p[1].value * 2.0 - wide).abs() < 1e-6;
    let near_depth = |end: f64, floor: Option<&[Num; 2]>| {
        floor.is_some_and(|p| ((p[0].value - end).abs() - depth).abs() < 1e-6)
    };
    // The first piece with this diameter, as it is seen from that end.
    bore.iter().any(|places| {
        let opens =
            |p: Option<&[Num; 2]>, end: f64| p.is_some_and(|p| (p[0].value - end).abs() < 1e-6);
        let from_left = places.iter().skip_while(|p| !is(p)).take_while(is).last();
        let from_right = places
            .iter()
            .rev()
            .skip_while(|p| !is(p))
            .take_while(is)
            .last();
        opens(places.first(), ends[0]) && near_depth(ends[0], from_left)
            || opens(places.last(), ends[1]) && near_depth(ends[1], from_right)
    })
}

pub fn turned(groups: &[Group], side: &View, sizes: &[Given], alone: bool) -> Res<Draft> {
    let middle = (side.y0 + side.y1) / 2.0;
    let views = std::slice::from_ref(side);
    let mut solver = Solver::new(views, sizes)?;
    solver.solve()?;
    let not = on_a_turned_part(&solver)?;
    let mut known = Known {
        all: Vec::new(),
        shown: RefCell::default(),
    };
    let mut owners: Vec<(f64, &Given)> = Vec::new();
    for s in sizes.iter().filter(|s| s.kind == Kind::Diameter) {
        match circle(&s.points).filter(|(c, _)| near(c[1], middle, 1.0)) {
            Some((_, r)) => owners.push((r, s)),
            None => {
                let rule = "a diameter off the middle of a turned part";
                return Err(stop(rule, &s.name()));
            }
        }
    }
    owners.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.value.total_cmp(&b.1.value)));
    known.all = owners
        .iter()
        .map(|(r, s)| (*r, s.num().times(0.5)))
        .collect();
    if owners.is_empty() {
        return Err(if alone {
            stop("no diameters, so it is no turned part", "")
        } else {
            stop("a diameter without a size", "")
        });
    }
    if let Some(p) = owners
        .windows(2)
        .find(|p| p[0].1.value > p[1].1.value + 1e-6)
    {
        let both = [p[0].1.name(), p[1].1.name()].join(" and ");
        return Err(stop("two diameters too close to tell apart", &both));
    }
    // The true radius of a side at a true place: only its two ends have a size, a cone runs straight between.
    let along = |a: [f64; 2], b: [f64; 2], place: &Num| -> Res<Num> {
        let (r, s) = (known.radius(middle - a[1])?, known.radius(middle - b[1])?);
        let (_, x) = solver.place(0, 0, a[0])?;
        let (_, y) = solver.place(0, 0, b[0])?;
        if r == s || *place == x {
            return Ok(r);
        }
        if *place == y {
            return Ok(s);
        }
        let share = place.sub(&x).div(&y.sub(&x));
        Ok(r.add(&s.sub(&r).mul(&share)))
    };
    let upper: Vec<Line> = side
        .lines
        .iter()
        .filter(|(a, b)| a[1].min(b[1]) < middle - 0.5 && a[1].max(b[1]) < middle + 0.5)
        .map(|&(a, b)| {
            if (a[0], a[1]) <= (b[0], b[1]) {
                (a, b)
            } else {
                (b, a)
            }
        })
        .collect();
    let mut stops: Vec<f64> = Vec::new();
    for x in side.lines.iter().flat_map(|(a, b)| [a[0], b[0]]) {
        if !stops.iter().any(|s| near(*s, x, TOUCH)) {
            stops.push(x);
        }
    }
    stops.sort_by(f64::total_cmp);
    let hatch = hatching(groups, side) > 0;
    let mut outer: Vec<[Num; 2]> = Vec::new();
    let mut bore: Vec<Vec<[Num; 2]>> = Vec::new();
    let mut rings: Vec<Vec<[Num; 2]>> = Vec::new();
    let mut ends_open = [false, false];
    for (n, pair) in stops.windows(2).enumerate() {
        let (low, high) = (pair[0], pair[1]);
        let at = (low + high) / 2.0;
        let mut rims: Vec<(f64, Line)> = upper
            .iter()
            .filter(|(a, b)| a[0] < at && at < b[0])
            .map(|&(a, b)| {
                let y = a[1] + (b[1] - a[1]) * (at - a[0]) / (b[0] - a[0]);
                (middle - y, (a, b))
            })
            .collect();
        rims.sort_by(|a, b| a.0.total_cmp(&b.0));
        if rims.is_empty() {
            return Err(stop("a turned part with a gap in its outline", ""));
        }
        if rims.len() > 1 && !hatch {
            return Err(stop("a hollow without a hatched section", ""));
        }
        let (_, from) = solver.place(0, 0, low)?;
        let (_, to) = solver.place(0, 0, high)?;
        let mut radii = Vec::new();
        for (_, (a, b)) in &rims {
            radii.push([along(*a, *b, &from)?, along(*a, *b, &to)?]);
        }
        let Some([first, last]) = radii.pop() else {
            continue;
        };
        outer.extend([[from.clone(), first], [to.clone(), last]]);
        // From the outside to the axis, material and hollow take turns.
        let mut open = false;
        while let Some([a, b]) = radii.pop() {
            let ends = [[from.clone(), a], [to.clone(), b]];
            if let Some([c, d]) = radii.pop() {
                let [first, last] = ends;
                rings.push(vec![[from.clone(), c], first, last, [to.clone(), d]]);
                continue;
            }
            open = true;
            let goes_on = bore
                .last()
                .and_then(|b| b.last())
                .is_some_and(|p| p[0] == from);
            if goes_on && let Some(last) = bore.last_mut() {
                last.extend(ends);
            } else {
                bore.push(ends.into());
            }
        }
        if n == 0 {
            ends_open[0] = open;
        }
        ends_open[1] = open;
    }
    let shown = known.shown.borrow();
    if let Some(i) = (0..owners.len()).find(|i| {
        // Two sizes of one diameter show each other.
        !(0..owners.len()).any(|k| shown.contains(&k) && owners[k].1.value == owners[*i].1.value)
    }) {
        return Err(stop(
            "a diameter that the side view does not show",
            &owners[i].1.name(),
        ));
    }
    solver.all_reached()?;
    let through = bore.len() == 1 && ends_open == [true, true];
    if let Some(s) = sizes.iter().find(|s| s.through && !through) {
        let rule = "THRU at a turned part without a bore from end to end";
        return Err(stop(rule, &s.name()));
    }
    let ends = [outer.first(), outer.last()].map(|p| p.map_or(0.0, |p| p[0].value));
    for s in sizes {
        if let Some(d) = s
            .depth
            .as_ref()
            .filter(|d| !is_so_deep(&bore, ends, s.value, d.value))
        {
            let about = format!("{{{}}} at {}", d.size, s.name());
            return Err(stop("a depth that no hole of the part has", &about));
        }
    }
    let mut draft = Draft::new("turned part");
    draft.not = not;
    let mut script = Script::new(sizes);
    let closed = |mut places: Vec<[Num; 2]>| {
        if let (Some(first), Some(last)) = (places.first().cloned(), places.last().cloned()) {
            places.insert(0, [first[0].clone(), Num::zero()]);
            places.push([last[0].clone(), Num::zero()]);
        }
        polygon(places)
    };
    let span = outer
        .last()
        .zip(outer.first())
        .map(|(b, a)| b[0].sub(&a[0]))
        .unwrap_or_else(Num::zero);
    if let Some(size) = span.only() {
        draft.roles.insert(size, "total_length".into());
    }
    draft.will.push(format!(
        "a turned part {} long, from the outline of the side view turned around its middle, {}",
        span.text(),
        diameters(&outer)
    ));
    script.revolve(&closed(outer), How::New, "outline");
    let bores = bore.len();
    for (n, places) in bore.into_iter().enumerate() {
        let name = if bores == 1 {
            "bore".into()
        } else {
            format!("bore {}", n + 1)
        };
        draft.will.push(if through {
            format!("a {name} from end to end, {}", diameters(&places))
        } else {
            format!("a {name}, {}", diameters(&places))
        });
        script.revolve(&closed(places), How::Cut, &name);
    }
    for (n, places) in rings.into_iter().enumerate() {
        let name = format!("inner groove {}", n + 1);
        draft
            .will
            .push(format!("an {name}, {}", diameters(&places)));
        script.revolve(&polygon(places), How::Cut, &name);
    }
    draft.tolerated = script.tolerated.into_iter().collect();
    draft.steps = script.steps;
    Ok(draft)
}
