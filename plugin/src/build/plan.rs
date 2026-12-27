//! The plan of a part: what will be built and what not, in plain words, and the steps. Made when the file is
//! opened, so that the person reads it before anything is built.
//! Provenance: original code.

use super::num::{named, sizes_in};
use super::page::{Arc, Group, P, views_of};
use super::prism::prism;
use super::sheet::Sheet;
use super::steps::Step;
use super::turned::{hatched, turned, turned_view, without_marks};
use super::{Depth, Given, Res, Stop, stop};
use crate::file::{About, Dash, Dimension, Drawing, File, Kind, Projection, Unit};
use crate::measure::tidy;
use crate::short;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Serialize, Deserialize)]
pub struct Plan {
    pub kind: String,
    pub will: Vec<String>,
    pub not: Vec<String>,
    pub steps: Vec<Step>,
    /// The sizes of the drawing that the builder went by.
    pub sizes: Vec<usize>,
    pub sheet: Sheet,
    #[serde(skip)]
    pub roles: BTreeMap<usize, String>,
}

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

/// What the page measures as so many mm of the part, for one point of the page.
fn scale(drawing: &Drawing) -> Option<f64> {
    let (scale, unit) = (drawing.scale.as_ref()?, drawing.unit?);
    let long = super::page::dist(scale.from, scale.to);
    (long > 0.0).then(|| scale.distance * unit.factor() / long)
}

/// `<12.5>` in the text of a stop becomes what it is on the part.
fn on_part(why: Stop, drawing: &Drawing) -> Stop {
    let mut out = String::new();
    for (i, part) in why.about.split('<').enumerate() {
        let number = part
            .split_once('>')
            .and_then(|(n, rest)| Some((n.parse::<f64>().ok()?, rest)));
        out += &match (i, number, scale(drawing)) {
            (0, ..) | (_, None, _) => part.to_string(),
            (_, Some((n, rest)), Some(by)) if drawing.unit == Some(Unit::Inch) => {
                format!("about {} in{rest}", tidy(n * by / Unit::Inch.factor(), 2))
            }
            (_, Some((n, rest)), Some(by)) => format!("about {} mm{rest}", tidy(n * by, 1)),
            (_, Some((n, rest)), None) => format!("{} points of the page{rest}", tidy(n, 0)),
        };
    }
    Stop { about: out, ..why }
}

/// Turns places of the page as the person turned the drawing.
struct Turn {
    cos: f64,
    sin: f64,
    by: f64,
}

impl Turn {
    fn new(degrees: f64) -> Res<Self> {
        let quarter = (degrees / 90.0).round() * 90.0;
        if (degrees - quarter).abs() > 0.05 {
            let about = format!("it is turned by {} degrees", tidy(degrees, 2));
            return Err(stop("a drawing that does not lie straight", &about));
        }
        let by = quarter.to_radians();
        let (sin, cos) = (by.sin().round(), by.cos().round());
        Ok(Turn { cos, sin, by })
    }

    fn at(&self, p: P) -> P {
        [
            p[0] * self.cos - p[1] * self.sin,
            p[0] * self.sin + p[1] * self.cos,
        ]
    }
}

fn groups(drawing: &Drawing, turn: &Turn) -> Vec<Group> {
    let lines = drawing.lines.iter().flatten();
    lines
        .map(|l| Group {
            width: l.width,
            dash: l.dash != Dash::None,
            chain: l.dash == Dash::Chain,
            lines: l
                .lines
                .iter()
                .map(|&[x, y, u, v]| (turn.at([x, y]), turn.at([u, v])))
                .collect(),
            arcs: l
                .arcs
                .iter()
                .enumerate()
                .map(|(id, &[x, y, radius, from, sweep])| Arc {
                    centre: turn.at([x, y]),
                    radius,
                    from: from + turn.by,
                    sweep,
                    id,
                })
                .collect(),
        })
        .collect()
}

