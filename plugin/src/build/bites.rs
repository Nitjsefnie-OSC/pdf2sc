//! A round that is cut into an edge inside of a view (#201), such as the hollow for a bolt in the lip of a slot: an arc whose two
//! ends lie on one straight edge that hangs on the outline of the view, and the edge is open between them. Another view shows that edge from the side: from its top to its
//! lower end the round goes, and its other half lies in the open. That it goes just so deep is taken and said, since no view has to
//! show its floor; the look at the built part then compares each line of it.
//! Provenance: original code; plane geometry.

use super::corners::{Side, spot};
use super::explain::Floor;
use super::page::{Arc, Line, P, TOUCH, View, dist, near};
use super::places::Round;
use super::prism::Prism;
use super::sides::{page_at, runs, toward};
use super::steps::{Cut, How, Script};
use super::windows::{arcs_on_outline, covered, crossings};
use super::{Draft, Res, Stop, stop};
use std::cell::LazyCell;

pub const NO_FLOOR: &str = "a round cut into an edge, and no view that shows how deep";
/// A text of the sheet speaks of a depth that no hole has: it can be the one of this round.
pub const OTHER_DEPTH: &str = "a round cut into an edge, and a text that can say how deep";
/// What is said about each one ends so. The importer and the page mark its size by it.
pub const AS_THE_EDGE: &str = "goes as deep as the edge that it is cut into: no text says how deep";

/// Points: two places that are one.
const SAME: f64 = 0.5;
/// So many places between two ends are looked at.
const STEPS: u32 = 24;

/// Along which of the paper's ways the edge of an arc lies at one place, that place, and to which side the arc goes from there.
struct Bite {
    k: usize,
    at: f64,
    way: f64,
}

/// The edge as the view from the side shows it: the number of that view, along which of the paper's ways it stands at one place,
/// that place, and its two ends.
struct Edge {
    view: usize,
    k: usize,
    at: f64,
    ends: [f64; 2],
}

/// The places between two ends, without them.
fn between(a: f64, b: f64) -> impl Iterator<Item = f64> {
    (1..STEPS).map(move |i| a + (b - a) * f64::from(i) / f64::from(STEPS))
}

impl Bite {
    fn new(v: &View, arc: &Arc) -> Option<Self> {
        let [p, q] = arc.ends();
        let k = (0..2).find(|k| near(p[*k], q[*k], SAME) && !near(p[1 - k], q[1 - k], SAME))?;
        let at = (p[k] + q[k]) / 2.0;
        let (low, high) = (p[1 - k].min(q[1 - k]), p[1 - k].max(q[1 - k]));
        // The edge goes on from both ends, and nothing of it is between them.
        let goes = |end: f64, out: f64| {
            let past = end + out;
            covered(&v.lines, k, at, end.min(past), end.max(past))
        };
        let on = |l: &&Line| near(l.0[k], at, SAME) && near(l.1[k], at, SAME);
        let open = v.lines.iter().filter(on).all(|(a, b)| {
            let (from, to) = (a[1 - k].min(b[1 - k]), a[1 - k].max(b[1 - k]));
            to < low + TOUCH || from > high - TOUCH
        });
        let is = open && goes(low, -2.0) && goes(high, 2.0);
        let way = (arc.at(arc.sweep / 2.0)[k] - at).signum();
        is.then_some(Bite { k, at, way })
    }
}

/// Whether a line goes from one place of the arc to another one: the edge of something below that is seen through the round.
fn across(arc: &Arc, (a, b): &Line) -> bool {
    let on = |p: &P| {
        let along = (p[1] - arc.centre[1]).atan2(p[0] - arc.centre[0]) - arc.from;
        let slip = TOUCH / arc.radius;
        let along = along.rem_euclid(std::f64::consts::TAU);
        near(dist(*p, arc.centre), arc.radius, TOUCH) && slip < along && along < arc.sweep - slip
    };
    on(a) && on(b)
}

