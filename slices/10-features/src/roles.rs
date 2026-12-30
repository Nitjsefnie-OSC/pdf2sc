//! What kind of thing each round is: a hole, the mouth of the hole inside it (counterbore, countersink, spotface), a tapped
//! hole, a groove. The rows of one note are one hole: first the hole, then its mouths, each at the round of its size.
//! Provenance: original code. Rule 171 of docs/standards/RULES.md: the rows of one hole note are one
//! hole.

use crate::doubt::Doubt;
use crate::draft::{Draft, Kind};
use crate::feature::Role;
use crate::words::{Mouth, Row};

fn around_same(a: &Draft, b: &Draft) -> bool {
    a.is_round() && b.is_round() && a.view == b.view && a.centre == b.centre
}

/// `.5 C'BORE X .2 DEEP`: is the size before the name of the mouth that of the mouth? It is when the note stands at the wider one of
/// two circles. With one circle it can be the hole as well, and the mouth is one that is not drawn.
fn is_size_of_mouth(drafts: &[Draft], i: usize) -> bool {
    let [(size, _, n), (mouth, _, of), ..] = &drafts[i].rows[..] else {
        return false;
    };
    let around = |d: &&Draft| around_same(&drafts[i], d);
    let is_inside = |d: &Draft| d.radius < drafts[i].radius;
    n == of
        && size.is_only_a_size()
        && mouth.mouth.is_some()
        && mouth.diameter.is_none()
        && drafts.iter().filter(around).any(is_inside)
        && !drafts
            .iter()
            .any(|d| around_same(&drafts[i], d) && d.radius > drafts[i].radius)
}

/// The rows of a note that are about a mouth go to the round around the same middle that is as large as the row says, or that
/// has no note of its own.
pub(crate) fn mouths(drafts: &mut [Draft]) {
    for i in 0..drafts.len() {
        if is_size_of_mouth(drafts, i) {
            drafts[i].rows.remove(0);
        }
        let moved: Vec<(Row, f64, usize)> = drafts[i]
            .rows
            .iter()
            .skip(1)
            .filter(|r| r.0.mouth.is_some())
            .cloned()
            .collect();
        if moved.is_empty() {
            continue;
        }
        drafts[i].rows.retain(|r| !moved.contains(r));
        for (row, unit, n) in moved {
            let fits = |d: &Draft| match row.wide(unit) {
                Some(said) => (said / 2.0 - d.radius).abs() <= 0.02 * d.radius + 0.05,
                None => d.rows.is_empty(),
            };
            // One round is one mouth: a second row about a mouth of the same size is about something that is not drawn.
            let is_free = |d: &Draft| d.rows.iter().all(|r| r.0.mouth.is_none());
            let target = (0..drafts.len()).find(|&j| {
                let d = &drafts[j];
                j != i && around_same(&drafts[i], d) && fits(d) && is_free(d)
            });
            let j = match target {
                Some(j) => {
                    drafts[j].said.push(n);
                    j
                }
                None => {
                    let doubt = Doubt::MouthNotDrawn { reading: n };
                    drafts[i].doubts.push(doubt);
                    // The note may stand at the mouth itself: then its row stays there.
                    if row.diameter.is_none() || !fits(&drafts[i]) || !is_free(&drafts[i]) {
                        continue;
                    }
                    i
                }
            };
            if row.is_inch_by_fraction(unit) {
                drafts[j].doubts.push(Doubt::InchByFraction { reading: n });
            }
            if let Some(d) = row.wide(unit) {
                drafts[j].sized(d, n);
            }
            drafts[j].rows.insert(0, (row, unit, n));
        }
    }
}

/// The role of each draft, with the doubts that its note leaves. `of` in a mouth is the number of the draft inside it.
pub(crate) fn roles(drafts: &mut [Draft]) -> Vec<Role> {
    let mut out = Vec::new();
    for i in 0..drafts.len() {
        let inner = (0..drafts.len())
            .filter(|&j| {
                j != i && around_same(&drafts[i], &drafts[j]) && drafts[j].radius < drafts[i].radius
            })
            .max_by(|a, b| drafts[*a].radius.total_cmp(&drafts[*b].radius));
        let draft = &mut drafts[i];
        let unknown: Vec<usize> = draft
            .rows
            .iter()
            .filter(|r| r.0.unknown || r.0.circle)
            .map(|r| r.2)
            .collect();
        draft.doubts.extend(
            unknown
                .into_iter()
                .map(|reading| Doubt::NotUnderstood { reading }),
        );
        let first = draft.rows.first().cloned();
        let role = match (draft.kind, first) {
            (Kind::Slot, _) => Role::Slot,
            (Kind::Step, _) => Role::Step,
            (Kind::Ring, _) => Role::Ring,
            (Kind::Round { bite: true, .. }, _) => Role::Groove,
            (
                Kind::Round { .. },
                Some((
                    Row {
                        mouth: Some(kind),
                        angle,
                        ..
                    },
                    ..,
                )),
            ) => Role::Mouth {
                kind,
                of: inner,
                angle,
            },
            (
                Kind::Round { .. },
                Some((
                    Row {
                        thread: Some(thread),
                        ..
                    },
                    unit,
                    _,
                )),
            ) => {
                let mut thread = thread;
                // A thread that is named M has its diameter and its pitch in mm, and one of the inch series has them in inches,
                // whatever the unit of the sheet is (rule 48 of docs/standards/RULES.md).
                let own = if thread.name.starts_with('M') {
                    1.0
                } else {
                    25.4
                };
                thread.nominal = thread.nominal.map(|n| n * own);
                thread.pitch = thread.pitch.map(|n| n * own);
                thread.deep = thread.deep.map(|n| n * unit);
                Role::Tapped(thread)
            }
            (Kind::Round { hidden: false, .. }, _) if inner.is_some() => {
                // Two rounds around one middle and no word: the wider one is taken as a counterbore, and says so.
                draft.doubts.push(Doubt::MouthAssumed);
                Role::Mouth {
                    kind: Mouth::Counterbore,
                    of: inner,
                    angle: None,
                }
            }
            (Kind::Round { .. }, _) => Role::Hole,
        };
        out.push(role);
    }
    out
}
