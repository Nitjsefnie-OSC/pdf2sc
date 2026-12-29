//! A table of holes (#201): each row has a name, X, Y and a diameter, counted from a mark that says (0,0). Its numbers are taken off
//! the sheet before the sizes are read, and come back as sizes at the circles that they fit. What fits none is named.
//! Provenance: original code; plane geometry. The rules are docs/decisions/201-hole-table.md.

use super::geometry::round;
use super::letters::{tidy, upper};
use super::read::read_page;
use super::{Kind, Size, Sizes, Unit};
use crate::shapes::{Arc, Point, distance};
use crate::{Page, Refusal, Text};
use std::collections::HashSet;

/// Points: so far a circle may lie from its place, and a share of the way from the origin.
const SLIP: f64 = 0.6;
const SHARE: f64 = 0.001;
/// Points: by so much its radius may differ.
const ROUND: f64 = 0.4;
/// Of the 6.28 of a full circle.
const WHOLE: f64 = 6.2;
const ACROSS: [&str; 7] = ["Ø", "DIA", "DIA.", "DIAM", "DIAMETER", "SIZE", "HOLE SIZE"];
/// Over a column that says more of a hole than this file reads.
const MORE: [&str; 8] = ["DEPTH", "DEEP", "THREAD", "TAP", "QTY", "深", "螺", "TIEFE"];

/// What a table of holes was taken for.
#[derive(Clone, Debug, PartialEq)]
pub struct Holes {
    /// The circle that marks the origin, and its radius. It is no hole.
    pub origin: Point,
    pub radius: f64,
    /// What stands at it.
    pub said: String,
    /// The rows that fit no circle, as they stand there.
    pub off: Vec<String>,
}

struct Row {
    name: String,
    /// X, Y and the diameter as they are written.
    said: [String; 3],
    value: [f64; 3],
    at: Point,
}

struct Table {
    rows: Vec<Row>,
    /// The texts of the page that are explained by it.
    texts: HashSet<usize>,
    holes: Holes,
}

fn number(text: &str) -> Option<f64> {
    let text = tidy(text).replace(',', ".");
    let bare = text.strip_prefix(['+', '-']).unwrap_or(&text);
    let plain = bare.starts_with(|c: char| c.is_ascii_digit() || c == '.')
        && bare.chars().all(|c| c.is_ascii_digit() || c == '.');
    text.parse().ok().filter(|_| plain)
}

fn across(text: &str) -> Option<f64> {
    let text = tidy(text);
    number(text.strip_prefix('Ø').unwrap_or(&text).trim()).filter(|d| *d > 0.0)
}

fn is_name(text: &str) -> bool {
    let long = text.chars().count();
    (1..=4).contains(&long) && text.chars().all(|c| c.is_ascii_alphanumeric())
}

fn is_level(t: &Text) -> bool {
    t.along[0] > 0.999
}

fn beside(a: &Text, b: &Text) -> bool {
    (a.at[1] - b.at[1]).abs() < 0.3 * a.height.max(b.height)
}

/// Whether a cell stands below this head: at its left end, its right end or its middle.
fn below(t: &Text, head: &Text) -> bool {
    let [a, b] = [t, head].map(|t| [t.at[0], t.at[0] + t.width / 2.0, t.at[0] + t.width]);
    (0..3).any(|i| (a[i] - b[i]).abs() < t.height)
}

fn whole(page: &Page) -> impl Iterator<Item = &Arc> {
    let all = page.arcs.iter().filter(|(_, pen)| pen.dash == "none");
    all.map(|a| &a.0).filter(|a| a.sweep > WHOLE)
}

/// The one small circle at the one text that says (0,0).
fn origin_of(page: &Page) -> Option<(usize, Holes)> {
    let is = |t: &str| {
        let t: String = tidy(t).chars().filter(|c| *c != ' ').collect();
        let own = t.trim_start_matches(|c: char| c.is_ascii_alphabetic());
        matches!(own, "(0,0)" | "(0;0)" | "(0.0,0.0)") && t.len() - own.len() <= 6
    };
    let mut all = page.texts.iter().enumerate().filter(|t| is(&t.1.text));
    let (i, t) = all.next().filter(|_| all.next().is_none())?;
    let near = |c: &&Arc| {
        let x = c.centre[0].clamp(t.at[0], t.at[0] + t.width);
        let y = c.centre[1].clamp(t.at[1] - t.height, t.at[1]);
        c.radius < t.height && distance([x, y], c.centre) < 2.0 * t.height
    };
    let mut marks = whole(page).filter(near);
    let c = marks.next()?;
    marks.all(|o| distance(o.centre, c.centre) < 0.1).then(|| {
        let holes = Holes {
            origin: c.centre,
            radius: c.radius,
            said: tidy(&t.text),
            off: Vec::new(),
        };
        (i, holes)
    })
}

