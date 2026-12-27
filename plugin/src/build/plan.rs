//! The plan of a part: what will be built and what not, in plain words, and the steps. Made when the file is
//! opened, so that the person reads it before anything is built.
//! Provenance: original code.

use super::frame::located;
use super::given::{Turn, given, groups};
use super::look_thread::{EITHER, threaded};
use super::num::{named, plain, sizes_in};
use super::over::passed_over;
use super::page::{P, bounds, views_of};
use super::prism::prism;
use super::sheet::{Section, Sheet};
use super::steps::Step;
use super::threads::{COUNTS, NO_DEPTH, NOT_LISTED, RANGE, Tap, WORD};
use super::turned::{hatching, turned, turned_view, without_marks};
use super::unplaced::{only_for_reference, placed};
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
    /// What the drawing does not say and the builder took as it usually is.
    pub assumed: Vec<String>,
    /// The lines that are passed over, though they could be edges.
    pub over: Vec<String>,
    pub steps: Vec<Step>,
    /// The sizes of the drawing that the builder went by.
    pub sizes: Vec<usize>,
    pub sheet: Sheet,
    #[serde(skip)]
    pub roles: BTreeMap<usize, String>,
    /// The notes about a thread that became the size of a hole.
    #[serde(skip)]
    pub taps: Vec<(usize, Tap)>,
}

/// More slanted lines than this in a view of a plate or a block are the hatching of a section.
const HATCH: usize = 4;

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
fn left_out(file: &File, sizes: &[Given], aside: &[(Given, bool)], steps: &[Step]) -> Vec<String> {
    let mut out = Vec::new();
    for (i, d) in file.dimensions.iter().enumerate() {
        if sizes.iter().any(|s| s.size == i) {
            continue;
        }
        let text = plain(&short(d.text.as_deref().unwrap_or(""), 60));
        if d.kind == Kind::Note && d.about != Some(About::Depth) {
            out.push(format!("the note \"{text}\""));
        }
    }
    for s in sizes {
        if let Some(words) = &s.other {
            out.push(format!("\"{}\" beside {}", short(words, 60), s.name()));
        }
    }
    if !aside.is_empty() {
        let all: Vec<String> = aside.iter().map(|s| s.0.name()).collect();
        let what = "which the drawing has for reference only";
        out.push(format!("{}, {what}", all.join(", ")));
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
    let mut all = given(file, &turn)?;
    let groups = groups(d, &turn);
    let corner: P = turn.at([d.page.width, d.page.height]);
    let page = bounds(&[[0.0, 0.0], corner]);
    let (views, left) = views_of(&groups, &all.used, page)?;
    let mut views: Vec<_> = views.into_iter().map(without_marks).collect();
    let side = turned_view(&views);
    let mut assumed = only_for_reference(&mut all, side.is_some())?;
    let mut sizes = all.used.clone();
    // What is for reference only is not used, but it may be what the person looks for.
    let hint = |why: Stop| {
        // A length is no help at a round.
        let round = !why.rule.contains("place");
        let is = |s: &&(Given, bool)| matches!(s.0.kind, Kind::Diameter | Kind::Radius) == round;
        match all.aside.iter().find(is) {
            Some((s, _)) if why.rule.contains("without a size") => Stop {
                about: format!("{}; {} is only for reference", why.about, s.name()),
                ..why
            },
            _ => why,
        }
    };
    let hatched = (0..views.len()).find(|i| hatching(&groups, &views[*i]) >= HATCH);
    let (draft, section) = match side {
        Some(i) => {
            if let Some(s) = sizes.iter().find(|s| s.points.is_empty()) {
                return Err(stop("a size without a place on the drawing", &s.name()));
            }
            if let Some(s) = sizes.iter().find(|s| s.kind == Kind::Radius) {
                return Err(stop("a radius on a turned part", &s.name()));
            }
            let section = (hatching(&groups, &views[i]) > 0).then_some(Section {
                view: i,
                axis: 2,
                sign: 1.0,
                at: 0.0,
            });
            let draft = turned(&groups, &views[i], &sizes, views.len() == 1).map_err(hint)?;
            (draft, section)
        }
        None => {
            let told;
            (sizes, told) = placed(&views, &all, scale(d))?;
            assumed.extend(told);
            let made = prism(&mut views, &sizes, first, hatched);
            made.map_err(|why| hint(located(why, &views, page)))?
        }
    };
    // The lines of the sizes that were set aside are explained as well.
    let aside = all.aside.iter().map(|s| s.0.clone());
    let known: Vec<Given> = sizes.iter().cloned().chain(aside).collect();
    let threads = threaded(&views, &sizes);
    let cut = section.map(|s| s.view).or(hatched);
    let over = passed_over(&groups, &known, &views, &threads, cut)?;
    let mut not = left_out(file, &sizes, &all.aside, &draft.steps);
    not.extend(left.told());
    let taps = sizes.iter().filter_map(|s| Some((s.size, s.tap.clone()?)));
    Ok(Plan {
        not,
        over,
        assumed,
        taps: taps.collect(),
        sheet: Sheet::new(&groups, views, &sizes, side, section, first),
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
        NOT_LISTED => {
            "The drawing does not say the drill, and the builder has none for this thread. Write it into the note on the web page, such as #4-40 THRU, .089 DRILL; a metric thread with its pitch, such as M6x1, and one over an inch as 1.25-7."
        }
        RANGE => {
            "Look at the note on the drawing again, and correct the thread or the drill on the web page."
        }
        COUNTS => {
            "How many holes have it? Correct the note, or how many times it is there, on the web page."
        }
        NO_DEPTH => {
            "Does it go through? Then write THRU into the note on the web page. How deep the drill goes in a thread with a depth, the builder does not know."
        }
        WORD => {
            "Take the word out of the note on the web page when it changes nothing about the shape."
        }
        "a thread that fits no group of equal holes" => {
            "How many holes have it? Write it into the note on the web page, such as 4X, or mark one of the holes there as a diameter, with its drill."
        }
        EITHER => {
            "Which hole has this thread? Mark the one without a size as a diameter on the web page: with the drill when it has the thread, else with its own size."
        }
        "a size that fits more than one group of equal rounds" => {
            "Which ones are meant? Mark one of them as a diameter or a radius on the web page."
        }
        "a section that does not show in one way where it is cut" => {
            "The builder takes a section along one plane, through the middle of the holes that it shows."
        }
        "a counterbore without the hole in it" => "Mark the smaller hole on the web page too.",
        "an angle" => "The builder goes by lengths and rounds only.",
        "a circle that is neither THRU nor has a depth" => {
            "How deep is it? Say it on the web page: type THRU as what stands beside its number, or mark a note about its depth."
        }
        "a word beside a hole that the builder does not know" => {
            "It knows only THRU there. When the word changes nothing about the shape, as a fit, take it out of what stands beside the number on the web page, and keep it as a note."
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

    /// What will be built, what was assumed for it, and what not. `name`: how a size is called.
    pub fn told(&self, name: &dyn Fn(usize) -> String) -> [String; 3] {
        let list = |all: &[String]| named(&all.join("; "), name);
        let not = [self.not.as_slice(), &self.over].concat();
        let not = if not.is_empty() {
            String::new()
        } else {
            format!("Not built: {}.", list(&not))
        };
        let assumed = if self.assumed.is_empty() {
            String::new()
        } else {
            let all = list(&self.assumed);
            format!(
                "Assumed: {all}. If this is not so, change it on the web page, or the size in the design."
            )
        };
        [
            format!("Will be built: {}.", list(&self.will)),
            assumed,
            not,
        ]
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
