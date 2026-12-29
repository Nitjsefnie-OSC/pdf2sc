//! One view of a sheet as the outline of a flat plate, because the person has said so (#201): what belongs to it, and what the
//! other views show that such a plate does not have.
//! Provenance: original code; plane geometry.

use super::flat::says_thickness;
use super::frame::place;
use super::heaps::{Heap, line_up};
use super::page::{Arc, Bounds, Group, Line, P, dist, near};
use super::places::AGREE;
use super::scale::on_part;
use super::views::{Chosen, NOT_THERE, at_places, owners};
use super::{Given, Res, stop};
use crate::assume::is_measured;
use crate::file::{File, Kind, Unit};

/// Points: a line ends at the side of its view.
const AT: f64 = 1.0;

/// A view beside the plate that shows nothing but its edge: which way of the paper it is thick there, and how much.
struct Edge {
    k: usize,
    points: f64,
}

/// A size of the file in mm.
fn mm(file: &File, size: usize) -> Option<f64> {
    let d = &file.dimensions[size];
    Some(d.value? * file.drawing.unit.unwrap_or(Unit::Mm).factor())
}

/// Whether a plate that is cut right through looks like this from its side: a box, and each line in it goes from face to face.
fn edge(of: &Heap, plate: &Heap, groups: &[Group]) -> Option<Edge> {
    let (b, p) = (of.bounds, plate.bounds);
    if !line_up(&b, &p) || !of.arcs.is_empty() {
        return None;
    }
    let as_wide = near(b[0], p[0], AT) && near(b[2], p[2], AT);
    let k = usize::from(as_wide);
    let inside = |p: &P| (0..2).all(|k| b[k] - AT < p[k] && p[k] < b[k + 2] + AT);
    let hidden = || groups.iter().filter(|g| g.dash && !g.chain);
    let dashed = hidden().flat_map(|g| &g.lines);
    let dashed = dashed.filter(|(p, q)| inside(p) && inside(q));
    let at_face = |v: f64| near(v, b[k], AT) || near(v, b[k + 2], AT);
    let plain = |(p, q): &Line| {
        let on_face = near(p[k], q[k], 0.3) && at_face(p[k]);
        let across = near(p[1 - k], q[1 - k], 0.3) && at_face(p[k]) && at_face(q[k]);
        on_face || across
    };
    let round = hidden().flat_map(|g| &g.arcs).any(|c| inside(&c.centre));
    let all = of.lines.iter().chain(dashed).all(plain);
    (all && !round).then(|| Edge {
        k,
        points: b[k + 2] - b[k],
    })
}

/// Whether a view in line with the plate shows what no flat plate has: a hole from the side, or a line that ends inside its
/// thickness, as a slot does that is not cut through.
fn against(of: &Heap, plate: &Heap) -> bool {
    let (b, p) = (of.bounds, plate.bounds);
    let long = |b: &Bounds, k: usize| b[k + 2] - b[k];
    let same = |k: usize| near(b[k], p[k], AT) && near(b[k + 2], p[k + 2], AT);
    let Some(k) = (0..2).find(|k| same(1 - k)) else {
        return false;
    };
    // The other face of the plate shows all that this one does.
    if near(long(&b, k), long(&p, k), AT) {
        return false;
    }
    let whole = |sweep: f64| sweep.abs() > 6.0;
    let at_face = |v: f64| near(v, b[k], AT) || near(v, b[k + 2], AT);
    // The floor of a slot begins where its side ends. A line that is drawn in pieces goes on there.
    let floor_at = |end: &P| {
        let along = |(p, q): &&Line| near(p[k], q[k], 0.3) && !near(p[1 - k], q[1 - k], AT);
        let mut all = of.lines.iter().filter(along);
        all.any(|(p, q)| dist(*p, *end) < AT || dist(*q, *end) < AT)
    };
    let ends_inside = |(p, q): &Line| {
        let across = near(p[1 - k], q[1 - k], 0.3) && !near(p[k], q[k], AT);
        across && [p, q].iter().any(|end| !at_face(end[k]) && floor_at(end))
    };
    of.arcs.iter().any(|a| whole(a.sweep)) || of.lines.iter().any(ends_inside)
}

