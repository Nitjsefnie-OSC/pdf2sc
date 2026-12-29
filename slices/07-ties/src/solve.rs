//! Slices 7 and 8 together: the best reading of the whole sheet, and for each tie how far the second best is behind. The
//! sheet is solved again without the tie, in every reading that is still near: the difference is its margin.
//! Provenance: original code. Decision: docs/decisions/314-ties-slice.md.

use crate::assign::Work;
use crate::drawn::Number;
use crate::places::Place;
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

fn stand_of(stands: &[Stand], place: usize) -> f64 {
    stands
        .iter()
        .find(|s| s.place == place)
        .map_or(0.0, |s| s.stands)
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
            let same = table.same_as(part, *n);
            let (mut second, mut next, mut proven) = (f64::NEG_INFINITY, None, true);
            for (i, whole) in near.iter().enumerate() {
                let Some((taken, sum)) =
                    table.solve(part, &whole.scales, Some((&same, place)), work)
                else {
                    proven = false;
                    break;
                };
                second = second.max(whole.total - whole.sums[k] + sum);
                if i == 0 {
                    next = taken[r];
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
            };
        }
    }
}

/// A note that is not drawn in its view (a depth, a thread, words) goes with the number of its note that stands before it
/// in its row, else with the first one of its note; without one it takes the place where it stands by itself.
fn of_note(
    n: usize,
    numbers: &[&Number],
    notes: &[usize],
    stands: &[Vec<Stand>],
    found: &[Found],
) -> Found {
    let mine = &numbers[n].area;
    let mates = (0..numbers.len()).filter(|m| {
        *m != n && notes[*m] == notes[n] && is_drawn(numbers[*m]) && found[*m].place.is_some()
    });
    let key = |m: &usize| {
        let o = &numbers[*m].area;
        let in_row = (o.top - mine.top).abs() < 0.5 * (mine.bottom - mine.top).abs().max(1.0);
        let before = in_row && o.left <= mine.left;
        // Before it in its row first, then the rows above it from the nearest on, then what comes after.
        let rank: f64 = if before {
            0.0
        } else if o.top <= mine.top {
            1.0
        } else {
            2.0
        };
        (
            rank,
            (mine.top - o.top).abs() + (mine.left - o.left).abs(),
            *m,
        )
    };
    let mate = mates.min_by(|a, b| {
        let (x, y) = (key(a), key(b));
        x.0.total_cmp(&y.0)
            .then(x.1.total_cmp(&y.1))
            .then(x.2.cmp(&y.2))
    });
    if let Some(m) = mate {
        return Found {
            next: None,
            stands: stand_of(&stands[n], found[m].place.unwrap_or(usize::MAX)),
            fits: None,
            line_says: None,
            ..found[m].clone()
        };
    }
    let (best, second) = (stands[n].first(), stands[n].get(1));
    match best {
        Some(s) if s.stands >= STANDS => Found {
            place: Some(s.place),
            next: second.map(|o| o.place),
            margin: s.stands - second.map_or(0.0, |o| o.stands)
                + CLEAR * f64::from(u8::from(second.is_none())),
            only: second.is_none(),
            stands: s.stands,
            proven: true,
            ..Found::default()
        },
        _ => Found {
            proven: true,
            ..Found::default()
        },
    }
}

/// The whole sheet. `group_of_view`: for each view its group; `said`: the scales that the sheet names.
pub fn answer(
    table: &Table,
    notes: &[usize],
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
    for n in 0..table.numbers.len() {
        if !is_drawn(table.numbers[n]) {
            found[n] = of_note(n, table.numbers, notes, table.stands, &found);
        } else if table.stands[n].is_empty() {
            found[n].proven = true;
        }
    }
    Answer {
        proven: found.iter().all(|f| f.proven) && by_group.iter().all(|s| s.proven),
        scales: group_of_view.iter().map(|g| by_group[*g].clone()).collect(),
        found,
    }
}

/// The places with a line of their own that no number has: a number may be lost there.
pub fn bare(places: &[Place], found: &[Found]) -> Vec<usize> {
    let has = |p: usize| {
        found
            .iter()
            .filter_map(|f| f.place)
            .any(|o| o == p || places[o].is_same(&places[p]))
    };
    (0..places.len())
        .filter(|p| places[*p].way == crate::places::Way::Inside && !has(*p))
        .collect()
}
