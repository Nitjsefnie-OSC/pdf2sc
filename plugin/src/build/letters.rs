//! Letters that a sheet draws as lines, as wide as the edges and inside of a view (#148): a row of small shapes, of which enough can
//! be no opening, since they have loose ends or something inside. They are taken for no edges, and their lines are named (over.rs).
//! A row of plain closed shapes stays what it is: it can be slots, and the builder asks for their sizes.
//! Provenance: original code; plane geometry.

use super::Given;
use super::frame::from_line;
use super::heaps::{Heap, heaps};
use super::outer::split;
use super::page::{Bounds, Group, Line, P, TOUCH, View, dist, outlines};
use super::turned::aslant;
use super::views::at_places;

/// The width of the lines that were taken for letters: narrower than any line of a sheet, as LOOSE (one_width.rs) is, and not the
/// same, since each of them is counted, however short it is.
pub const LETTERS: f64 = -2.0;
/// Points: no letter in a drawing is higher.
const HIGH: f64 = 40.0;
/// Fewer in a row are no word.
const WORD: usize = 4;
/// Of the shapes in a row, so many can be no openings: one in so many.
const ONE_IN: usize = 3;
/// More small lines than this are not looked through.
const MOST: usize = 8000;

/// Whether it is one closed line without anything in it, as an opening of a part is.
fn is_opening(h: &Heap) -> bool {
    let pieces = split(&View::new(h.lines.clone(), &h.arcs));
    let n = pieces.corners.len();
    let (mut ends, mut of) = (vec![0; n], (0..n).collect::<Vec<_>>());
    for &(i, k, _) in &pieces.all {
        ends[i] += 1;
        ends[k] += 1;
        let (a, b) = (of[i], of[k]);
        of.iter_mut().filter(|c| **c == a).for_each(|c| *c = b);
    }
    n > 0 && ends.iter().all(|e| *e == 2) && of.iter().all(|c| *c == of[0])
}

/// Whether it is nothing but slanted strokes side by side, as hatching is.
fn is_hatching(h: &Heap) -> bool {
    let falls = |(a, b): &Line| (b[0] - a[0]) * (b[1] - a[1]) > 0.0;
    let same = |l: &Line| aslant(l) && falls(l) == falls(&h.lines[0]);
    h.arcs.is_empty() && h.lines.iter().all(same)
}

fn within(a: &Bounds, b: &Bounds) -> bool {
    (0..2).all(|k| b[k] < a[k] && a[k + 2] < b[k + 2])
}

/// The shapes that stand in one row along the page's x (k = 0) or y, each at most a blank from the one before.
fn rows(all: &[Heap], k: usize) -> Vec<Vec<usize>> {
    let high = |i: usize| all[i].bounds[3 - k] - all[i].bounds[1 - k];
    let mut order: Vec<usize> = (0..all.len()).collect();
    order.sort_by(|a, b| all[*a].bounds[k].total_cmp(&all[*b].bounds[k]));
    let mut out: Vec<Vec<usize>> = Vec::new();
    for i in order {
        let fits = |row: &Vec<usize>| {
            let last = row[row.len() - 1];
            let tall = row.iter().map(|r| high(*r)).fold(high(i), f64::max);
            let (a, b) = (&all[last].bounds, &all[i].bounds);
            let gap = b[k] - a[k + 2];
            let beside = a[3 - k].min(b[3 - k]) - a[1 - k].max(b[1 - k]);
            gap < 1.5 * tall && beside > 0.4 * high(last).min(high(i)) && high(i) > 0.2 * tall
        };
        match out.iter_mut().find(|row| fits(row)) {
            Some(row) => row.push(i),
            None => out.push(vec![i]),
        }
    }
    out.retain(|row| row.len() >= WORD);
    out
}

/// Whether a size ends at one of the shape's own ends, or is that of a round of it.
fn has_size(h: &Heap, sizes: &[Given]) -> bool {
    let ends = h.lines.iter().flat_map(|l| [l.0, l.1]);
    let ends: Vec<P> = ends.chain(h.arcs.iter().flat_map(|c| c.ends())).collect();
    let at_end = |s: &Given| {
        let mut marks = s.points.iter();
        s.points.len() == 2 && marks.any(|p| ends.iter().any(|e| dist(*p, *e) < TOUCH))
    };
    sizes
        .iter()
        .any(|s| at_end(s) || s.points.len() == 3 && at_places(s, h))
}

