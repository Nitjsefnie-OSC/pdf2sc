//! The check over the whole page: what was read and is in no size stands in the list of what was left out.
//! Provenance: port of `missed` in `web/page/read.js`, of this repository; `only_words` is original code.

use super::Left;
use super::apart::is_size;
use super::areas::Why;
use super::doubt::Doubt;
use super::geometry::round;
use super::ground::Ground;
use super::join::Item;
use super::run::Run;
use super::unsaid::text_of;
use std::collections::HashSet;

/// A text that is in no size and in no list is a text that got lost, so it goes into the list.
fn missed(runs: &[Run], others: &[Option<Why>], items: &[Item], ground: &Ground) -> Vec<Left> {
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

/// A whole size that is only a word of another one, 6.25 3.75: nobody would look for it there, so it is in the list too (#301).
fn only_words(items: &[Item]) -> Vec<Left> {
    let words = |item: &Item| -> Vec<String> {
        let doubts = item.main.doubts.iter();
        let among = doubts.filter_map(|d| match d {
            Doubt::Among(words) => Some(words.split(" ... ")),
            _ => None,
        });
        among
            .flatten()
            .filter(|w| is_size(w))
            .map(String::from)
            .collect()
    };
    let each = items.iter().flat_map(|item| {
        words(item).into_iter().map(|text| Left {
            text,
            why: Why::Note,
            corners: item.run.corners(0.0).map(round),
            used: false,
        })
    });
    each.collect()
}

/// All texts of the page that are in no size. `used`: those that the general tolerance and the title block were read from.
pub fn left_out(
    runs: &[Run],
    others: &[Option<Why>],
    items: &[Item],
    ground: &Ground,
    used: &HashSet<usize>,
) -> Vec<Left> {
    let left = runs.iter().zip(others).enumerate();
    let left = left.filter_map(|(i, (r, why))| {
        let why = why.filter(|w| *w != Why::Joined)?;
        let text = text_of(r);
        Some(Left {
            why,
            corners: r.corners(0.0).map(round),
            // What stands above or behind it was not looked at there.
            used: used.contains(&i) && text == r.text,
            text,
        })
    });
    let mut left: Vec<Left> = left.collect();
    left.extend(missed(runs, others, items, ground));
    left.extend(only_words(items));
    left
}
