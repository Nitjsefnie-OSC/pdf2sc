//! Plates, brackets and stepped blocks: each outline that is no plain rectangle, extruded as far as the part
//! goes and cut down by the next one, then the holes and windows.
//! Provenance: original code, the same rules as tools/roundtrip/rebuild.py of this repository.

use super::corners::{Side, outline, spot};
use super::cut::cut;
use super::ends::no_open_side;
use super::explain::{Floor, explained, hidden_too, shown};
use super::floors::depth_of;
use super::follows::follow;
use super::look_thread::threaded;
use super::num::Num;
use super::outer::{Loop, outer_loop};
use super::page::{Arc, P, View};
use super::places::{Round, Solver};
use super::sheet::Section;
use super::sides::{roles, runs, toward};
use super::steps::{Cut, How, Script};
use super::windows::{crossings, goes_through, stands_up, windows_of};
use super::{Depth, Draft, Given, Res, stop};
use std::collections::BTreeSet;

struct Prism<'a> {
    solver: Solver<'a>,
    loops: Vec<Loop>,
    /// The number of the view that is a section.
    hatched: Option<usize>,
}

/// A hole or some equal ones, all from one side.
struct Hole {
    given: usize,
    cut: Cut,
    circles: Vec<Side>,
}

/// `hatched`: the number of the view that is a section.
pub fn prism(
    views: &mut [View],
    sizes: &[Given],
    first: bool,
    hatched: Option<usize>,
) -> Res<(Draft, Option<Section>)> {
    let front = roles(views, first)?;
    let views = &*views;
    if views.len() < 2 {
        return Err(stop("only one view", ""));
    }
    let mut solver = Solver::new(views, sizes)?;
    let rounds = (0..views.len())
        .map(|v| solver.round_sizes(v))
        .collect::<Res<Vec<_>>>()?;
    solver.all_used()?;
    for (v, all) in rounds.iter().enumerate() {
        for round in all.iter().filter(|r| !r.arc.whole()) {
            solver.touch(v, round);
        }
    }
    solver.solve()?;
    let loops = views.iter().map(outer_loop).collect::<Res<Vec<_>>>()?;
    let follows = follow(&mut solver, &loops)?;
    // Two posts seen from two sides look like four: only a view of the third direction says which places
    // belong together.
    let ways = |plain: bool| {
        let some = (0..views.len()).filter(|v| plain || !loops[*v].is_box());
        let ways: BTreeSet<usize> = some.map(|v| toward(views[v].role).0).collect();
        ways.len()
    };
    if ways(false) > 1 && ways(true) < 3 {
        return Err(stop(
            "two outlines, and no third view that says what belongs together",
            "",
        ));
    }
    no_open_side(&solver, &loops)?;
    let part = Prism {
        solver,
        loops,
        hatched,
    };
    let mut script = Script::new(sizes);
    let mut stepped = false;
    // The front view first: it makes the body, and the others cut it down.
    let others = (0..views.len()).filter(|v| *v != front);
    for v in std::iter::once(front).chain(others) {
        if v != front && part.loops[v].is_box() {
            continue;
        }
        let sides = outline(&part.solver, v, &part.loops[v], &rounds[v])?;
        let how = if v == front { How::New } else { How::Keep };
        let cut = Cut::Between(part.reach(v)?);
        let name = format!("outline of {}", views[v].called());
        script.extrude(views[v].role, &sides, &cut, how, &name);
        stepped |= v != front;
    }
    let boxed = part.loops[front].is_box();
    let kind = if stepped || !boxed && views.iter().all(|v| v.arcs.is_empty()) {
        "stepped block"
    } else {
        "plate"
    };
    let mut draft = Draft::new(kind);
    draft.assumed = follows;
    part.told(&mut draft, front, stepped)?;
    let (mut floors, mut open) = (Vec::new(), Vec::new());
    let mut in_section = Vec::new();
    for v in 0..views.len() {
        let mut windows = windows_of(&views[v], &part.loops[v])?;
        // The plan of a rib is a closed loop as well, and the outlines have made it already.
        let step = |l: &_| shown(&part.solver, &part.loops, v, l);
        windows.retain(|w| {
            let plain = w.arcs.is_empty() && w.lines.iter().all(step);
            !(plain && stands_up(&part.solver, &part.loops, v, w))
        });
        let mut used = part.loops[v].arcs();
        used.extend(windows.iter().flat_map(|w| w.arcs.iter().map(|a| a.id)));
        let lines: Vec<_> = windows.iter().flat_map(|w| w.lines.clone()).collect();
        if hatched == Some(v) {
            in_section = lines; // the floors of the holes are not known yet
        } else {
            explained(&part.solver, &part.loops, v, &lines)?;
        }
        let inside = rounds[v].iter().filter(|r| !used.contains(&r.arc.id));
        for hole in part.holes(v, inside, &mut floors)? {
            part.drill(v, hole, &mut script, &mut draft);
        }
        for (n, w) in windows.iter().enumerate() {
            goes_through(&part.solver, &part.loops, v, n, &windows)?;
            let sides = outline(&part.solver, v, &w.outline, &rounds[v])?;
            let what = if w.arcs.is_empty() { "window" } else { "slot" };
            let name = format!("{what} {} in {}", open.len() + 1, views[v].called());
            script.extrude(
                views[v].role,
                &sides,
                &Cut::Through(part.reach(v)?),
                How::Cut,
                &name,
            );
            draft.will.push(format!("{name}, through"));
            open.push((
                v,
                w.outline.corners().iter().map(|c| c.at).collect::<Vec<P>>(),
            ));
        }
    }
    let mut section = None;
    if let Some(v) = hatched {
        let (lines, at) = cut(&part.solver, &part.loops, v, &floors)?;
        in_section.extend(lines);
        explained(&part.solver, &part.loops, v, &in_section)?;
        section = at;
    }
    let threads = threaded(views, sizes);
    hidden_too(&part.solver, &part.loops, &floors, &open, &threads)?;
    part.solver.all_reached()?;
    draft.tolerated = script.tolerated.into_iter().collect();
    draft.steps = script.steps;
    Ok((draft, section))
}

