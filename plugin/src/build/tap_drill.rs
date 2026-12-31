//! How deep the drill of a tapped hole goes, and its point, when the views show it from the side (#371). A depth in the note is that of
//! the thread, unless the note says that it is the drill's. The drill's own depth comes from a size of the drawing, or else from the
//! lines, and then it is marked, as the angle of its point is.
//! Provenance: original code; plane geometry. The rule is docs/decisions/62-tap-drill.md.

use super::given::{Note, Sizes, Turn};
use super::lack::{Lack, Lines, Open, with_lack};
use super::page::{Group, View, near};
use super::sides::roles;
use super::tap_lines::{Shown, holes_of};
use super::tap_marks::without_marks;
use super::threads::{Tap, Thread};
use super::turned::turned_roles;
use super::{Depth, Given, Res, Stop, stop};
use crate::file::{File, Kind};

pub const DEEPER: &str = "a drill that goes deeper than its thread, without a size";
pub const POINT: &str = "the point of a drill without its angle";

/// Points: a mark of a size at a place of the view, and how far the end of a line can be from where it belongs.
const MARK: f64 = 0.3;
const SLIP: f64 = 0.1;
/// Degrees: the point of a drill is not sharper and not blunter, and one that can be off by more is not measured.
const POINTS: [f64; 2] = [60.0, 160.0];
const COARSE: f64 = 5.0;

/// The drilled hole of a thread as a view shows it from the side.
#[derive(Clone, Debug, PartialEq)]
pub struct Drilled {
    /// The view, the paper's way along the hole, and where it begins and has its full width no more.
    pub view: usize,
    pub along: usize,
    pub mouth: f64,
    pub floor: f64,
    /// The angle of its point: which size, and how many degrees.
    pub point: Option<Depth>,
}

/// The views and the lines without the marks of the threads.
pub struct Clean {
    pub views: Vec<View>,
    pub groups: Vec<Group>,
}

/// Whether a hole can be the one of this note. `by`: how many mm of the part a point of the page is.
fn fits(note: &Note, tap: &Tap, one: &Shown, by: f64) -> bool {
    let [threaded, drilled, _] = one.deep();
    if tap.through || one.through {
        return tap.through == one.through || tap.deep.is_none();
    }
    let slip = MARK * by;
    match (&note.depth, &tap.deep) {
        (Some(d), Some(its)) if its.of_drill => {
            near(drilled * by, d.value, slip.max(0.02 * d.value))
        }
        // The lines may count the threads that run out to the thread or not.
        (Some(d), Some(_)) => {
            let pitch = (tap.major - tap.core) / 1.082_532;
            let most = if one.is_even() { slip } else { slip.max(pitch) };
            near(threaded * by, d.value, most)
        }
        _ => true,
    }
}

/// The size of the drawing that says how deep the drill goes.
fn sized(one: &Shown, sizes: &[Given]) -> Option<Depth> {
    let ends = [one.mouth, one.end];
    let is = |s: &&Given| match s.points[..] {
        [p, q] => {
            let (p, q) = (p[one.along], q[one.along]);
            let at = |a: f64, b: f64| near(a, ends[0], MARK) && near(b, ends[1], MARK);
            s.kind == Kind::Length && (at(p, q) || at(q, p))
        }
        _ => false,
    };
    let its = sizes.iter().find(is)?;
    Some(Depth {
        size: its.size,
        value: its.value,
    })
}

/// How many degrees the point has, and by how much that can be off.
fn angle(one: &Shown) -> Option<[f64; 2]> {
    let [_, end, tip] = one.deep();
    let (r, long) = (one.half[0], tip - end);
    one.tip?;
    let off = 2.0 * SLIP * (r + long) / (r * r + long * long);
    Some([2.0 * (r / long).atan(), off].map(f64::to_degrees))
}

fn open(rule: &str, note: &Note, tap: &Tap, open: Open) -> Stop {
    Stop {
        open: Some(open.into()),
        ..stop(rule, &format!("{{{}}}, {}", note.size, tap.name))
    }
}

/// Gives the note the depth of its drill and the angle of its point, or says which of them is missing.
fn complete(note: &mut Note, tap: &Tap, one: &Shown, sizes: &[Given]) -> Res<()> {
    let of_drill = tap.deep.as_ref().is_some_and(|d| d.of_drill);
    let is_said = of_drill || one.is_even() && note.depth.is_some();
    if !is_said && note.drill.is_none() {
        note.drill = sized(one, sizes);
    }
    if !is_said && note.drill.is_none() {
        return Err(open(
            DEEPER,
            note,
            tap,
            Open::Drill {
                note: note.size,
                view: one.view,
                k: one.along,
                ends: [one.mouth, one.end],
            },
        ));
    }
    if let Some(drill) = &note.drill {
        note.depth = Some(drill.clone());
    }
    if let (Some([degrees, off]), None) = (angle(one), &note.point) {
        let view = one.view;
        return Err(open(
            POINT,
            note,
            tap,
            Open::Point {
                note: note.size,
                view,
                degrees,
                off,
            },
        ));
    }
    Ok(())
}

/// Finds the tapped holes of the notes in the views and gives the notes what belongs to their drills. None when no view shows one from
/// the side with more than the walls of its drill. `side`: the view of a turned part from its side. `first`: first-angle projection.
pub fn tapped_holes(
    (file, turn): (&File, &Turn),
    (views, groups): (&[View], &[Group]),
    all: &mut Sizes,
    (side, first, by): (Option<usize>, bool, Option<f64>),
) -> Res<Option<Clean>> {
    let Some(by) = by else { return Ok(None) };
    let (mut clean, mut lines) = (views.to_vec(), None);
    match side {
        Some(i) => turned_roles(&mut clean, i, first),
        // Views that do not line up are a question of its own, later.
        None => _ = roles(&mut clean, first),
    }
    let mut notes = std::mem::take(&mut all.threads);
    for note in notes.iter_mut().filter(|n| n.confirmed) {
        let (Thread::Hole(tap) | Thread::NoDrill(tap)) = note.thread.clone() else {
            continue;
        };
        let its = |one: &Shown| fits(note, &tap, one, by) && side.is_none_or(|i| i == one.view);
        let Some(holes) = holes_of(&clean, (&tap, note.count), &all.used, by, its) else {
            continue;
        };
        let one = &holes[0];
        if !one.through {
            let made = complete(note, &tap, one, &all.used);
            made.map_err(|why| with_lack(why, file, turn, &clean, all, side))?;
            note.drilled = Some(Drilled {
                view: one.view,
                along: one.along,
                mouth: one.mouth,
                floor: one.end,
                point: note.point.clone(),
            });
        }
        let lines = lines.get_or_insert_with(|| groups.to_vec());
        without_marks(&mut clean, lines, &holes, &tap, by);
    }
    all.threads = notes;
    Ok(lines.map(|groups| Clean {
        views: clean,
        groups,
    }))
}

impl super::lack::Sheet<'_> {
    /// The angle of a point as it is drawn, in whole degrees. No scale says anything about it.
    pub(super) fn pointed(
        &self,
        view: &View,
        note: usize,
        degrees: f64,
        off: f64,
    ) -> Result<Lack, String> {
        if off > COARSE {
            return Err("the drawing is too small to measure on it".into());
        }
        if !(POINTS[0]..=POINTS[1]).contains(&degrees) {
            return Err("it is not as pointed as a drill".into());
        }
        let lines = Lines {
            points: Vec::new(),
            mm: degrees,
            off,
            way: format!("in {}", view.called()),
        };
        Ok(Lack::Point(note, lines))
    }
}