/// The lines of this group that are letters, as a group of their own.
fn letters_of(outline: &Group, sizes: &[Given]) -> Option<Group> {
    let is_small = |l: &Line| dist(l.0, l.1) < HIGH;
    let (lines, long): (Vec<Line>, Vec<Line>) = outline.lines.iter().copied().partition(is_small);
    let arcs = outline.arcs.iter().copied();
    let (arcs, wide): (Vec<_>, Vec<_>) = arcs.partition(|c| !c.whole() && 2.0 * c.radius < HIGH);
    if lines.len() + arcs.len() > MOST || long.is_empty() {
        return None;
    }
    let group = |lines: Vec<Line>, arcs| Group {
        lines,
        arcs,
        ..Group::default()
    };
    // A short edge or a round corner of an outline hangs on a long one.
    let ends: Vec<P> = long.iter().flat_map(|l| [l.0, l.1]).collect();
    let hangs = |h: &Heap| {
        let mut mine: Vec<Line> = h.lines.clone();
        mine.extend(h.arcs.iter().flat_map(|c| c.pieces()));
        let on_long = |p: P| long.iter().any(|l| from_line(p, *l) < TOUCH);
        let on_mine = |p: &P| mine.iter().any(|l| from_line(*p, *l) < TOUCH);
        mine.iter().any(|l| on_long(l.0) || on_long(l.1)) || ends.iter().any(on_mine)
    };
    let around: Vec<Heap> = heaps(&group(long.clone(), wide));
    // A table or the frame of the sheet has no size at it.
    let is_view = |h: &&Heap| sizes.iter().any(|s| at_places(s, h));
    let views: Vec<Bounds> = around.iter().filter(is_view).map(|h| h.bounds).collect();
    let mut small = heaps(&group(lines, arcs));
    small.retain(|h| {
        let b = h.bounds;
        let is_low = (0..2).all(|k| b[k + 2] - b[k] < HIGH);
        is_low && views.iter().any(|v| within(&b, v)) && !hangs(h) && !has_size(h, sizes)
    });
    let is_word = |row: &Vec<usize>| {
        let strange = row.iter().filter(|i| !is_opening(&small[**i])).count();
        strange * ONE_IN >= row.len() && !row.iter().all(|i| is_hatching(&small[*i]))
    };
    let words = (0..2).flat_map(|k| rows(&small, k)).filter(is_word);
    let mut letters: Vec<usize> = words.flatten().collect();
    letters.sort_unstable();
    letters.dedup();
    if letters.is_empty() {
        return None;
    }
    let of = |i: &usize| &small[*i];
    let lines = letters.iter().flat_map(|i| of(i).lines.clone()).collect();
    let arcs = letters.iter().flat_map(|i| of(i).arcs.clone()).collect();
    Some(Group {
        width: LETTERS,
        ..group(lines, arcs)
    })
}

/// Takes the letters out of this group. None when it has none.
pub fn take_letters(outline: &mut Group, sizes: &[Given]) -> Option<Group> {
    let letters = letters_of(outline, sizes)?;
    outline.lines.retain(|l| !letters.lines.contains(l));
    outline.arcs.retain(|c| !letters.arcs.contains(c));
    let arcs = outline.arcs.iter_mut().enumerate();
    arcs.for_each(|(id, c)| c.id = id);
    Some(letters)
}

/// Takes the letters from the lines of the outlines into the loose ones.
pub fn without_letters(groups: &mut Vec<Group>, sizes: &[Given]) {
    let Ok(width) = outlines(groups, sizes).map(|o| o.width) else {
        return;
    };
    let outline = groups.iter_mut().find(|g| !g.dash && g.width == width);
    let letters = outline.and_then(|o| take_letters(o, sizes));
    groups.extend(letters);
}

/// How many lines and arcs inside of this view were taken for letters.
pub fn letters_in(groups: &[Group], v: &View) -> usize {
    let mine = || groups.iter().filter(|g| g.width == LETTERS);
    let lines = mine().flat_map(|g| &g.lines);
    let lines = lines.filter(|l| v.holds(&l.0) && v.holds(&l.1)).count();
    let arcs = mine().flat_map(|g| &g.arcs);
    lines + arcs.filter(|c| v.holds(&c.centre)).count()
}