impl Prism<'_> {
    /// From where to where the part goes along the way that a view looks, on that axis.
    fn reach(&self, view: usize) -> Res<[Num; 2]> {
        let views = self.solver.views;
        let axis = toward(views[view].role).0;
        for (i, w) in views.iter().enumerate() {
            for k in 0..2 {
                if runs(w.role)[k].0 != axis {
                    continue;
                }
                let ends = if k == 0 { [w.x0, w.x1] } else { [w.y0, w.y1] };
                let (_, a) = self.solver.place(i, k, ends[0])?;
                let (_, b) = self.solver.place(i, k, ends[1])?;
                return Ok(if a.value < b.value { [a, b] } else { [b, a] });
            }
        }
        Err(stop("a direction that no view shows", views[view].called()))
    }

    /// Says what the body is, and gives the sizes that go from end to end their names.
    fn told(&self, draft: &mut Draft, front: usize, stepped: bool) -> Res<()> {
        let views = self.solver.views;
        let mut spans = Vec::new();
        for (axis, name) in ["total_width", "total_height", "total_depth"]
            .iter()
            .enumerate()
        {
            let ends = match views.iter().position(|v| toward(v.role).0 == axis) {
                Some(v) => self.reach(v)?,
                None => {
                    let v = &views[front];
                    let ends = [[v.x0, v.x1], [v.y1, v.y0]][axis.min(1)];
                    let [a, b] = ends.map(|e| self.solver.place(front, axis.min(1), e));
                    [a?.1, b?.1]
                }
            };
            let span = ends[1].sub(&ends[0]);
            if let Some(size) = span.only() {
                draft.roles.entry(size).or_insert_with(|| (*name).into());
            }
            spans.push(span.text());
        }
        let how = if stepped {
            ", cut to the outlines of the other views"
        } else {
            ""
        };
        draft.will.push(format!(
            "a {} of {} (left to right, up, front to back), from the outline of the front view{how}",
            draft.kind,
            spans.join(" x "),
        ));
        Ok(())
    }

    /// The holes of a view, equal ones together.
    fn holes<'r>(
        &self,
        view: usize,
        rounds: impl Iterator<Item = &'r Round>,
        floors: &mut Vec<Floor>,
    ) -> Res<Vec<Hole>> {
        let mut out: Vec<Hole> = Vec::new();
        for round in rounds {
            if !round.arc.whole() {
                return Err(stop(
                    "a round inside of a view that is no hole and no slot",
                    self.solver.views[view].called(),
                ));
            }
            let cut = self.bore(view, round, floors)?;
            let circle = Side::Circle(
                spot(&self.solver, view, round.arc.centre)?,
                round.radius.clone(),
            );
            let same = |h: &&mut Hole| h.given == round.given && h.cut == cut;
            match out.iter_mut().find(same) {
                Some(h) => h.circles.push(circle),
                None => out.push(Hole {
                    given: round.given,
                    cut,
                    circles: vec![circle],
                }),
            }
        }
        Ok(out)
    }

    fn drill(&self, view: usize, hole: Hole, script: &mut Script, draft: &mut Draft) {
        let role = self.solver.views[view].role;
        let given = &self.solver.sizes[hole.given];
        let n = draft.next_hole();
        let mut what = match hole.circles.len() {
            1 => format!("hole {n}"),
            many => format!("hole {n} ({many} times)"),
        };
        let mut name = format!("hole {n}");
        let mut plain = format!("hole_{n}_{}", given.what());
        if let Some(tap) = &given.tap {
            what += &format!(" for the thread {}, drilled", tap.name);
            name += &format!(
                ", thread {}",
                tap.name.replace('/', "_").trim_start_matches('#')
            );
            plain = tap.role();
        } else if given.wider {
            what += ", the wide end of a counterbore";
        }
        script.extrude(role, &hole.circles, &hole.cut, How::Cut, &name);
        let deep = match &hole.cut {
            Cut::Blind { depth, .. } => Some(depth),
            _ => None,
        };
        let shown = if given.depth.is_none() {
            ", as the section shows it"
        } else {
            ""
        };
        let far = deep.map_or("through".into(), |d| format!("{} deep{shown}", d.text()));
        draft.will.push(format!("{what}: {}, {far}", given.name()));
        draft.roles.entry(given.size).or_insert(plain);
        if let Some(size) = deep.and_then(Num::only) {
            let name = format!("hole_{n}_depth");
            draft.roles.entry(size).or_insert(name);
        }
    }

    /// From where to where a hole goes.
    fn bore(&self, view: usize, round: &Round, floors: &mut Vec<Floor>) -> Res<Cut> {
        let (arc, given) = (&round.arc, &self.solver.sizes[round.given]);
        let through = given.through;
        let said = given.depth.as_ref().map(Depth::num);
        let depth = said.or_else(|| {
            let section = self.hatched.filter(|s| !through && *s != view)?;
            depth_of(&self.solver, &self.loops, section, view, round.given)
        });
        if let Some(other) = &given.other {
            let about = format!("\"{other}\" beside {}", given.name());
            return Err(stop(
                "a word beside a hole that the builder does not know",
                &about,
            ));
        }
        if !through && depth.is_none() {
            return Err(stop(
                "a circle that is neither THRU nor has a depth",
                &given.name(),
            ));
        }
        let inner = |c: &&Arc| {
            c.whole()
                && c.radius < arc.radius - 0.5
                && super::page::dist(c.centre, arc.centre) < 1.0
        };
        if given.wider && !self.solver.views[view].arcs.iter().any(|c| inner(&c)) {
            return Err(stop("a counterbore without the hole in it", &given.name()));
        }
        if through && given.depth.is_some() {
            return Err(stop("a hole that is THRU and has a depth", &given.name()));
        }
        let views = self.solver.views;
        let [low, high] = self.reach(view)?;
        let (deep, sign) = toward(views[view].role);
        let nearer = |a: &Num, b: &Num| (sign * a.value).total_cmp(&(sign * b.value));
        let mut tops: Vec<Num> = Vec::new();
        for (i, w) in views.iter().enumerate() {
            for k in 0..2 {
                let (axis, way) = runs(w.role)[k];
                if i == view || runs(w.role)[1 - k].0 != deep {
                    continue;
                }
                let mine = usize::from(runs(views[view].role)[0].0 != axis);
                let (_, along) = self.solver.on(view, mine, arc.centre[mine]);
                let from = match (k, way > 0.0) {
                    (0, true) => w.x0,
                    (0, false) => w.x1,
                    (_, true) => w.y0,
                    (_, false) => w.y1,
                };
                let at = crossings(&self.loops[i], k, from + way * along);
                if at.len() > 2 {
                    return Err(stop(
                        "a hole through one wall or through more",
                        &given.name(),
                    ));
                }
                // Only a depth is measured from the face.
                if at.len() < 2 || depth.is_none() {
                    continue;
                }
                let ends = at
                    .into_iter()
                    .map(|e| Ok(self.solver.place(i, 1 - k, e)?.1));
                let ends = ends.collect::<Res<Vec<Num>>>()?;
                tops.extend(ends.into_iter().max_by(nearer));
            }
        }
        let Some(depth) = depth else {
            return Ok(Cut::Through([low, high]));
        };
        let end = if sign > 0.0 { &high } else { &low }.clone();
        let top = tops.into_iter().min_by(nearer).unwrap_or(end.clone());
        let floor = top.sub(&depth.times(sign));
        floors.push(Floor {
            view,
            share: (floor.value - low.value) / (high.value - low.value),
        });
        Ok(Cut::Blind {
            top,
            depth,
            sign,
            end,
        })
    }
}
