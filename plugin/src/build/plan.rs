//! The plan of a part: what will be built and what not, in plain words, and the steps. Made when the file is
//! opened, so that the person reads it before anything is built.
//! Provenance: original code.

use super::aside::said_aside;
use super::beside::beside_the_views;
use super::beyond::no_line_beyond;
use super::flat::is_flat;
use super::flat_plan::flat_plan;
use super::follows::{COUNT, MIDDLE, WHICH};
use super::frame::{located, with_frame};
use super::given::{Sizes, Turn, groups, sizes_of};
use super::look_hidden::{ASSUMED, bare};
use super::look_thread::threaded;
use super::num::{named, plain, sizes_in};
use super::over::passed_over;
use super::page::{P, bounds, views_of};
use super::places::NO_SIZE;
use super::prism::prism;
use super::reference::only_for_reference;
use super::sheet::{Section, Sheet};
use super::steps::Step;
use super::threads::Tap;
use super::turned::{hatching, turned, turned_roles, turned_view, without_marks};
use super::unplaced::placed;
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
    /// The one closed shape around everything is the frame of the sheet.
    pub framed: bool,
    pub steps: Vec<Step>,
    /// The sizes of the drawing that the builder went by.
    pub sizes: Vec<usize>,
    /// Those whose tolerance goes onto a dimension of a sketch. All others have theirs in the comment only.
    pub tolerated: Vec<usize>,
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

