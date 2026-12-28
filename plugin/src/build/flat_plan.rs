//! The plan of a flat part (#31), by the same rules as every other one: what stands on the drawing is used, named or a
//! question (#78), and a word that the drawing contradicts is a question (#92). Such a file has the lines of its outline
//! and holes only, so there are no lines beside a view or beyond it to look at.
//! Provenance: original code.

use super::aside::{for_reference, said_of};
use super::flat::{Flat, flat};
use super::flat_holes::is_round;
use super::follows::MIDDLE;
use super::given::Sizes;
use super::look_hidden::{ASSUMED, bare};
use super::net::{Known, Net, Tie};
use super::page::P;
use super::places::AGREE;
use super::plan::Plan;
use super::unused::left_out;
use super::views::Chosen;
use super::{Given, Res, stop};
use crate::file::File;

/// CENTERED beside a length has to be true in the part: its two ends lie evenly about the middle of the outline, as far as
/// the rounding of the sizes lets anybody say. `truth`: the corners and the holes, by the sizes.
pub fn in_the_middle(s: &Given, net: &Net, truth: &[P], (tie, known): &(Tie, Known)) -> Res<()> {
    let (Some(word), &Tie::Level(k, from, to)) = (&s.centered, tie) else {
        return Ok(());
    };
    let ends = [from, to].map(|level| truth[net.corner_on(k, level)][k]);
    let along = || truth[..net.sides].iter().map(|p| p[k]);
    let whole = along().fold(f64::INFINITY, f64::min) + along().fold(f64::NEG_INFINITY, f64::max);
    let off = (ends[0] + ends[1] - whole).abs() / 2.0;
    if off <= known.slack + net.slack(tie) + AGREE {
        return Ok(());
    }
    let off = crate::measure::tidy(off, 3);
    let about = format!(
        "\"{word}\" beside {}, which is {off} mm off the middle",
        s.name()
    );
    Err(stop(MIDDLE, &about))
}

/// `per_mm`: points of the page for a mm, by the scale of the file.
pub fn flat_plan(file: &File, chosen: &Chosen, all: &Sizes, per_mm: Option<f64>) -> Res<Plan> {
    let Flat {
        draft,
        sheet,
        mut assumed,
        over,
    } = flat(file, &chosen.groups, all, per_mm)?;
    let used = draft.sizes_in_steps();
    let (taken, aside): (Vec<_>, Vec<_>) = all.aside.iter().partition(|s| used.contains(&s.0.size));
    let taken = taken.into_iter().map(|s| s.0.clone());
    let mut sizes: Vec<Given> = all.used.iter().cloned().chain(taken).collect();
    for s in &mut sizes {
        // The word is true, and no place goes by it: it is named. THRU at a round is what its hole goes by.
        s.other = s.other.take().or(s.centered.take());
        s.through = s.through && !is_round(s);
    }
    let aside: Vec<&Given> = aside.into_iter().map(|s| &s.0).collect();
    let mut said: Vec<String> = for_reference(&aside).into_iter().collect();
    said.extend(aside.iter().flat_map(|s| said_of(s, false)));
    let mut not = left_out(file, chosen, &sizes, said, &draft.steps);
    not.extend(draft.not);
    assumed.extend(draft.assumed);
    if bare(&sheet) {
        assumed.push(ASSUMED.into());
    }
    Ok(Plan {
        framed: false,
        not,
        over,
        assumed,
        taps: Vec::new(),
        chamfers: Vec::new(),
        ends: Default::default(),
        sheet,
        kind: draft.kind.into(),
        will: draft.will,
        roles: draft.roles,
        tolerated: draft.tolerated,
        steps: draft.steps,
        sizes: sizes.iter().map(|s| s.size).collect(),
    })
}
