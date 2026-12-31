//! Sides that the part has straight although the sheet draws them a little aslant, and steps that it does not have because they are drawn
//! so small (#78): each is named, whichever way the part was built. How exact a file is, its own lines say: what is level in it by
//! intent shows how far two ends of a line are off by rounding alone, and only what stands out from that is a side.
//! Provenance: original code; plane geometry. The limits are explained in docs/decisions/78-nothing-left-out.md.

use super::frame::place;
use super::given::{Turn, marks};
use super::heaps::Heap;
use super::in_pieces::whole_sides;
use super::lost::SEEN;
use super::page::{Line, P, TOUCH, dist};
use super::pictures::pictures;
use super::plan::Plan;
use super::plate_side::hidden;
use super::scale::on_part;
use super::small_sides::{EXACT, MANY, reach, words};
use super::views::Chosen;
use crate::file::File;

/// How the text of `assumed` about such sides begins. The importer makes a guess of it.
pub const STRAIGHT: &str = "a small side is drawn, and the part does not have it: ";
/// The same about a thin view in a file whose lines are not exact.
pub const LOOSE: &str =
    "the lines of this file are not exact, so a small slant of a thin view would not be seen: ";

/// Points: a side that goes further aside is built, or a question (lost.rs). In a loose file the corners that count there can be a little
/// nearer to each other than the ends of this one line.
const LOST: f64 = 2.0 * SEEN;
/// Points: less is nothing that a file with two or three digits after the point can say.
const FINE: f64 = 0.0125;
/// A share of a thin view: so much less wide is another part there, also when it is less than `FINE`.
const SHARE: f64 = 0.01;
/// The same for a view whose lines are not exact: twice what they are off by can be the slant of one side.
const LOOSE_SHARE: f64 = 0.005;
/// Times: when each end is off by chance, by at most the same, half of the lines are off by up to 0.59 of that, and none by more than
/// twice that. So this is the most, and what stands out from it is no chance.
const AT_MOST: f64 = 3.4;
const STANDS_OUT: f64 = 5.0;
/// Times: two ends that should be one are off in both ways of the paper.
const APART: f64 = 5.0;
/// Degrees: two lines that go on so straight are pieces of one curve.
const SMOOTH: f64 = 10.0;
/// So many pieces in a row make a curve. Fewer can be a flat roof.
const PIECES: usize = 4;

/// How far a line is from level or upright.
fn off(l: &Line) -> f64 {
    let [x, y] = reach(l);
    x.min(y)
}

/// How far the middle one of the lines is off that are nearly level or upright. Up to half of them may lean by intent, as both sides of a
/// shaft do. None with too few to say it.
fn noise(shapes: &[&Heap], by: f64) -> Option<f64> {
    let long = |l: &&Line| dist(l.0, l.1) >= 2.0 * TOUCH * by;
    let lines = shapes.iter().flat_map(|s| &s.lines).filter(long);
    let mut all: Vec<f64> = lines.map(off).filter(|off| *off < SEEN * by).collect();
    all.sort_by(f64::total_cmp);
    (all.len() >= 3).then(|| all[(all.len() - 1) / 2])
}

/// Whether another line has this place, or goes through it.
fn meets(p: P, own: usize, all: &[Line], near: f64) -> bool {
    all.iter().enumerate().any(|(i, (a, b))| {
        let way = [b[0] - a[0], b[1] - a[1]];
        let square = (way[0] * way[0] + way[1] * way[1]).max(1e-12);
        let t = ((p[0] - a[0]) * way[0] + (p[1] - a[1]) * way[1]) / square;
        let t = t.clamp(0.0, 1.0);
        i != own && dist(p, [a[0] + way[0] * t, a[1] + way[1] * t]) <= near
    })
}

/// The number of the line that goes on from `end` nearly as straight as this one, and its other end.
fn goes_on(from: P, end: P, own: usize, all: &[Line], near: f64) -> Option<(usize, P)> {
    let turn = |to: P| {
        let (a, b) = (
            (end[1] - from[1]).atan2(end[0] - from[0]),
            (to[1] - end[1]).atan2(to[0] - end[0]),
        );
        let by = (a - b).abs().to_degrees();
        by.min(360.0 - by)
    };
    all.iter().enumerate().find_map(|(i, (a, b))| {
        let to = if dist(*a, end) <= near {
            *b
        } else if dist(*b, end) <= near {
            *a
        } else {
            return None;
        };
        (i != own && turn(to) < SMOOTH).then_some((i, to))
    })
}