/// Whether a length goes from an outline or a middle line of this view to another one. A thin line that is not cut is neither.
fn is_over(s: &Given, view: &Heap, groups: &[Group]) -> bool {
    let &[p, q] = s.points.as_slice() else {
        return true;
    };
    let b = view.bounds;
    let Some(k) = (0..2).find(|k| near(p[1 - k], q[1 - k], 0.3)) else {
        return true;
    };
    let over = |(a, c): &&Line| {
        let (low, high) = (a[1 - k].min(c[1 - k]), a[1 - k].max(c[1 - k]));
        near(a[k], c[k], 0.3) && low < b[3 - k] + AT && high > b[1 - k] - AT
    };
    let chained = groups.iter().filter(|g| g.chain).flat_map(|g| &g.lines);
    let mut at: Vec<f64> = chained.filter(over).map(|l| l.0[k]).collect();
    at.extend(view.lines.iter().flat_map(|l| [l.0[k], l.1[k]]));
    at.extend(view.arcs.iter().map(|c| c.centre[k]));
    [p, q].iter().all(|e| at.iter().any(|v| near(*v, e[k], AT)))
}

impl Chosen {
    /// Whether the sheet says that the view in this place is no flat plate, cut right through: another view does, or a smaller round
    /// inside a hole, of which nothing would be left, or a size that goes beyond it on both sides and belongs to nothing that is seen.
    pub fn no_plate(&self, at: P, sizes: &[Given]) -> bool {
        let Some(kept) = self.at_place(at).map(|i| &self.shapes[i]) else {
            return true;
        };
        let whole = || kept.arcs.iter().filter(|a| a.whole());
        // The largest round can be the outline itself.
        let wide = kept.bounds[2] - kept.bounds[0];
        let mut holes = whole().filter(|b| !near(2.0 * b.radius, wide, AT));
        let inside = |a: &Arc, b: &Arc| dist(a.centre, b.centre) + a.radius < b.radius - AT;
        let stepped = holes.any(|b| whole().any(|a| inside(a, b)));
        let b = kept.bounds;
        let around = |s: &Given| {
            let &[p, q] = s.points.as_slice() else {
                return false;
            };
            let beyond = |k: usize| p[k].min(q[k]) < b[k] - AT && p[k].max(q[k]) > b[k + 2] + AT;
            (0..2).any(|k| near(p[1 - k], q[1 - k], 0.3) && beyond(k))
        };
        let nowhere = |s: &&Given| self.shapes.iter().all(|h| !at_places(s, h));
        let more = sizes.iter().filter(nowhere).any(around);
        stepped || more || self.shapes.iter().any(|h| against(h, kept))
    }

    /// The views on the sheet, the largest first.
    pub fn by_size(&self) -> Vec<Bounds> {
        let mut all: Vec<Bounds> = self.shapes.iter().map(|h| h.bounds).collect();
        let area = |b: &Bounds| (b[2] - b[0]) * (b[3] - b[1]);
        all.sort_by(|a, b| area(b).total_cmp(&area(a)));
        all
    }

    fn at_place(&self, at: P) -> Option<usize> {
        let middle = |b: &Bounds| (0..2).all(|k| near(b[k] + b[k + 2], 2.0 * at[k], AT));
        self.shapes.iter().position(|h| middle(&h.bounds))
    }

    /// How thick the views beside this one show the plate, in mm, when a size there says it and no other one contradicts it.
    /// Also whether all other views show only its edge.
    pub fn thick_beside(&self, file: &File, sizes: &[Given], at: P) -> (Option<f64>, bool) {
        let Some(kept) = self.at_place(at) else {
            return (None, false);
        };
        let plate = &self.shapes[kept];
        let mut edges_only = true;
        let mut found: Vec<f64> = Vec::new();
        for (_, h) in self.shapes.iter().enumerate().filter(|(i, _)| *i != kept) {
            let Some(Edge { k, .. }) = edge(h, plate, &self.groups) else {
                edges_only = false;
                continue;
            };
            let says = |s: &&Given| match s.points.as_slice() {
                &[p, q] if s.kind == Kind::Length && near(p[1 - k], q[1 - k], 0.3) => {
                    let (low, high) = (p[k].min(q[k]), p[k].max(q[k]));
                    near(low, h.bounds[k], AT) && near(high, h.bounds[k + 2], AT)
                }
                _ => false,
            };
            let its = sizes.iter().filter(says);
            found.extend(its.filter_map(|s| mm(file, s.size)));
        }
        let first = found.first().copied();
        let one = first.filter(|a| found.iter().all(|b| near(*a, *b, AGREE)));
        (one, edges_only)
    }