/// The one table of the page whose rows can all be read. One that is read only in part is none.
fn table_of(page: &Page) -> Option<Table> {
    let level = || {
        let all = page.texts.iter().enumerate();
        all.filter(|(_, t)| is_level(t) && !t.unsure)
    };
    let says = |t: &Text, word: &str| upper(&tidy(&t.text)) == word;
    let mut heads = level().filter(|(_, t)| says(t, "X")).filter_map(|x| {
        let right = || level().filter(|(_, t)| beside(t, x.1) && t.at[0] > x.1.at[0]);
        let y = right().find(|(_, t)| says(t, "Y"))?;
        let size = right().find(|(_, t)| ACROSS.iter().any(|w| says(t, w)))?;
        Some([x, y, size])
    });
    let heads = heads.next().filter(|_| heads.next().is_none())?;
    let [x, ..] = heads.map(|h| h.1);
    let mut texts: HashSet<usize> = heads.iter().map(|h| h.0).collect();
    let mut column: Vec<_> = level()
        .filter(|(_, t)| below(t, x) && t.at[1] > x.at[1] + 0.5 * x.height)
        .collect();
    column.sort_by(|a, b| a.1.at[1].total_cmp(&b.1.at[1]));
    let (mut rows, mut last, mut step) = (Vec::new(), x.at[1], 4.0 * x.height);
    let mut left = f64::INFINITY;
    for (_, first) in column {
        let far = first.at[1] - last;
        let on_row = || level().filter(|(_, t)| beside(t, first));
        let cells = heads.map(|h| on_row().find(|(_, t)| below(t, h.1)));
        if far > 1.6 * step || cells[1].is_none() && cells[2].is_none() {
            break;
        }
        let [Some(a), Some(b), Some(c)] = cells else {
            return None;
        };
        // The nearest one to the left.
        let name = on_row().filter(|(_, t)| t.at[0] + t.width < a.1.at[0]);
        let name = name.max_by(|a, b| a.1.at[0].total_cmp(&b.1.at[0]))?;
        let own = tidy(&name.1.text);
        if !is_name(&own) {
            return None;
        }
        left = left.min(name.1.at[0]);
        texts.extend([name.0, a.0, b.0, c.0]);
        rows.push(Row {
            name: own,
            value: [number(&a.1.text)?, number(&b.1.text)?, across(&c.1.text)?],
            said: [a, b, c].map(|t| tidy(&t.1.text)),
            at: a.1.at,
        });
        step = if rows.len() > 1 { far } else { step };
        last = first.at[1];
    }
    let inside = |t: &Text| t.at[1] < last + 0.5 * t.height && t.at[1] > x.at[1] - 0.5 * t.height;
    let more = level().filter(|(i, t)| !texts.contains(i) && inside(t) && t.at[0] > left - 1.0);
    let says_more = |t: &Text| {
        let up = upper(&tidy(&t.text));
        let in_table = heads.iter().any(|h| below(t, h.1));
        let head = beside(t, x) && MORE.iter().any(|w| up.contains(w));
        // A column without a name of its own can be a depth.
        in_table || head || across(&up).is_some()
    };
    let mut names: Vec<&String> = rows.iter().map(|r| &r.name).collect();
    names.sort_unstable();
    names.dedup();
    if rows.len() < 2 || names.len() < rows.len() || more.map(|t| t.1).any(says_more) {
        return None;
    }
    let (at, holes) = origin_of(page)?;
    texts.insert(at);
    Some(Table { rows, texts, holes })
}

