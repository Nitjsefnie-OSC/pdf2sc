//! What the page says and asks before it saves a SolidCraft file (#189), and the file itself. When one answer of the person is
//! all that is missing, the page asks for it: one question, with what its answer changes in the file of dimensions.
//! Provenance: original code. Whether a part can be built, and what is missing, only the plugin's rules say.

use crate::here::here;
use pdf2sc_plugin::build::Stop;
use pdf2sc_plugin::build::flat::is_thickness;
use pdf2sc_plugin::build::given::Turn;
use pdf2sc_plugin::build::num::{named, sizes_in};
use pdf2sc_plugin::build::places::NO_SIZE;
use pdf2sc_plugin::build::plan::{Which, plan_with};
use pdf2sc_plugin::build::scale::on_part;
use pdf2sc_plugin::build::walls::NO_DEPTH_AT_ALL;
use pdf2sc_plugin::file::{self, File, Kind, Refused};
use pdf2sc_plugin::short;
use pdf2sc_save::{Ready, ready};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// What the page hands over: the file of dimensions, and why it is not sure about a size, by its number from 0.
#[derive(Deserialize)]
struct Asked {
    file: Value,
    #[serde(default)]
    doubts: BTreeMap<usize, Vec<String>>,
    /// The person has said that what is drawn in the middle is not meant to be there.
    #[serde(default)]
    not_in_the_middle: bool,
}

const MIDDLE: &str = "CENTERED";
/// More sizes than this are not tried for the question whether they stand in the middle.
const TRIED: usize = 24;

fn cannot(rule: &str, about: String, advice: String, sizes: &[usize]) -> Value {
    json!({"state": "cannot", "rule": rule, "about": about, "advice": advice, "sizes": sizes})
}

/// A file as the plugin reads it, with all sizes taken as they stand.
fn opened(file: &Value) -> Result<File, Value> {
    let mut file = file::read(file.to_string().as_bytes()).map_err(|why| {
        let (Refused::Broken(why) | Refused::NotForUs(why)) = why;
        let advice = crate::here::on_the_page(&why);
        cannot("the sizes make no file", String::new(), advice, &[])
    })?;
    for d in &mut file.dimensions {
        d.confirmed = true;
    }
    Ok(file)
}

/// The number of a size as the drawing has it.
fn called(file: &File, i: usize) -> String {
    let text = file.dimensions.get(i).and_then(|d| d.text.as_deref());
    text.map_or_else(|| format!("size {}", i + 1), |t| short(t, 40))
}

/// The file with a word more beside these sizes.
fn with(file: &Value, sizes: &BTreeSet<usize>, word: &str) -> Value {
    let mut out = file.clone();
    for i in sizes {
        let d = &mut out["dimensions"][*i];
        let words = d["words"].as_str().filter(|w| !w.is_empty());
        d["words"] = json!(words.map_or_else(|| word.to_string(), |w| format!("{w}, {word}")));
    }
    out
}

/// The sizes with which there is a part once the person says that they stand in the middle: as few as do. None when that does
/// not help. The builder itself refuses the word where the drawing shows something else.
fn in_the_middle(asked: &Value, file: &File) -> Option<BTreeSet<usize>> {
    let all = file.dimensions.iter().enumerate();
    let can = all.filter(|(_, d)| {
        let kind = d.kind == Kind::Length || d.kind == Kind::Diameter && d.count <= 1.0;
        let said = d.words.as_deref().unwrap_or("").contains(MIDDLE);
        kind && !said && !d.points.is_empty() && d.role.is_none()
    });
    let can: Vec<usize> = can.map(|(i, _)| i).collect();
    if can.len() > TRIED {
        return None;
    }
    let stops = |sizes: &BTreeSet<usize>| {
        let file = opened(&with(asked, sizes, MIDDLE)).ok()?;
        Some(plan_with(&file, Which::None).err().map(|s| s.rule))
    };
    let mut taken = BTreeSet::new();
    for i in can {
        taken.insert(i);
        // As long as only a place is missing the word is no contradiction.
        if !matches!(stops(&taken), Some(None)) && stops(&taken)? != Some(NO_SIZE.into()) {
            taken.remove(&i);
        }
    }
    if stops(&taken)?.is_some() {
        return None;
    }
    for i in taken.clone() {
        taken.remove(&i);
        if stops(&taken)?.is_some() {
            taken.insert(i);
        }
    }
    Some(taken)
}

/// One question: `choices` say what the answer adds to the words of `sizes`, or to the drawing.
fn ask(what: &str, text: &str, sizes: &[usize], choices: &Value) -> Value {
    json!({"state": "ask", "what": what, "text": text, "sizes": sizes, "choices": choices})
}