/// Whether this line is a piece of a curve that the file draws in straight pieces: nearly level where the curve is.
fn of_a_curve(at: usize, all: &[Line], near: f64) -> bool {
    let mut count = 1;
    for (mut from, mut end) in [all[at], (all[at].1, all[at].0)] {
        let mut own = at;
        while count < PIECES {
            let Some((next, to)) = goes_on(from, end, own, all, near) else {
                break;
            };
            (own, from, end) = (next, end, to);
            count += 1;
        }
    }
    count >= PIECES
}

/// The small sides of one view that are lost. `from`: less is rounding. `near`: ends that are no further apart are one.
fn sides_of(shape: &Heap, from: f64, near: f64) -> Vec<Line> {
    let b = shape.bounds;
    let wide = [b[2] - b[0], b[3] - b[1]];
    // On a thin view the corners of a hexagon look like pieces of one side.
    let all = if wide[0].min(wide[1]) * 0.45 < TOUCH {
        shape.lines.clone()
    } else {
        whole_sides(&shape.lines)
    };
    // The end of a view that is as thin itself is no small side.
    let is_end = |l: &Line| {
        let by = reach(l);
        (0..2).any(|k| by[1 - k] <= near && wide[k] - by[k] <= near)
    };
    let is_lost = |l: &Line| reach(l).into_iter().any(|by| (from..LOST).contains(&by));
    let found = all.iter().enumerate().filter(|(i, l)| {
        is_lost(l)
            && !is_end(l)
            && [l.0, l.1].iter().all(|p| meets(*p, *i, &all, near))
            && !of_a_curve(*i, &all, near)
    });
    found.map(|(_, l)| *l).collect()
}

/// What the part does not have of its small sides, for `assumed`. A picture has no places that are so exact.
pub fn told(file: &File, chosen: &Chosen) -> Vec<String> {
    if file.drawing.is_picture() {
        return Vec::new();
    }
    // On a sheet that is looked at larger the rounding of its file is larger too. What the builder takes as one place is not.
    let by = file.drawing.larger.unwrap_or(1.0);
    let sizes = Turn::new(file.drawing.turn).map(|turn| marks(file, &turn));
    let aslant = pictures(&chosen.shapes, &sizes.unwrap_or_default());
    let views = chosen.shapes.iter().enumerate();
    let views: Vec<&Heap> = views
        .filter(|(i, _)| !aslant.contains(i))
        .map(|(_, shape)| shape)
        .collect();
    let Some(noise) = noise(&views, by) else {
        return Vec::new();
    };
    let near = (APART * noise).max(EXACT * by);
    let up_to = AT_MOST * noise;
    let (mut sides, mut loose) = (Vec::new(), Vec::new());
    for shape in views {
        let b = shape.bounds;
        let thin = (b[2] - b[0]).min(b[3] - b[1]);
        let least = (SHARE * thin).clamp(EXACT * by, FINE * by);
        let from = least.max(STANDS_OUT * noise);
        let mut its = sides_of(shape, from, near);
        // A dashed line ends in gaps, so nothing has to meet it.
        let (dashed, _) = hidden(shape, &chosen.groups);
        let is_side = |l: &Line| dist(l.0, l.1) > 4.0 * TOUCH && (from..LOST).contains(&off(l));
        its.extend(dashed.into_iter().filter(is_side));
        sides.extend(its.into_iter().map(|l| (l, b)));
        if up_to > LOOSE_SHARE * thin && up_to > FINE * by {
            loose.push(b);
        }
    }
    let mut out = Vec::new();
    if sides.len() > MANY {
        out.push(format!("{STRAIGHT}{} lines of its views", sides.len()));
    } else if !sides.is_empty() {
        out.push(format!("{STRAIGHT}{}", words(file, sides.iter())));
    }
    if !loose.is_empty() {
        let page = [0.0, 0.0, file.drawing.page.width, file.drawing.page.height];
        let mut all: Vec<String> = Vec::new();
        for b in loose {
            let text = on_part(&place(b, page), &file.drawing);
            let text = format!("the view {text}");
            if !all.contains(&text) {
                all.push(text);
            }
        }
        all.truncate(4);
        let up_to = up_to / by;
        out.push(format!(
            "{LOOSE}{}, up to {up_to:.2} points of the paper",
            all.join("; ")
        ));
    }
    out
}

/// The plan that names them as well.
pub fn with(mut plan: Plan, told: Vec<String>) -> Plan {
    plan.assumed.extend(told);
    plan
}
