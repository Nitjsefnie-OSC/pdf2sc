//! The check over the whole page: what was read and is in no size stands in the list of what was left out.
//! Provenance: port of `missed` in `web/page/read.js`, of this repository.

use super::Left;
use super::areas::Why;
use super::geometry::round;
use super::ground::Ground;
use super::join::Item;
use super::run::Run;
use std::collections::HashSet;

/// A text that is in no size and in no list is a text that got lost, so it goes into the list.
pub fn missed(runs: &[Run], others: &[Option<Why>], items: &[Item], ground: &Ground) -> Vec<Left> {
    let listed = runs.iter().zip(others).filter(|(_, why)| why.is_some());
    let seen = listed.map(|(r, _)| r).chain(items.iter().map(|i| &i.run));
    let seen: HashSet<usize> = seen.flat_map(|r| r.from.iter().copied()).collect();
    let lost = ground.texts.iter().enumerate();
    lost.filter(|(i, _)| !seen.contains(i))
        .map(|(_, t)| {
            let ([x, y], h) = (t.at, t.height);
            Left {
                text: t.text.clone(),
                why: Why::Note,
                corners: [[x, y], [x + h, y], [x + h, y - h], [x, y - h]].map(round),
                used: false,
            }
        })
        .collect()
}
