//! Which holes a note about a thread can be for, when that is not plain: they are drawn in pieces, or it stands at one of several
//! equal ones without a word about how many (#201).
//! Provenance: original code. The rules are docs/decisions/62-tap-drill.md and 201-assumed.md.

use super::alike::in_two_widths;
use super::given::Note;
use super::lack;
use super::look_thread::{shown_as, with_size};
use super::no_drill::is_its_drill;
use super::page::View;
use super::round_sizes::ONE_OF_MORE;
use super::threads::Thread;
use super::unplaced::{Open, Wanted, equal, fitting, own, wanted};
use super::{Given, Res, Stop, stop};

pub const PIECES: &str = "a thread whose hole is not drawn as a whole circle";

/// The question about a thread whose hole is drawn with a gap, or in pieces that do not go on from one to the next: no size on
/// the sheet would help there.
pub(super) fn in_pieces(
    views: &[View],
    open: &[Open],
    note: &Note,
    sizes: &[Given],
    scale: Option<f64>,
) -> Res<()> {
    let Thread::Hole(tap) = &note.thread else {
        return Ok(());
    };
    let fits = |whole: bool| Wanted {
        whole,
        count: 1,
        typical: true,
        radius: shown_as(tap),
    };
    if with_size(sizes, note, tap).is_some() || !fitting(open, &fits(true), scale).is_empty() {
        return Ok(());
    }
    match fitting(open, &fits(false), scale).first() {
        Some(i) if scale.is_some() => {
            let about = format!("{{{}}}, in {}", note.size, views[open[*i].view].called());
            Err(stop(PIECES, &about))
        }
        _ => Ok(()),
    }
}

/// The question about a note without a count when the only holes that it fits are several equal ones. It is the same as for a size at
/// one of several equal rounds, so the thread can be taken for all of them, and marked (lack.rs).
pub(super) fn no_count(
    views: &[View],
    open: &[Open],
    note: &Note,
    sizes: &[Given],
    scale: Option<f64>,
) -> Res<()> {
    let (Thread::Hole(tap) | Thread::NoDrill(tap)) = &note.thread else {
        return Ok(());
    };
    if note.count != 1 || tap.typical || !note.confirmed || scale.is_none() {
        return Ok(());
    }
    // Its drawn hole may be measured already (no_drill.rs).
    let at = |s: &Given| {
        let mut views = views.iter().enumerate();
        let (view, v, arc) = views.find_map(|(i, v)| Some((i, v, own(v, s)?)))?;
        let many = equal(v, arc, |_| true).len();
        (!in_two_widths(v, arc)).then_some((view, many, arc.radius))
    };
    let measured = sizes.iter().find(|s| is_its_drill(tap, s));
    let found = match (measured, with_size(sizes, note, tap)) {
        (Some(s), _) => at(s).filter(|(_, many, _)| *many > 1),
        (None, Some(_)) => None,
        (None, None) => {
            let one = wanted(note, tap);
            let alone = !fitting(open, &one, scale).is_empty();
            let all = Wanted {
                typical: true,
                ..one
            };
            match fitting(open, &all, scale)[..] {
                [i] if !alone => Some((open[i].view, open[i].middles.len(), open[i].radius)),
                _ => None,
            }
        }
    };
    let Some((view, many, radius)) = found else {
        return Ok(());
    };
    let size = note.size;
    let about = format!(
        "{{{size}}}, {many} equal rounds in {}",
        views[view].called()
    );
    let rounds = lack::Open::Rounds {
        view,
        size,
        many,
        radius,
    };
    Err(Stop {
        open: Some(rounds.into()),
        ..stop(ONE_OF_MORE, &about)
    })
}
