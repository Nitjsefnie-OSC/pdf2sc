//! Slices 7 and 8 together: the best reading of the whole sheet, and for each tie how far the second best is behind. The
//! sheet is solved again without the tie, in every reading that is still near: the difference is its margin.
//! Provenance: original code. Decision: docs/decisions/314-ties-slice.md.

use crate::assign::Work;
use crate::geometry::distance;
use crate::notes::Beside;
use crate::places::{Place, Way};
use crate::scales::{Tried, proposed};
use crate::stands::Stand;
use crate::tried::{Cluster, Whole, clusters, readings};
use crate::whole::{Table, is_drawn};

/// A second best that is less than this behind is as good: that is a mark, never a silent choice. Half of what one whole
/// witness counts.
pub const CLEAR: f64 = 0.5;
/// From here on a number stands at its place, and is not only near it.
pub const STANDS: f64 = 0.5;

/// What was found for one number.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Found {
    pub place: Option<usize>,
    /// Where it goes when it may not have its place. None: nowhere.
    pub next: Option<usize>,
    /// How far the whole sheet is behind without this tie.
    pub margin: f64,
    /// Nothing else can be: it stands at one place only, and no other number stands there.
    pub only: bool,
    pub stands: f64,
    pub fits: Option<bool>,
    /// What its line says, in the unit of the numbers, when it does not fit.
    pub line_says: Option<f64>,
    /// The second best is known. False: the steps were used up.
    pub proven: bool,
    /// Its round only has the middle of the round at which the arrow ends, and no number of its note is at that one.
    pub other_round: bool,
    /// The line of its note ends beside no row of the note: the words that stood there may be lost.
    pub row_lost: bool,
}

/// What was found for one group of views.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scale {
    /// Points of the page for one unit of the numbers.
    pub scale: Option<f64>,
    /// What else it can be, in readings that are as good.
    pub others: Vec<Option<f64>>,
    pub proven: bool,
}

pub struct Answer {
    pub found: Vec<Found>,
    /// For each view, by the group that it is in.
    pub scales: Vec<Scale>,
    pub proven: bool,
}

pub fn stand_of(stands: &[Stand], place: usize) -> f64 {
    stands
        .iter()
        .find(|s| s.place == place)
        .map_or(0.0, |s| s.stands)
}

/// What an answer says about a part of the sheet: which number stands at each place, where two numbers that say the same
/// are one. The lowest number that says the same stands for all of them.
fn says(table: &Table, part: &crate::whole::Part, taken: &[Option<usize>]) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    for (n, place) in part.rows.iter().zip(taken) {
        if let Some(place) = place {
            let first = table.same_as(part, *n).into_iter().min().unwrap_or(*n);
            out.push((*place, first));
        }
    }
    out.sort_unstable();
    out
}

/// The numbers of one cluster in its best reading, each with its margin.
fn of_cluster(
    table: &Table,
    cluster: &Cluster,
    all: &[Whole],
    work: &mut Work,
    found: &mut [Found],
) {
    let Some(first) = all.first() else { return };
    let near: Vec<&Whole> = all
        .iter()
        .filter(|w| w.total >= first.total - CLEAR)
        .collect();
    for (k, p) in cluster.parts.iter().enumerate() {
        let part = &table.parts[*p];
        for (r, n) in part.rows.iter().enumerate() {
            let Some(place) = first.taken[k][r] else {
                found[*n].proven = true;
                continue;
            };
            // First: no number that says the same may have the place. Then: this number may not have it, and when the others
            // only change places among those that say the same, which changes nothing, it may not have that place either.
            let same = table.same_as(part, *n);
            let class: Vec<(usize, usize)> = same.iter().map(|m| (*m, place)).collect();
            let (mut second, mut next, mut proven) = (f64::NEG_INFINITY, None, true);
            'near: for whole in &near {
                let mut barred = vec![(*n, place)];
                for round in 0..=same.len() {
                    let bars = if round == 0 { &class } else { &barred };
                    let Some((taken, sum)) = table.solve(part, &whole.scales, bars, work) else {
                        proven = false;
                        break 'near;
                    };
                    let is_new = round == 0
                        || says(table, part, &taken) != says(table, part, &first.taken[k]);
                    if is_new {
                        let total = whole.total - whole.sums[k] + sum;
                        if total > second {
                            second = total;
                            next = taken[r];
                        }
                    }
                    match taken[r] {
                        Some(q) if round > 0 && !is_new => barred.push((*n, q)),
                        _ if round > 0 => break,
                        _ => {}
                    }
                }
            }
            let rivals = |m: usize| m != *n && table.stands[m].iter().any(|s| s.place == place);
            found[*n] = Found {
                place: Some(place),
                next,
                margin: first.total - second,
                only: table.stands[*n].len() == 1 && !part.rows.iter().any(|m| rivals(*m)),
                stands: stand_of(&table.stands[*n], place),
                fits: table.fits(*n, place, &first.scales),
                line_says: table.line_says(*n, place, &first.scales),
                proven,
                other_round: false,
                row_lost: false,
            };
        }
    }
}

