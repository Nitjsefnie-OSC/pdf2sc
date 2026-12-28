//! What belongs to the sheet and not to the part: its frame with the zones, the title block, tables, tolerance frames, notes,
//! scales and marks of the surface. Their numbers are no sizes; each is kept with the reason.
//! Provenance: port of `web/page/read-sheet.js`, of this repository.

use super::geometry::{Area, box_of, grown, holds};
use super::grids::{grids, rim_of};
use super::ground::Ground;
use super::letters::upper;
use super::marks::{at_check, at_surface, in_circle, in_hexagon, stacked_scale};
use super::phrases::{has_phrase, is_title};
use super::run::Run;
use super::scan::Scan;
use crate::shapes::Point;

/// Why a text is no size.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Why {
    Title,
    Table,
    Zone,
    Frame,
    Scale,
    Letter,
    Flag,
    Finish,
    Note,
    Strange,
    /// The same size in another unit: it went into the size beside it.
    Second,
}

/// A scale in words: `of` on the paper for `to` of the part.
#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    pub of: f64,
    pub to: f64,
    pub text: String,
    /// 1/2 can be a scale, and also the first of two sheets.
    slash: bool,
}

pub struct Sheet {
    /// Of each run why it is no size.
    pub others: Vec<Option<Why>>,
    pub tables: Vec<Area>,
    pub rim: Option<Area>,
    pub scale: Option<Said>,
    /// Scales that do not agree: none of them is taken.
    pub unsure: Vec<String>,
    turn: [f64; 2],
}

fn turned([cos, sin]: [f64; 2], [x, y]: Point) -> Point {
    [x * cos - y * sin, x * sin + y * cos]
}

impl Sheet {
    /// A place in the axes in which most letters stand upright.
    pub fn up(&self, p: Point) -> Point {
        turned(self.turn, p)
    }
}

/// The way in which most letters run, in degrees clockwise on the page.
pub fn way_of(ground: &Ground) -> f64 {
    let mut by: Vec<(f64, f64, f64)> = Vec::new();
    let mut all = 0.0;
    for t in &ground.texts {
        let way = (t.along[1].atan2(t.along[0]).to_degrees() * 10.0).round() / 10.0;
        let n = t.text.trim().chars().count() as f64;
        all += n;
        match by.iter_mut().find(|b| b.0 == way.round()) {
            Some(b) => (b.1, b.2) = (b.1 + n, b.2 + way * n),
            None => by.push((way.round(), n, way * n)),
        }
    }
    let best = by.into_iter().find(|b| b.1 > 0.5 * all);
    best.map_or(0.0, |b| b.2 / b.1)
}

pub fn scale_of(text: &str) -> Option<Said> {
    let up = upper(text);
    let said = |to| Said {
        of: 1.0,
        to,
        text: text.trim().into(),
        slash: false,
    };
    if ["FULL SIZE", "FULL SCALE"]
        .iter()
        .any(|w| has_phrase(&up, w))
    {
        return Some(said(1.0));
    }
    if ["HALF SIZE", "HALF SCALE"]
        .iter()
        .any(|w| has_phrase(&up, w))
    {
        return Some(said(2.0));
    }
    let number = |s: &mut Scan| {
        let whole = s.digits()?;
        let part = s.maybe(|s| s.any(".").and_then(|_| s.digits()));
        Some(part.map_or(whole.clone(), |p| format!("{whole}.{p}")))
    };
    let read = |rest: &str| {
        let mut s = Scan::new(rest);
        s.space();
        let _ = s.any(":=");
        s.space();
        let _ = s.any("(");
        let of = number(&mut s)?;
        s.space();
        let slash = s.any(":/")? == '/';
        s.space();
        let to = number(&mut s)?;
        let _ = s.any(")");
        let ends = s.peek().is_none_or(|c| " ,;".contains(c));
        let (n, m): (f64, f64) = (of.parse().ok()?, to.parse().ok()?);
        (ends && n > 0.0 && m > 0.0).then(|| Said {
            of: n,
            to: m,
            text: format!("{of}:{to}"),
            slash,
        })
    };
    let words = up.rmatch_indices("SCALE").map(|(i, w)| &up[i + w.len()..]);
    let named = words.filter_map(read).next();
    named
        .map(|s| Said { slash: false, ..s })
        .or_else(|| read(&up).filter(|_| up.starts_with(|c: char| c.is_ascii_digit() || c == '(')))
}

struct Parts {
    title: Vec<Area>,
    flats: Vec<Area>,
    tables: Vec<Area>,
    rim: Option<Area>,
    all: Area,
    size: [f64; 2],
}