/// The sizes that the builder may use: all of them are confirmed, have a number and a place.
fn given(file: &File, turn: &Turn) -> Res<Vec<Given>> {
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

/// What stands in the file and is not built.
fn left_out(file: &File, sizes: &[Given], steps: &[Step]) -> Vec<String> {
    let mut out = Vec::new();
    for d in &file.dimensions {
        let text = short(d.text.as_deref().unwrap_or(""), 60);
        if d.kind == Kind::Note && d.about != Some(About::Depth) {
            out.push(format!("the note \"{text}\""));
        }
    }
    for s in sizes {
        let known = |w: &&String| !matches!(w.as_str(), "THRU" | "THRU ALL" | "for reference");
        if let Some(words) = s.words.as_ref().filter(known) {
            out.push(format!("\"{}\" beside {}", short(words, 60), s.name()));
        }
    }
    if file.dimensions.iter().any(|d| d.tolerance.is_some()) {
        out.push("the tolerances (the part gets the numbers themselves)".into());
    }
    let used: BTreeSet<usize> = steps
        .iter()
        .flat_map(|s| sizes_in(&s.1.to_string()).collect::<Vec<_>>())
        .collect();
    let all = sizes
        .iter()
        .flat_map(|s| [Some(s.size), s.depth.as_ref().map(|d| d.size)]);
    let idle: Vec<String> = all
        .flatten()
        .filter(|i| !used.contains(i))
        .map(|i| format!("{{{i}}}"))
        .collect();
    if !idle.is_empty() {
        out.push(format!(
            "a change of {}: that follows from the other sizes, and the part does not go by it",
            idle.join(", ")
        ));
    }
    out
}

/// `first`: in first-angle projection.
fn drawn(file: &File, first: bool) -> Res<Plan> {
    let d = &file.drawing;
    if d.lines.is_none() {
        return Err(stop("no lines of the drawing in the file", ""));
    }
    let turn = Turn::new(d.turn)?;
    let sizes = given(file, &turn)?;
    let groups = groups(d, &turn);
    let wide = if turn.sin == 0.0 {
        d.page.width
    } else {
        d.page.height
    };
    let mut views: Vec<_> = views_of(&groups, &sizes, wide)?
        .into_iter()
        .map(without_marks)
        .collect();
    let side = turned_view(&views);
    let draft = match side {
        Some(i) => {
            if let Some(s) = sizes.iter().find(|s| s.kind == Kind::Radius) {
                return Err(stop("a radius on a turned part", &s.name()));
            }
            turned(&groups, &views[i], &sizes, views.len() == 1)?
        }
        None => prism(&mut views, &sizes, first)?,
    };
    let cut = side.is_some_and(|i| hatched(&groups, &views[i]));
    Ok(Plan {
        not: left_out(file, &sizes, &draft.steps),
        sheet: Sheet::new(&groups, views, &sizes, side, cut, first),
        kind: draft.kind.into(),
        will: draft.will,
        roles: draft.roles,
        steps: draft.steps,
        sizes: sizes
            .iter()
            .flat_map(|s| [Some(s.size), s.depth.as_ref().map(|d| d.size)])
            .flatten()
            .collect(),
    })
}

/// The plan of the part, or why there is none.
pub fn plan(file: &File) -> Res<Plan> {
    let ways = || [false, true].map(|first| drawn(file, first));
    let out = match *file.drawing.projection {
        Some(p) => drawn(file, p == Projection::First),
        // Only when the answer makes a difference has somebody to give it.
        None => match ways() {
            [Ok(one), Ok(other)] if one.same(&other) => Ok(one),
            [Err(one), Err(other)] if one == other => Err(one),
            _ => Err(stop("the sheet does not name its projection", "")),
        },
    };
    out.map_err(|why| on_part(why, &file.drawing))
}

/// What the person can do about it, by the rule.
fn advice(rule: &str) -> &'static str {
    match rule {
        "no lines of the drawing in the file" => {
            "Open your work on the web page again, let it write the lines of the drawing into the file (step 3), and save it. A scan or a photo has no such lines."
        }
        "the sheet does not name its projection" => {
            "Say on the web page, in step 1, where the view from above stands. The other way round it is another part."
        }
        "a size that nobody has confirmed" => "Confirm it on the web page, or delete it there.",
        "a size without a number" => "Add the number on the web page.",
        "a size without a place on the drawing" => {
            "The builder cannot know where it belongs. Mark it on the drawing, on the web page."
        }
        "only one view" => {
            "How thick is it? Only a turned part can be built from one view; any other needs a second one with its size."
        }
        "views that do not line up with one front view" => {
            "The builder takes one part on one sheet, without details in another scale."
        }
        "an angle" => "The builder goes by lengths and rounds only.",
        "a circle that is neither THRU nor has a depth" => {
            "How deep is it? Say it on the web page: type THRU as what stands beside its number, or mark a note about its depth."
        }
        "a depth that belongs to no hole" => {
            "Open the note on the web page and say which hole is so deep."
        }
        "a drawing that does not lie straight" => "Turn it by whole quarters on the web page.",
        rule if rule.contains("without a size") => {
            "Mark this size on the web page. When it is not on the drawing, somebody has to say it."
        }
        rule if rule.contains("add up") => "Look at these numbers on the drawing again.",
        _ => "",
    }
}

/// The reason in words. `name`: how a size is called.
pub fn why(stop: &Stop, name: &dyn Fn(usize) -> String) -> String {
    let about = if stop.about.is_empty() {
        String::new()
    } else {
        format!(" ({})", named(&stop.about, name))
    };
    format!(
        "The part cannot be built: {}{about}. {}",
        stop.rule,
        advice(&stop.rule)
    )
    .trim_end()
    .into()
}

impl Plan {
    fn same(&self, other: &Plan) -> bool {
        let text = |p: &Plan| serde_json::to_string(p).ok();
        text(self).is_some() && text(self) == text(other)
    }

    /// What will be built and what not. `name`: how a size is called.
    pub fn told(&self, name: &dyn Fn(usize) -> String) -> [String; 2] {
        let list = |all: &[String]| named(&all.join("; "), name);
        let not = if self.not.is_empty() {
            String::new()
        } else {
            format!("Not built: {}.", list(&self.not))
        };
        [format!("Will be built: {}.", list(&self.will)), not]
    }

    /// The sizes that a step needs.
    pub fn needs(args: &Value) -> BTreeSet<usize> {
        sizes_in(&args.to_string()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::deep;

    #[test]
    fn a_depth_is_one_plain_number_and_nothing_else() {
        for (text, number) in [
            ("x 9 DEEP", Some("9")),
            ("↧ 12.5", Some("12.5")),
            ("DEPTH 9 mm", Some("9")),
            ("X .50 DP.", Some(".50")),
            ("9 MIN DEEP", None),
            ("9 DEEP 12 DRILL", None),
            ("DEEP", None),
            ("1/2 DEEP", None),
        ] {
            assert_eq!(deep(text).as_deref(), number, "{text}");
        }
    }
}