/// The question for the one length that is missing, with its two ends on the page of the file.
fn how_far(file: &File, why: &Stop) -> Option<Value> {
    let gap = why.gap.as_ref()?;
    let turn = Turn::new(file.drawing.turn).ok()?;
    let round = |p: [f64; 2]| turn.back(p).map(|v| (v * 100.0).round() / 100.0);
    let long = (gap.to[0] - gap.from[0]).hypot(gap.to[1] - gap.from[1]);
    let paper = on_part(&format!("<{long:.2}>"), &file.drawing);
    let text = format!(
        "How far is the marked place from {}? The page found no size for it. The lines of the drawing make it {paper}.",
        gap.end
    );
    let mut out = ask("place", &text, &[], &json!([]));
    out["points"] = json!([round(gap.from), round(gap.to)]);
    Some(out)
}

/// The question that this reason comes to, or the reason.
fn stopped(asked: &Asked, file: &File, why: &Stop) -> Value {
    let sizes: Vec<usize> = sizes_in(&why.about).collect();
    let names = |all: &[usize]| {
        let all: Vec<String> = all.iter().map(|i| called(file, *i)).collect();
        all.join(", ")
    };
    match why.rule.as_str() {
        "only one view" if !file.dimensions.iter().any(is_thickness) => {
            let text = "How thick is the part? The page found one view, and no size for this.";
            return ask("thickness", text, &[], &json!([]));
        }
        "the sheet does not name its projection" => {
            let text = "How do the views stand on this drawing? The page did not find it there, and the other way makes another part.";
            let choices = json!([
                {"say": "From the right stands at the right, from above stands above (third angle, usual in the US)", "projection": "third"},
                {"say": "From the right stands at the left, from above stands below (first angle, usual in Europe)", "projection": "first"},
            ]);
            return ask("projection", text, &[], &choices);
        }
        NO_DEPTH_AT_ALL if !sizes.is_empty() => {
            let text = format!(
                "Does the hole {} go through? The page found no size or word that says it.",
                names(&sizes)
            );
            return ask(
                "through",
                &text,
                &sizes,
                &json!([{"say": "Yes, it goes through", "words": "THRU"}]),
            );
        }
        NO_SIZE => {
            if !asked.not_in_the_middle
                && let Some(middle) = in_the_middle(&asked.file, file)
            {
                let middle: Vec<usize> = middle.into_iter().collect();
                let part = |i: &usize| {
                    let round = file.dimensions.get(*i).map(|d| d.kind) == Some(Kind::Diameter);
                    let what = if round { "the hole" } else { "the distance" };
                    format!("{what} {}", called(file, *i))
                };
                let parts: Vec<String> = middle.iter().map(part).collect();
                let text = format!(
                    "Is this in the middle of its view: {}? It is drawn so, but no size says it.",
                    parts.join(" and ")
                );
                return ask(
                    "middle",
                    &text,
                    &middle,
                    &json!([{"say": "Yes, in the middle", "words": MIDDLE}]),
                );
            }
            if let Some(asks) = how_far(file, why) {
                return asks;
            }
        }
        _ => {}
    }
    let about = named(&why.about, |i| called(file, i));
    cannot(&why.rule, about, here(&why.rule), &sizes)
}

/// The part, or what the page says instead.
fn made(bytes: &[u8]) -> Result<Ready, Value> {
    let nothing = |_| {
        cannot(
            "the page lost its sizes",
            String::new(),
            "Reload the page.".into(),
            &[],
        )
    };
    let asked: Asked = serde_json::from_slice(bytes).map_err(nothing)?;
    let file = opened(&asked.file)?;
    if file.dimensions.is_empty() {
        return Err(json!({"state": "open"}));
    }
    if let Err(why) = plan_with(&file, Which::None) {
        return Err(stopped(&asked, &file, &why));
    }
    let as_it_is = file::read(asked.file.to_string().as_bytes());
    let as_it_is = as_it_is.map_err(|_| json!({"state": "open"}))?;
    ready(as_it_is, asked.doubts).map_err(|why| cannot(&why.line, String::new(), why.more, &[]))
}

/// `state` is one of:
/// - `can`: `measures` is the box of the part, `check` has the doubtful sizes, `open` those that nobody has confirmed.
/// - `ask`: one answer is missing (`ask`).
/// - `cannot`: `rule` says why, `about` where, `advice` what to do. `sizes`: which ones, from 0.
/// - `open`: there is no size yet.
pub fn look(bytes: &[u8]) -> Value {
    match made(bytes) {
        Ok(r) => json!({
            "state": "can", "measures": r.measures, "assumed": r.assumed, "not": r.not, "open": r.open,
            "check": r.check.iter().map(|(i, why)| json!({"size": i, "why": why.join(" ")})).collect::<Vec<_>>(),
        }),
        Err(said) => said,
    }
}

/// The SolidCraft file, or what `look` says when there is none. `picture`: the drawing as PNG; empty: without it.
pub fn save(bytes: &[u8], picture: &[u8]) -> Vec<u8> {
    let part = match made(bytes) {
        Ok(part) => part,
        Err(said) => return said.to_string().into_bytes(),
    };
    let picture = Some(picture).filter(|p| !p.is_empty());
    let file = part.save(picture);
    file.unwrap_or_else(|why| {
        cannot(&why, String::new(), String::new(), &[])
            .to_string()
            .into_bytes()
    })
}