impl Parts {
    /// A block with steps: what has no line of the block above it stands in the free corner beside it.
    fn in_title(&self, at: Point) -> bool {
        self.title.iter().any(|b| holds(*b, at, 1.0))
            && (self.flats.is_empty()
                || self
                    .flats
                    .iter()
                    .any(|f| f[0] - 1.0 < at[0] && f[2] + 1.0 > at[0] && f[1] < at[1] + 1.0))
    }

    fn at_edge(&self, at: Point) -> bool {
        match self.rim {
            Some(rim) => !holds(rim, at, -0.2),
            None => !holds(self.all, at, -0.035 * self.size[0].min(self.size[1])),
        }
    }
}

fn joined(list: &[Area]) -> Area {
    let ends = |b: &Area| [[b[0], b[1]], [b[2], b[3]]];
    box_of(&list.iter().flat_map(ends).collect::<Vec<_>>())
}

fn parts(runs: &[Run], ground: &Ground, turn: [f64; 2]) -> Parts {
    let up = |p: Point| turned(turn, p);
    let (w, h) = (ground.width, ground.height);
    let all = box_of(&[[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]].map(up));
    let size = [all[2] - all[0], all[3] - all[1]];
    let words: Vec<(&Run, Point, bool)> = runs
        .iter()
        .map(|r| (r, up(r.middle()), is_title(&r.text)))
        .collect();
    let lines: Vec<[Point; 2]> = ground.lines.iter().map(|l| l.ends.map(up)).collect();
    let rim = rim_of(&lines, all, size);
    // The pieces of the sheet's frame touch the title block, and would make one group of both.
    let rimmed = |[a, b]: &[Point; 2]| {
        [0, 1].into_iter().any(|i| {
            let edge = 0.06 * size[i];
            (a[i] - b[i]).abs() < 0.4 && (a[i] < all[i] + edge || a[i] > all[i + 2] - edge)
        })
    };
    let free: Vec<[Point; 2]> = lines.into_iter().filter(|l| !rimmed(l)).collect();
    let (mut title, mut tables, mut flats) = (Vec::new(), Vec::new(), Vec::new());
    for g in grids(&free, size) {
        let b = g.area;
        if (b[2] - b[0]) * (b[3] - b[1]) > 0.45 * size[0] * size[1] {
            continue;
        }
        let inside: Vec<_> = words.iter().filter(|x| holds(b, x.1, 1.0)).collect();
        if inside.iter().filter(|x| x.2).count() >= 2 {
            title.push(b);
            flats.extend(g.flats);
        } else if g.rows >= 4 && g.posts >= 3 && inside.len() >= 6 {
            tables.push(b);
        }
    }
    // What lies between a title block and the sheet's frame belongs to it.
    for b in &mut title {
        for i in 0..4 {
            if let Some(rim) = rim.filter(|rim| (b[i] - rim[i]).abs() < 0.07 * size[i % 2]) {
                b[i] = if i < 2 {
                    b[i].min(rim[i])
                } else {
                    b[i].max(rim[i])
                };
            }
        }
    }
    // A title block can be made of pieces that do not touch.
    let is_low = |b: &&Area| b[3] > all[1] + 0.72 * size[1];
    let low: Vec<Area> = title.iter().filter(is_low).copied().collect();
    if low.len() > 1 {
        title.push(joined(&low));
    }
    if title.is_empty() {
        // No lines around it: the words themselves, when enough of them stand together in a lower corner.
        let near = words
            .iter()
            .filter(|x| x.2 && x.1[1] > all[1] + 0.7 * size[1]);
        let near: Vec<&Run> = near.map(|x| x.0).collect();
        if near.len() >= 3 {
            let corners: Vec<Point> = near.iter().flat_map(|r| r.corners(0.0).map(up)).collect();
            title.push(grown(box_of(&corners), 6.0));
        }
    }
    Parts {
        title,
        flats,
        tables,
        rim,
        all,
        size,
    }
}

/// Is the frame around this run surely one of a tolerance: no words in the first cell, and a number in the second one?
fn is_tolerance(r: &Run, runs: &[Run]) -> bool {
    let Some(f) = r.frame.as_ref().filter(|f| f.cells() > 1) else {
        return false;
    };
    let said = |i: usize| -> String {
        let own = runs.iter().filter(|o| {
            let [u, v] = r.local(o.middle());
            o.same_way(r) && u > f.posts[i] && u < f.posts[i + 1] && v > f.low && v < f.high
        });
        own.map(|o| o.text.as_str()).collect()
    };
    let number = said(1);
    let number = number.trim_start_matches(['S', 'Ø', ' ', '.', ',']);
    number.starts_with(|c: char| c.is_ascii_digit())
        && !said(0).contains(|c: char| c.is_ascii_alphanumeric())
}

