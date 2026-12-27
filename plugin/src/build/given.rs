//! What the planner starts from: the lines of the page by their kind, and the sizes that a part may be built from.
//! Provenance: original code; the fields are those of docs/format.md.

use super::page::{Arc, Group, P};
use super::{Depth, Given, Res, stop};
use crate::file::{About, Dash, Dimension, Drawing, File, Kind, Unit};
use crate::measure::tidy;

/// The number of a note about a depth, as it stands there: `x 9 DEEP`, `↧ 9`, `DEPTH 9 mm`. None when it says
/// more than one number or another word: then nobody knows what is meant.
pub fn deep(text: &str) -> Option<String> {
    let text = text.to_uppercase().replace(['↧', '⌴'], " DEEP ");
    let mut number = None;
    for word in text.split_whitespace() {
        let bare = word.trim_end_matches(['.', ',', ';']);
        if matches!(
            bare,
            "X" | "×" | "DEEP" | "DP" | "DEPTH" | "MM" | "IN" | "\""
        ) {
            continue;
        }
        let digits = bare.trim_end_matches("MM").trim_end_matches('"');
        if number.is_some() || !crate::number::is_plain(digits) || digits.contains('/') {
            return None;
        }
        number = Some(digits.to_string());
    }
    number
}

/// The depth that a note gives a hole, in the unit of the drawing.
pub fn depth_of(d: &Dimension) -> Option<(String, f64)> {
    d.belongs_to.as_ref()?;
    let text = deep(d.text.as_deref()?)?;
    let value = text.replace(',', ".").parse().ok()?;
    (value >= crate::number::LEAST).then_some((text, value))
}

/// Turns places of the page as the person turned the drawing.
pub struct Turn {
    pub cos: f64,
    pub sin: f64,
    pub by: f64,
}

impl Turn {
    pub fn new(degrees: f64) -> Res<Self> {
        let quarter = (degrees / 90.0).round() * 90.0;
        if (degrees - quarter).abs() > 0.05 {
            let about = format!("it is turned by {} degrees", tidy(degrees, 2));
            return Err(stop("a drawing that does not lie straight", &about));
        }
        let by = quarter.to_radians();
        let (sin, cos) = (by.sin().round(), by.cos().round());
        Ok(Turn { cos, sin, by })
    }

    pub fn at(&self, p: P) -> P {
        [
            p[0] * self.cos - p[1] * self.sin,
            p[0] * self.sin + p[1] * self.cos,
        ]
    }
}

/// The lines of the page as it is turned. Lines of one kind are one group, however the file has them: what the
/// outlines are is found by their kind, and nothing of that kind may get lost.
pub fn groups(drawing: &Drawing, turn: &Turn) -> Vec<Group> {
    let mut out: Vec<Group> = Vec::new();
    for l in drawing.lines.iter().flatten() {
        let (dash, chain) = (l.dash != Dash::None, l.dash == Dash::Chain);
        let same = |g: &Group| (g.width, g.dash, g.chain) == (l.width, dash, chain);
        let i = out.iter().position(same).unwrap_or_else(|| {
            out.push(Group {
                width: l.width,
                dash,
                chain,
                lines: Vec::new(),
                arcs: Vec::new(),
            });
            out.len() - 1
        });
        let group = &mut out[i];
        let line = |&[x, y, u, v]: &[f64; 4]| (turn.at([x, y]), turn.at([u, v]));
        group.lines.extend(l.lines.iter().map(line));
        for &[x, y, radius, from, sweep] in &l.arcs {
            group.arcs.push(Arc {
                centre: turn.at([x, y]),
                radius,
                from: from + turn.by,
                sweep,
                id: group.arcs.len(),
            });
        }
    }
    out
}

/// The sizes that the builder may use: all of them are confirmed, have a number and a place.
pub fn given(file: &File, turn: &Turn) -> Res<Vec<Given>> {
    let factor = file.drawing.unit.unwrap_or(Unit::Mm).factor();
    let mut out: Vec<Given> = Vec::new();
    let whose = |d: &Dimension| {
        let id = d.belongs_to.as_deref();
        file.dimensions
            .iter()
            .position(|h| Some(h.id.as_str()) == id)
    };
    for (size, d) in file.dimensions.iter().enumerate() {
        let name = format!("{{{size}}}");
        let refuse = |rule: &str| Err(stop(rule, &name));
        if d.kind == Kind::Note {
            // A depth that can be read is a size; what cannot be read is one that nobody knows.
            if d.about == Some(About::Depth) {
                match (d.confirmed, depth_of(d)) {
                    (false, _) => return refuse("a size that nobody has confirmed"),
                    (_, None) if d.belongs_to.is_some() => {
                        return refuse("a depth that is no plain number");
                    }
                    (_, None) => return refuse("a depth that belongs to no hole"),
                    _ => {}
                }
            }
            continue;
        }
        let Some(value) = d.value else {
            return refuse("a size without a number");
        };
        if !d.confirmed {
            return refuse("a size that nobody has confirmed");
        }
        if d.points.is_empty() {
            return refuse("a size without a place on the drawing");
        }
        if d.kind == Kind::Angle {
            return refuse("an angle");
        }
        let mut depths = (0..file.dimensions.len())
            .filter(|i| whose(&file.dimensions[*i]) == Some(size))
            .filter_map(|i| Some((i, depth_of(&file.dimensions[i])?.1 * factor)));
        let depth = depths.next().map(|(size, value)| Depth { size, value });
        if depths.next().is_some() {
            return refuse("two depths for one hole");
        }
        let words = d.words.as_deref().map(str::trim);
        out.push(Given {
            size,
            kind: d.kind,
            value: value * factor,
            words: words.filter(|w| !w.is_empty()).map(String::from),
            count: d.count as u32,
            points: d.points.iter().map(|p| turn.at(*p)).collect(),
            depth,
        });
    }
    Ok(out)
}
