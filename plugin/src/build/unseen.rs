//! A turned part whose diameters stand beside the view of its end, and a bore that only that view shows (#201): a sheet
//! without hidden lines says that it is there, and not how deep it is. That is a question, until THRU stands beside its size.
//! Provenance: original code; plane geometry.

use super::diameters::Diameters;
use super::page::{Arc, P, TOUCH, View, near};
use super::walls::NO_DEPTH_AT_ALL;
use super::{Given, Res, stop};

/// The views of the ends of a turned part.
fn ends(views: &[View], side: usize) -> impl Iterator<Item = &View> {
    let others = views.iter().enumerate().filter(move |(i, _)| *i != side);
    others.map(|(_, v)| v)
}

fn has_circle(v: &View, r: f64) -> bool {
    let is = |c: &Arc| c.whole() && near(c.radius, r, TOUCH);
    v.arcs.iter().any(is)
}

/// Whether a diameter with its dimension line here belongs to a circle of an end view: it is as wide, and right above, below
/// or beside it.
pub fn beside_an_end(views: &[View], side: usize, middle: P, r: f64) -> bool {
    let level = |c: &Arc| (0..2).any(|k| near(c.centre[k], middle[k], 1.0));
    ends(views, side).any(|v| has_circle(v, r) && v.arcs.iter().any(level))
}

/// The bore that each end view shows and the side view does not, on a sheet without any hidden line. `narrowest`: the least
/// radius of the outside, in mm. None when there is no such bore, or when it can be something else.
pub fn unseen_bore<'a>(
    views: &[View],
    side: usize,
    known: &Diameters<'a>,
    narrowest: f64,
) -> Res<Option<&'a Given>> {
    let bare = |v: &View| v.dashed.is_empty() && v.dashed_arcs.is_empty();
    let not_shown = known.not_shown();
    let Some(first) = not_shown.first() else {
        return Ok(None);
    };
    let (r, given) = (first.on_page, first.given);
    let is_bore = views.len() > 1
        && views.iter().all(bare)
        && ends(views, side).all(|v| has_circle(v, r))
        && not_shown.iter().all(|k| k.given.value == given.value)
        && given.depth.is_none()
        && given.value / 2.0 < narrowest;
    if !is_bore {
        return Ok(None);
    }
    if !not_shown.iter().any(|k| k.given.through) {
        return Err(stop(NO_DEPTH_AT_ALL, &given.name()));
    }
    Ok(Some(given))
}