/// `<12.5>` in a text becomes what it is on the part.
fn on_part(text: &str, drawing: &Drawing) -> String {
    let mut out = String::new();
    for (i, part) in text.split('<').enumerate() {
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
    out
}

/// The sizes that the steps go by.
fn used_in(steps: &[Step]) -> BTreeSet<usize> {
    let texts = steps.iter().map(|s| s.1.to_string());
    texts
        .flat_map(|t| sizes_in(&t).collect::<Vec<_>>())
        .collect()
}

/// Every depth has to be that of a hole, or say it once more.
fn each_depth_used(sizes: &[Given], steps: &[Step]) -> Res<()> {
    let used = used_in(steps);
    let deep = || sizes.iter().filter_map(|s| Some((s, s.depth.as_ref()?)));
    let known = |s: &Given, value: f64| {
        let same = |o: &Given| (o.kind, o.value) == (s.kind, s.value);
        deep().any(|(o, d)| used.contains(&d.size) && d.value == value && same(o))
    };
    match deep().find(|(s, d)| !known(s, d.value)) {
        None => Ok(()),
        Some((s, d)) => {
            let about = format!("{{{}}} at {}", d.size, s.name());
            Err(stop("a depth that no hole of the part has", &about))
        }
    }
}

/// What stands in the file and is not built.
/// `aside`: what is said about the sizes for reference (aside.rs).
pub fn left_out(file: &File, sizes: &[Given], aside: Vec<String>, steps: &[Step]) -> Vec<String> {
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
    // Only at a hole THRU says something that the builder goes by.
    for s in sizes
        .iter()
        .filter(|s| s.through && s.kind != Kind::Diameter)
    {
        out.push(format!("\"THRU\" beside {}", s.name()));
    }
    for s in sizes {
        if let Some(words) = &s.other {
            out.push(format!("\"{}\" beside {}", short(words, 60), s.name()));
        }
    }
    out.extend(aside);
    let used = used_in(steps);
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
    let lines = groups(d, &turn);
    let is_flat = is_flat(file, &lines);
    let mut all = sizes_of(file, &turn, is_flat)?;
    for s in all
        .used
        .iter_mut()
        .chain(all.aside.iter_mut().map(|a| &mut a.0))
    {
        if which == Which::None || (which == Which::Own && s.general) {
            s.own = None;
        }
    }
    if is_flat {
        let per_mm = scale(d).map(|by| 1.0 / by);
        return flat_plan(file, &lines, &all, per_mm);
    }
    match made(file, first, &turn, all.clone()) {
        Err(why) if [NO_SIZE, COUNT, MIDDLE, WHICH].contains(&why.rule.as_str()) => {
            // What stops the part with them says more, unless it is about the lengths again.
            let again = ["place", "add up", "length"];
            by_reference(file, first, &turn, &all).map_err(|other| {
                let same = again.iter().any(|words| other.rule.contains(words));
                if same { why } else { other }
            })
        }
        out => out,
    }
}

/// The part with the lengths for reference that no other size stands for.
fn by_reference(file: &File, first: bool, turn: &Turn, all: &Sizes) -> Res<Plan> {
    let with = |wanted: &dyn Fn(usize) -> bool| {
        let is = |(s, usable): &(Given, bool)| {
            *usable && s.kind == Kind::Length && s.points.len() == 2 && wanted(s.size)
        };
        let mut sizes = all.clone();
        let (taken, aside): (Vec<_>, Vec<_>) = sizes.aside.into_iter().partition(is);
        let names: Vec<String> = taken.iter().map(|s| s.0.name()).collect();
        sizes.used.extend(taken.into_iter().map(|s| s.0));
        sizes.aside = aside;
        made(file, first, turn, sizes).map(|plan| (plan, names))
    };
    // With all of them it shows which ones a place goes by. The others stay aside.
    let (plan, _) = with(&|_| true)?;
    let texts: Vec<String> = plan.steps.iter().map(|s| s.1.to_string()).collect();
    let needed: BTreeSet<usize> = texts.iter().flat_map(|t| sizes_in(t)).collect();
    let (mut plan, names) = with(&|size| needed.contains(&size))?;
    plan.assumed.extend(names.iter().map(|name| {
        format!(
            "{name} is for reference only, and it is taken because no other size gives this place"
        )
    }));
    Ok(plan)
}

fn made(file: &File, first: bool, turn: &Turn, mut all: Sizes) -> Res<Plan> {
    let d = &file.drawing;
    let groups = groups(d, turn);
    let corner: P = turn.at([d.page.width, d.page.height]);
    let page = bounds(&[[0.0, 0.0], corner]);
    let (views, mut left) = views_of(&groups, &all.used, page)?;
    let (mut views, marks): (Vec<_>, Vec<_>) = views.into_iter().map(without_marks).unzip();
    left.small += marks.iter().sum::<usize>();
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
            turned_roles(&mut views, i, first);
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
    no_line_beyond(&groups, &views, page, cut.is_some())?;
    if side.is_none() {
        each_depth_used(&sizes, &draft.steps)?;
    }
    let over = passed_over(&groups, &known, &views, &threads, cut)?;
    assumed.extend(draft.assumed);
    if side.is_some() {
        // On a turned part the word places nothing.
        for s in &mut sizes {
            s.other = s.other.take().or(s.centered.take());
        }
    }
    let aside = said_aside(&views, &all.aside, side.is_some())?;
    let mut not = left_out(file, &sizes, aside, &draft.steps);
    not.extend(draft.not);
    let beside = beside_the_views(&left.loose, &known, &views, &threads, page);
    let framed = left.framed();
    let left = left.told(page).into_iter().chain(beside);
    not.extend(left.map(|text| on_part(&text, d)));
    let taps = sizes.iter().filter_map(|s| Some((s.size, s.tap.clone()?)));
    let sheet = Sheet::new(&groups, views, &sizes, side, section);
    if bare(&sheet) {
        assumed.push(ASSUMED.into());
    }
    Ok(Plan {
        framed,
        not,
        over,
        assumed,
        taps: taps.collect(),
        sheet,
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
    out.map_err(|why| Stop {
        about: on_part(&why.about, &file.drawing),
        ..why
    })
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
            with_frame(not, self.framed),
        ]
    }

    /// The sizes that a step needs.
    pub fn needs(args: &Value) -> BTreeSet<usize> {
        sizes_in(&args.to_string()).collect()
    }
}