    /// Keeps the view in this place and its sizes. One that both this view and another one can have is a size of the plate.
    pub(super) fn plate(&mut self, file: &File, sizes: &[Given], at: P) -> Res<()> {
        let Some(kept) = self.at_place(at) else {
            return Err(stop(NOT_THERE, "the outline of the flat plate"));
        };
        let gone: Vec<usize> = (0..self.shapes.len()).filter(|i| *i != kept).collect();
        let is_other = |s: &&Given| {
            // A length that ends at no place of the plate is one of another view, however near it stands, or of an edge that
            // is too thin to be found as a view.
            let near = s.kind != Kind::Length
                || gone.is_empty() && is_over(s, &self.shapes[kept], &self.groups);
            let mine =
                at_places(s, &self.shapes[kept]) || near && owners(s, &self.shapes) == [kept];
            // What was measured was missing in the plate.
            let measured = is_measured(&file.dimensions[s.size]);
            !s.points.is_empty() && !mine && !measured
        };
        self.others = sizes.iter().filter(is_other).cloned().collect();
        self.skip = self.others.iter().map(|s| s.size).collect();
        // A length without a line can be about anything on the sheet. A round without one is looked for in the plate.
        let is_lost = |s: &&Given| {
            let d = &file.dimensions[s.size];
            s.kind == Kind::Length && s.points.is_empty() && !says_thickness(d)
        };
        let lost = sizes.iter().filter(is_lost);
        let lost: Vec<usize> = lost.map(|s| s.size).collect();
        self.no_place(&lost);
        self.skip.extend(lost);
        // The depth of a hole goes with the hole.
        let id = |i: &usize| file.dimensions[*i].id.as_str();
        let ids: Vec<&str> = self.skip.iter().map(id).collect();
        let whose = |i: &usize| {
            let owner = file.dimensions[*i].belongs_to.as_deref();
            owner.is_some_and(|o| ids.contains(&o))
        };
        let deep: Vec<usize> = (0..file.dimensions.len()).filter(whose).collect();
        self.skip.extend(deep);
        let told = self.not_in_the_plate(file, sizes, kept, &gone);
        self.told.extend(told);
        self.leave(&gone);
        Ok(())
    }

    /// What the other views show and the plate does not have, in words.
    fn not_in_the_plate(
        &self,
        file: &File,
        sizes: &[Given],
        kept: usize,
        gone: &[usize],
    ) -> Option<String> {
        let thick = file.dimensions.iter().position(says_thickness);
        let thick = thick.and_then(|i| mm(file, i));
        // The longest size of the plate says how large the sheet has it.
        let mine = |s: &&Given| s.kind == Kind::Length && !self.skip.contains(&s.size);
        let long = sizes.iter().filter(mine).filter_map(|s| {
            let &[p, q] = s.points.as_slice() else {
                return None;
            };
            Some((dist(p, q), mm(file, s.size)?))
        });
        let longest = long.max_by(|a, b| a.0.total_cmp(&b.0));
        let by = longest
            .filter(|l| l.0 > 0.0)
            .map(|(points, mm)| mm / points);
        let is_edge = |i: &usize| {
            let its = edge(&self.shapes[*i], &self.shapes[kept], &self.groups);
            let fits = |e: Edge| {
                let both = thick.zip(by);
                both.is_none_or(|(mm, by)| near(e.points * by, mm, AT * by))
            };
            its.is_some_and(fits)
        };
        let views = gone.iter().filter(|i| !is_edge(i));
        // The thickness once more is nothing that it lacks.
        let is_thick = |s: &Given| {
            let both = thick.zip(mm(file, s.size));
            s.kind == Kind::Length && both.is_some_and(|(a, b)| near(a, b, AGREE))
        };
        let new = self.others.iter().filter(|s| !is_thick(s));
        let names: Vec<String> = new.map(Given::name).collect();
        let at = |i: &usize| {
            let place = place(self.shapes[*i].bounds, self.page);
            format!("view {} {place}", i + 1)
        };
        let mut all: Vec<String> = views.map(at).collect();
        if !names.is_empty() {
            all.push(format!("the sizes {}", names.join(", ")));
        }
        if all.is_empty() {
            return None;
        }
        let what = if gone.is_empty() {
            "what stands beside it"
        } else {
            "what the other views show"
        };
        let why = "because you said that it is one flat plate";
        Some(on_part(
            &format!("{what}, {why}: {}", all.join("; ")),
            &file.drawing,
        ))
    }
}