/// The whole sheet. `own`: where each number stands by itself; `group_of_view`: for each view its group; `said`: the scales that the sheet names.
pub fn answer(
    table: &Table,
    notes: &[usize],
    own: &[Vec<Stand>],
    group_of_view: &[usize],
    said: &[f64],
    work: &mut Work,
) -> Answer {
    let groups = group_of_view.len();
    let tried: Vec<Vec<Tried>> = (0..groups)
        .map(|g| {
            if group_of_view.contains(&g) {
                proposed(&table.pairs(g), said, work)
            } else {
                Vec::new()
            }
        })
        .collect();
    let mut found = vec![Found::default(); table.numbers.len()];
    let mut by_group = vec![Scale::default(); groups];
    for cluster in clusters(table, groups) {
        let Some(all) = readings(table, &cluster, &tried, work) else {
            continue;
        };
        of_cluster(table, &cluster, &all, work, &mut found);
        let Some(first) = all.first() else { continue };
        for g in &cluster.groups {
            let mut others: Vec<Option<f64>> = Vec::new();
            for w in all.iter().filter(|w| w.total >= first.total - CLEAR) {
                if w.scales[*g] != first.scales[*g] && !others.contains(&w.scales[*g]) {
                    others.push(w.scales[*g]);
                }
            }
            by_group[*g] = Scale {
                scale: first.scales[*g],
                others,
                proven: true,
            };
        }
    }
    // A group without a number at one of its places has no scale, and that is known.
    for (g, scale) in by_group.iter_mut().enumerate() {
        scale.proven |= !table.parts.iter().any(|p| p.groups.contains(&g));
    }
    let beside = Beside {
        numbers: table.numbers,
        places: table.places,
        notes,
        own,
        stands: table.stands,
    };
    for n in 0..table.numbers.len() {
        if !is_drawn(table.numbers[n]) {
            found[n] = beside.found(n, &found);
        } else if table.stands[n].is_empty() {
            found[n].proven = true;
        }
    }
    for n in 0..found.len() {
        let Some(p) = found[n].place.filter(|p| !table.places[*p].touched) else {
            continue;
        };
        let at_arrow = |m: usize| {
            let q = found[m].place.map(|q| &table.places[q]);
            m != n
                && notes[m] == notes[n]
                && q.is_some_and(|q| q.touched && q.lead == table.places[p].lead)
        };
        found[n].other_round = !(0..found.len()).any(at_arrow);
    }
    for (n, f) in found.iter_mut().enumerate() {
        let Some(p) = f.place.filter(|p| table.places[*p].way == Way::Leader) else {
            continue;
        };
        let of_its_line = |s: &&Stand| table.places[s.place].lead == table.places[p].lead;
        f.row_lost = !table.stands[n].iter().filter(of_its_line).any(|s| s.level);
    }
    Answer {
        proven: found.iter().all(|f| f.proven) && by_group.iter().all(|s| s.proven),
        scales: group_of_view.iter().map(|g| by_group[*g].clone()).collect(),
        found,
    }
}

/// The places with marks of their own that no number has: a number may be lost there. A dimension line with its arrows; a
/// pair of arrows from outside that are no arrows of the sizes beside it; and a leader to a round, once for the rounds
/// that its arrow touches.
pub fn bare(places: &[Place], found: &[Found], is_drawn: &[bool]) -> Vec<usize> {
    // A depth or a note alone does not say how large its round is.
    let sized = found.iter().zip(is_drawn).filter(|(_, d)| **d);
    let taken: Vec<usize> = sized.filter_map(|(f, _)| f.place).collect();
    let has = |p: usize| {
        taken
            .iter()
            .any(|o| *o == p || places[*o].is_same(&places[p]))
    };
    // Both of its arrows are arrows of the sizes beside it: then it has no mark of its own.
    let is_borrowed = |p: &Place| {
        let of_another = |tip: &[f64; 2]| {
            let near = |o: &Place| {
                o.way == Way::Inside && o.tips.iter().any(|b| distance(*tip, *b) <= 0.05)
            };
            places.iter().any(near)
        };
        p.tips.iter().all(of_another)
    };
    let mut out = Vec::new();
    for (i, p) in places.iter().enumerate() {
        let is_bare = match p.way {
            Way::Inside => !has(i),
            Way::Outside => !has(i) && !is_borrowed(p),
            // The round at which the arrow ends has no number, though another round on its middle may have one.
            Way::Leader => {
                let at_arrow = |o: &Place| o.lead == p.lead && o.touched;
                let first = places.iter().position(at_arrow) == Some(i);
                first && p.is_round() && !taken.iter().any(|o| at_arrow(&places[*o]))
            }
        };
        if is_bare {
            out.push(i);
        }
    }
    out
}
