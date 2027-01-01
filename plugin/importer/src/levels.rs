//! A sheet whose views show places of different height (#362): steps, pads, rims and pockets. It is tried only when there is no part in any
//! of the older ways and the reason is about lines that they cannot explain. One part that the views fit is built. When they fit another
//! one too, "Build it" makes the simplest, with a mark that says which area could be otherwise, and "Stop" asks.
//! Decision: docs/decisions/362-levels.md. Provenance: original code; which parts fit, `plugin/src/build/levels` says.

use crate::ask::Question;
use crate::part::Why;
use crate::sizes::Read;
use crate::tried::{Doubt, Tried};
use pdf2sc_plugin::build::levels::{BLIND_SIDE, NO_MORE, ROOTS, SLANTED, UNDERCUT};
use pdf2sc_plugin::build::places::NO_SIZE;

/// The reason of the importer itself (reasons.txt).
pub const TWO_HEIGHTS: &str = "views that fit parts with other heights too";

/// Why the older ways make no part, when places of different height can be the reason.
const LINES: [&str; 14] = [
    "two outlines, and no third view that says what belongs together",
    "lines inside a view that form no closed window",
    "lines inside a view: a pocket, a rib or a step that no outline shows",
    "dashed lines that no round and no outline explains",
    NO_VIEW,
    "a window that could be a pocket: its lines are also those of something else",
    "a window that is not shown to go through",
    "something inside of a window",
    "a round inside of a view that is no hole and no slot",
    "a hole that is seen only from the side",
    "a round cut into an edge, and no view that shows how deep",
    "a round cut into an edge, and a text that can say how deep",
    "a hole through one wall or through more",
    "what its sizes make does not look like the drawing",
];

/// The one of them that says what is missing by itself.
const NO_VIEW: &str = "a side that no view shows";

/// What this way says better than the older ones: a shape that is left out, or the size that is missing.
const SAID: [&str; 5] = [SLANTED, UNDERCUT, BLIND_SIDE, ROOTS, NO_SIZE];

/// So many parts that fit are looked at before it is given up.
const MOST: usize = 4;

type Rows = Vec<[String; 2]>;

/// The part, or the better reason why there is none. None: this way has nothing to say. `why`: the reason of the older ways. `go`: from
/// the sizes to a part.
pub fn levels(
    read: &Read,
    why: &Why,
    doubt: Doubt,
    go: &dyn Fn(Read) -> (Rows, Result<Tried, Why>),
) -> Option<Result<(Rows, Tried), Why>> {
    if !LINES.contains(&why.rule.as_str()) {
        return None;
    }
    let mut first: Option<Why> = None;
    for nth in 0..MOST {
        let mut read = read.clone();
        (read.file.levels, read.file.not_round) = (Some(nth), true);
        let (rows, made) = match go(read.clone()) {
            (rows, Ok(made)) if made.built.odd.is_none() => (rows, made),
            (_, Ok(_)) => continue,
            (_, Err(new)) => {
                let is_last = new.rule == NO_MORE;
                first = first.or(Some(new));
                if is_last {
                    break;
                }
                continue;
            }
        };
        let fits = made.built.levels.clone()?;
        if fits.others.is_empty() {
            return Some(Ok((rows, made)));
        }
        let others = said(&fits.others);
        if doubt == Doubt::Stop {
            return Some(Err(Why {
                about: others,
                ..Why::new(TWO_HEIGHTS)
            }));
        }
        for i in &fits.sizes {
            let ask = Question::new(
                "can this area be otherwise?",
                format!("The views fit another part too: {others}"),
            );
            read.doubts.entry(*i).or_default().push(ask);
        }
        read.guesses.steps += 1;
        read.guesses.heights = Some(others);
        let (rows, made) = go(read);
        return Some(made.map(|made| (rows, made)));
    }
    // Where a view of a side is missing, a size of that side is no better reason.
    let is_better = |new: &Why| {
        SAID.contains(&new.rule.as_str()) && !(new.rule == NO_SIZE && why.rule == NO_VIEW)
    };
    first.filter(is_better).map(Err)
}

/// The areas that could be otherwise, as one text: the first three of them.
fn said(all: &[String]) -> String {
    let more = if all.len() > 3 { ", and more" } else { "" };
    format!("{}{more}.", all[..all.len().min(3)].join(", "))
}