impl Row {
    fn size(&self, kind: Kind, text: &str, value: f64, points: Vec<Point>) -> Size {
        let at = round(self.at);
        Size {
            kind,
            text: text.into(),
            value: Some(value),
            tolerance: None,
            count: 1,
            counted: true,
            others: Vec::new(),
            words: Vec::new(),
            points: points.into_iter().map(round).collect(),
            fits: Some(true),
            reference: false,
            basic: false,
            doubts: Vec::new(),
            told: vec![format!("From the row {} of the table of holes.", self.name)],
            alike: Vec::new(),
            corners: [at; 4],
            at,
        }
    }
}

impl Table {
    /// Puts the rows to the sizes. False when no length says the scale: then nothing is known about the circles.
    fn put(mut self, page: &Page, all: &mut Sizes) -> bool {
        let lengths = all
            .sizes
            .iter()
            .filter(|s| s.kind == Kind::Length && s.sure());
        let long = lengths.filter_map(|s| Some((distance(s.points[0], s.points[1]), s.value?)));
        let Some((points, value)) = long.max_by(|a, b| a.0.total_cmp(&b.0)) else {
            return false;
        };
        let (by, origin) = (value / points, self.holes.origin);
        let mut taken: Vec<Point> = Vec::new();
        let mut placed: [Vec<(f64, usize)>; 2] = Default::default();
        for row in &self.rows {
            let [x, y, across] = row.value;
            let at = [origin[0] + x / by, origin[1] - y / by];
            let slip = SLIP + SHARE * distance(origin, at);
            let fits = |c: &&Arc| {
                distance(c.centre, at) < slip
                    && (c.radius - across / by / 2.0).abs() < ROUND
                    && taken.iter().all(|t| distance(*t, c.centre) > slip)
            };
            let Some(c) = whole(page).find(fits) else {
                let [x, y, across] = &row.said;
                let across = across.trim_start_matches('Ø');
                let row = format!("{}: X {x}, Y {y}, Ø{across}", row.name);
                self.holes.off.push(row);
                continue;
            };
            taken.push(c.centre);
            let on = |turn: f64| {
                let (sin, cos) = (turn * std::f64::consts::TAU).sin_cos();
                [c.centre[0] + c.radius * cos, c.centre[1] + c.radius * sin]
            };
            let said = format!("Ø{}", row.said[2].trim_start_matches('Ø').trim());
            let marks = [0.1, 0.45, 0.8].map(on).to_vec();
            all.sizes
                .push(row.size(Kind::Diameter, &said, across, marks));
            for (k, name) in ["X", "Y"].into_iter().enumerate() {
                let v = row.value[k];
                // Holes in one line share the length to it.
                if let Some((_, i)) = placed[k].iter().find(|p| p.0 == v) {
                    all.sizes[*i].told[0] += &format!(", {}", row.name);
                } else if v != 0.0 {
                    let mut from = c.centre;
                    from[k] = origin[k];
                    let said = row.said[k].trim_start_matches(['+', '-']);
                    let mut size = row.size(Kind::Length, said, v.abs(), vec![from, c.centre]);
                    size.told = vec![format!("From the table of holes: {name} of {}", row.name)];
                    placed[k].push((v, all.sizes.len()));
                    all.sizes.push(size);
                }
            }
        }
        // A hole at the origin itself is a hole.
        if taken.iter().any(|t| distance(*t, origin) < SLIP) {
            self.holes.radius = 0.0;
        }
        all.holes = Some(self.holes);
        true
    }

    /// The names of the holes stand beside them in the view too.
    fn labels(&mut self, page: &Page) {
        let is = |t: &Text| {
            let own = tidy(&t.text);
            let at = [t.at[0] + t.width / 2.0, t.at[1] - t.height / 2.0];
            let near = |c: &Arc| distance(c.centre, at) < c.radius + 3.0 * t.height;
            self.rows.iter().any(|r| r.name == own) && whole(page).any(near)
        };
        let all = page.texts.iter().enumerate().filter(|(_, t)| is(t));
        let all: Vec<usize> = all.map(|(i, _)| i).collect();
        self.texts.extend(all);
    }
}

/// The sizes of the page, those of a table of holes among them. `chosen`: the unit that a person chose.
pub fn read(page: &Page, chosen: Option<Unit>) -> Result<Sizes, Refusal> {
    if let Some(mut table) = table_of(page) {
        table.labels(page);
        let mut all = read_page(page, chosen, &table.texts)?;
        if table.put(page, &mut all) {
            return Ok(all);
        }
    }
    read_page(page, chosen, &HashSet::new())
}
