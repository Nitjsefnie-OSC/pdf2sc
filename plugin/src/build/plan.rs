//! The plan of a part: what will be built and what not, in plain words, and the steps. Made when the file is
//! opened, so that the person reads it before anything is built.
//! Provenance: original code.

use super::given::{Turn, given, groups};
use super::num::{named, sizes_in};
use super::over::passed_over;
use super::page::views_of;
use super::prism::prism;
use super::sheet::Sheet;
use super::steps::Step;
use super::turned::{hatched, turned, turned_view, without_marks};
use super::{Given, Res, Stop, stop};
use crate::file::{About, Drawing, File, Kind, Projection, Unit};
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
    /// The lines that are passed over, though they could be edges.
    pub over: Vec<String>,
    pub steps: Vec<Step>,
    /// The sizes of the drawing that the builder went by.
    pub sizes: Vec<usize>,
    /// Those whose tolerance goes onto a dimension of a sketch. All others have theirs in the comment only.
    pub tolerated: Vec<usize>,
    pub sheet: Sheet,
    #[serde(skip)]
    pub roles: BTreeMap<usize, String>,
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
        if let Some(words) = &s.other {
            out.push(format!("\"{}\" beside {}", short(words, 60), s.name()));
        }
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

/// With more steps than this the part is built with fewer of the dimensions that only carry a tolerance: one click has
/// room for only so many calls, and the part comes first.
const MANY: usize = 200;

/// Which tolerances go onto dimensions. Fewer make a shorter plan; the others stay in the comments.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Which {
    All,
    /// Not the general one.
    Own,
    None,
}

/// `first`: in first-angle projection.
fn drawn(file: &File, first: bool, which: Which) -> Res<Plan> {
    let plan = with(file, first, which)?;
    if plan.steps.len() <= MANY || plan.tolerated.is_empty() {
        return Ok(plan);
    }
    match which {
        Which::All => drawn(file, first, Which::Own),
        _ => with(file, first, Which::None),
    }
}

fn with(file: &File, first: bool, which: Which) -> Res<Plan> {
    let d = &file.drawing;
    if d.lines.is_none() {
        return Err(stop("no lines of the drawing in the file", ""));
    }
    let turn = Turn::new(d.turn)?;
    let mut sizes = given(file, &turn)?;
    for s in &mut sizes {
        if which == Which::None || (which == Which::Own && s.general) {
            s.own = None;
        }
    }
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
    let over = passed_over(&groups, &sizes, &views, side.filter(|_| cut))?;
    Ok(Plan {
        not: left_out(file, &sizes, &draft.steps),
        over,
        sheet: Sheet::new(&groups, views, &sizes, side, cut, first),
        kind: draft.kind.into(),
        will: draft.will,
        roles: draft.roles,
        tolerated: draft.tolerated,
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
    plan_with(file, Which::All)
}

pub fn plan_with(file: &File, which: Which) -> Res<Plan> {
    let ways = || [false, true].map(|first| drawn(file, first, which));
    let out = match *file.drawing.projection {
        Some(p) => drawn(file, p == Projection::First, which),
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
        "a word beside a hole that the builder does not know" => {
            "It knows only THRU and one fit for a hole there, such as H7. When the word changes nothing about the shape, take it out of what stands beside the number on the web page, and keep it as a note."
        }
        "a depth in another unit than the drawing" => {
            "Change the note on the web page: the depth in the unit of the drawing."
        }
        "a depth that is no plain number" => {
            "Write the note on the web page with one number and DEEP, such as 9 DEEP or 1.25 DEEP."
        }
        "a drawing without a unit" => {
            "Say on the web page, in step 1, whether it is in millimeters or inches."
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
        let not = [self.not.as_slice(), &self.over].concat();
        let not = if not.is_empty() {
            String::new()
        } else {
            format!("Not built: {}.", list(&not))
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
    use crate::build::given::deep;
    use crate::file::Unit;

    #[test]
    fn a_depth_is_one_plain_number_and_nothing_else() {
        for (text, number) in [
            ("x 9 DEEP", Some("9")),
            ("↧ 12.5", Some("12.5")),
            ("DEPTH 9 mm", Some("9 mm")),
            ("X .50 DP.", Some(".50")),
            ("9 MIN DEEP", None),
            ("9 DEEP 12 DRILL", None),
            ("DEEP", None),
            ("1/2 DEEP", None),
        ] {
            let said = deep(text, Unit::Mm).map(|s| s.text);
            assert_eq!(said.as_deref(), number, "{text}");
        }
    }
}