fn is_label(text: &str) -> bool {
    let inner = text.trim_start_matches('(').trim_end_matches(')');
    let inner = inner.trim_start_matches('-').trim_end_matches('-');
    (1..=2).contains(&inner.len()) && inner.bytes().all(|c| c.is_ascii_uppercase())
}

/// NOTES: and "1. DEBURR ALL EDGES", but not 4 HOLES.
fn is_note(up: &str) -> bool {
    let mut s = Scan::new(up);
    let numbered =
        s.digits().is_some_and(|n| n.len() < 3) && s.any(".)").is_some() && s.any(" ").is_some();
    let mut letters = 0;
    let word = up.chars().any(|c| {
        letters = if c.is_ascii_uppercase() {
            letters + 1
        } else {
            0
        };
        letters == 3
    });
    let counted = ["HOLES", "PLACES", "PLCS"].iter().any(|w| up.contains(w));
    (numbered || up.starts_with("NOTE")) && word && !counted
}

fn why(
    ground: &Ground,
    runs: &[Run],
    i: usize,
    parts: &Parts,
    at: Point,
    scale: bool,
) -> Option<Why> {
    let r = &runs[i];
    let digits = |more: &str| {
        r.text
            .chars()
            .all(|c| c.is_ascii_digit() || more.contains(c))
    };
    let short = !r.text.is_empty() && r.text.len() <= 3 && digits("");
    Some(if parts.in_title(at) {
        Why::Title
    } else if parts.tables.iter().any(|b| holds(*b, at, 1.0)) {
        // A row that is clearly a tolerance frame stays one (#111).
        if is_tolerance(r, runs) {
            Why::Frame
        } else {
            Why::Table
        }
    } else if parts.at_edge(at) {
        Why::Zone
    } else if r.frame.as_ref().is_some_and(|f| f.cells() > 1) {
        Why::Frame
    } else if scale {
        Why::Scale
    } else if is_label(&r.text) || (short && in_circle(ground, r)) {
        Why::Letter
    } else if short && in_hexagon(ground, r) {
        Why::Flag
    } else if r.text.len() <= 4 && digits(".") && (at_check(ground, r) || at_surface(ground, r)) {
        Why::Finish
    } else if is_note(&upper(&r.text)) || r.size < 1.0 {
        Why::Note
    } else {
        return None;
    })
}

pub fn sheet_of(ground: &Ground, runs: &[Run]) -> Sheet {
    let way = -way_of(ground).to_radians();
    let turn = [way.cos(), way.sin()];
    let parts = parts(runs, ground, turn);
    let stacked = stacked_scale(ground, runs);
    let mut found: Vec<(Said, Point, bool, bool)> = Vec::new();
    let mut others = Vec::new();
    for (i, r) in runs.iter().enumerate() {
        let at = turned(turn, r.middle());
        let in_title = parts.in_title(at);
        let up = upper(&r.text);
        let label = up.contains("SCALE") || up.contains("SIZE");
        let said = scale_of(&r.text);
        let is_scale = stacked.contains(&i) || (said.is_some() && label);
        found.extend(
            said.filter(|_| in_title || label)
                .map(|s| (s, at, in_title, label)),
        );
        others.push(why(ground, runs, i, &parts, at, is_scale));
    }
    let sheet = Sheet {
        others,
        tables: parts.tables,
        rim: parts.rim,
        scale: None,
        unsure: Vec::new(),
        turn,
    };
    // A pair with a slash that is the number of the sheet, 1/2 in the cell SHEET, is no scale.
    let far = parts.size[0] + parts.size[1];
    let is_page =
        |s: &Said, at| s.slash && super::phrases::sheet_number(ground, runs, &sheet, at, far);
    let block: Vec<_> = found
        .iter()
        .filter(|(s, at, title, label)| *title && (*label || !is_page(s, *at)))
        .collect();
    let said = |list: Vec<&(Said, Point, bool, bool)>| -> Vec<Said> {
        list.into_iter().map(|f| f.0.clone()).collect()
    };
    let in_block = said(block.iter().copied().filter(|f| f.3).collect());
    let block = said(block);
    let named = said(found.iter().filter(|f| f.3).collect());
    let one = |list: &[Said]| {
        let first = list.first()?;
        let same = |s: &Said| (s.of / s.to - first.of / first.to).abs() < 1e-9;
        list.iter().all(same).then(|| first.clone())
    };
    let scale = one(&in_block)
        .or_else(|| one(&block))
        .or_else(|| one(&named).filter(|_| block.is_empty()));
    let asked = [in_block, block, named].into_iter().find(|l| !l.is_empty());
    let mut unsure: Vec<String> = Vec::new();
    for s in asked.filter(|_| scale.is_none()).unwrap_or_default() {
        if !unsure.contains(&s.text) {
            unsure.push(s.text);
        }
    }
    Sheet {
        scale,
        unsure,
        ..sheet
    }
}