impl Prism<'_> {
    /// Cuts each such round of a view. Comes back with the view without the lines that are seen through them, and the numbers of
    /// their arcs.
    pub fn bites(
        &self,
        view: usize,
        rounds: &[Round],
        (floors, script, draft): (&mut Vec<Floor>, &mut Script, &mut Draft),
    ) -> Res<(View, Vec<usize>)> {
        let mut plain = self.solver.views[view].clone();
        let outer = self.loops[view].arcs();
        let mut used = Vec::new();
        let shape = &self.solver.views[view];
        let hangs = LazyCell::new(|| arcs_on_outline(shape, &self.loops[view]));
        for round in rounds {
            let arc = &round.arc;
            if arc.whole() || outer.contains(&arc.id) || self.hatched.is_some() {
                continue;
            }
            let Some(bite) = Bite::new(shape, arc).filter(|_| hangs.contains(&arc.id)) else {
                continue;
            };
            let given = &self.solver.sizes[round.given];
            self.known_words(given)?;
            let (cut, floor, asked) = self.bite_cut(view, arc, &bite)?;
            floors.push(floor);
            draft.asked.push(asked);
            used.push(arc.id);
            plain.lines.retain(|l| !across(arc, l));
            let n = used.len();
            let name = format!("round cut {n} in {}", plain.called());
            let centre = spot(&self.solver, view, arc.centre)?;
            let circle = Side::Circle(centre, round.radius.clone());
            script.extrude(plain.role, &[circle], &cut, How::Cut, &name);
            if let Cut::Blind { depth, .. } = &cut {
                let told = format!("{name}: {}, {} deep", given.name(), depth.text());
                draft.will.push(told);
            }
            let told = format!("the round {} {AS_THE_EDGE}", given.name());
            draft.takes(false, told);
            let role = format!("round_cut_{n}_{}", given.what());
            draft.roles.entry(given.size).or_insert(role);
        }
        Ok((plain, used))
    }

    /// The one straight side of an outline that stands there as another view shows it.
    fn side_edge(&self, view: usize, bite: &Bite) -> Option<Edge> {
        let solver = &self.solver;
        let deep = toward(solver.views[view].role).0;
        let (axis, along) = solver.on(view, bite.k, bite.at);
        let mut found = Vec::new();
        for (i, w) in solver.views.iter().enumerate().filter(|(i, _)| *i != view) {
            let ways = runs(w.role);
            let shows = |k: &usize| ways[*k].0 == axis && ways[1 - k].0 == deep;
            for k in (0..2).filter(shows) {
                let at = page_at(w, k, along);
                let all = self.loops[i].corners();
                for (n, c) in all.iter().enumerate() {
                    let (a, b) = (c.at, all[(n + 1) % all.len()].at);
                    if c.arc.is_none() && near(a[k], at, SAME) && near(b[k], at, SAME) {
                        let ends = [a[1 - k], b[1 - k]];
                        let view = i;
                        found.push(Edge { view, k, at, ends });
                    }
                }
            }
        }
        let one = found.pop();
        one.filter(|_| found.is_empty())
    }

    /// The cut, its floor, and where that is: the axis, and how far along it on the page.
    fn bite_cut(&self, view: usize, arc: &Arc, bite: &Bite) -> Res<(Cut, Floor, (usize, f64))> {
        let solver = &self.solver;
        let role = solver.views[view].role;
        let sign = toward(role).1;
        let no_floor = || -> Stop { stop(NO_FLOOR, solver.views[view].called()) };
        let edge = self.side_edge(view, bite).ok_or_else(no_floor)?;
        let (k, at) = (edge.k, edge.at);
        let up = |level: f64| sign * solver.on(edge.view, 1 - k, level).1;
        let [top, low] = if up(edge.ends[0]) > up(edge.ends[1]) {
            edge.ends
        } else {
            [edge.ends[1], edge.ends[0]]
        };
        let way = bite.way * runs(role)[bite.k].1 * runs(solver.views[edge.view].role)[k].1;
        // How far the round goes into the part from its edge, and how far its other half goes the other way.
        let into = (arc.centre[bite.k] - bite.at) * bite.way + arc.radius;
        let other = 2.0 * arc.radius - into;
        let of = &self.loops[edge.view];
        let is_part = |level: f64, place: f64| {
            let before = crossings(of, 1 - k, level).into_iter();
            before.filter(|x| *x < place).count() % 2 == 1
        };
        let is_edge = between(top, low).all(|level| {
            let mut open = between(at - way * SAME, at - way * other.max(2.0 * SAME));
            is_part(level, at + way * SAME) && open.all(|x| !is_part(level, x))
        });
        // The face around it is level, and nothing stands on it.
        let is_level = between(at, at + way * into).all(|x| {
            let all = crossings(of, k, x).into_iter().map(up);
            let highest = all.max_by(f64::total_cmp);
            highest.is_some_and(|y| near(y, up(top), SAME))
        });
        if !is_edge || !is_level {
            return Err(no_floor());
        }
        let asked = solver.on(edge.view, 1 - k, low);
        let place = |level: f64| solver.place(edge.view, 1 - k, level).map(|p| p.1);
        let (top, bottom) = (place(top)?, place(low)?);
        let depth = top.sub(&bottom).times(sign);
        let [low, high] = self.reach(view)?;
        let share = (bottom.value - low.value) / (high.value - low.value);
        let end = if sign > 0.0 { high } else { low };
        let cut = Cut::Blind {
            top,
            depth,
            sign,
            end,
        };
        Ok((cut, Floor { view, share }, asked))
    }
}
