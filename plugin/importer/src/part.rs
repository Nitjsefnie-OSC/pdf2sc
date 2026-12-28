//! From the sizes that were read to the part: the plan of the plugin's builder, the parameters, and the look at what they make,
//! before anything is written. What does not look like the drawing is no part.
//! Provenance: original code; the rules of the builder and of the look are those of `plugin/` of this repository.

use crate::edges::Skin;
use crate::model::{Feature, features};
use crate::shot::shots;
use crate::sizes::Read;
use crate::solid::Solid;
use pdf2sc_plugin::build::advice::advice;
use pdf2sc_plugin::build::num::{named, sizes_in};
use pdf2sc_plugin::build::plan::{Plan, Which, plan_with};
use pdf2sc_plugin::build::{Stop, flat, look};
use pdf2sc_plugin::file::Kind;
use pdf2sc_plugin::kept::Kept;
use pdf2sc_plugin::part::Part as Its;
use pdf2sc_plugin::part::body_name;
use pdf2sc_plugin::row::Row;
use pdf2sc_plugin::{short, table};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// Why there is no part: one line, and what is behind it when there is more to say.
#[derive(Debug)]
pub struct Why {
    pub line: String,
    pub more: String,
}

impl Why {
    pub fn new(line: impl Into<String>) -> Self {
        Why {
            line: line.into(),
            more: String::new(),
        }
    }
}

/// The sizes as parameters of the design.
pub struct Params {
    pub all: Vec<Value>,
    /// By the number of the size in the file.
    pub names: Vec<Option<String>>,
    /// In mm or degrees.
    values: Vec<f64>,
    /// How many of them are marked "check this".
    pub doubtful: usize,
}

pub struct Built {
    pub params: Params,
    pub features: Vec<Feature>,
    pub solid: Solid,
    pub body: String,
    /// What the drawing does not say and was taken as it usually is.
    pub assumed: Vec<String>,
    /// What stands on the drawing and is not in the part.
    pub not: Vec<String>,
}

/// Much advice of the released plugin sends a person to the web page. Whoever dropped a PDF here may never have seen it.
pub const PAGE: &str = "The web page is https://labs.craftydevs.org/pdf2sc/: drop the same drawing there. It writes a file for the plugin pdf2sc, which builds the part.";

/// What stands on the drawing, in the place of `{3}` in a text about size 3.
fn told(text: &str, rows: &[Row]) -> String {
    let size = |i: usize| rows.get(i).map_or(String::new(), |r| r.size.clone());
    named(text, size)
}

fn refused(stop: &Stop, rows: &[Row]) -> Why {
    // Some advice is about a form of the other plugin, which nobody has open here.
    let advice = Some(advice(&stop.rule)).filter(|a| !a.contains("file again"));
    let about = told(&stop.about, rows);
    let about = if about.is_empty() {
        about
    } else {
        format!("It is about this: {about}.")
    };
    let advice = advice.unwrap_or_default();
    let page = if advice.contains("web page") {
        PAGE
    } else {
        ""
    };
    let more = [about.as_str(), advice, page];
    Why {
        line: stop.rule.clone(),
        more: more.join(" ").trim().into(),
    }
}

/// `wanted`: the numbers of the sizes that become parameters; `None` for all that can.
fn params(
    kept: &Kept,
    rows: &[Row],
    doubts: &BTreeMap<usize, Vec<String>>,
    wanted: Option<&BTreeSet<usize>>,
) -> Result<Params, Why> {
    let mut out = Params {
        all: Vec::new(),
        names: vec![None; rows.len()],
        // A size that is no parameter has no value: a formula that needs one is found out.
        values: vec![f64::NAN; rows.len()],
        doubtful: 0,
    };
    for (i, row) in rows.iter().enumerate() {
        if wanted.is_some_and(|w| !w.contains(&i)) {
            continue;
        }
        let call = row.call.as_ref().filter(|_| row.is_new());
        let Some((call, value)) = call.and_then(|c| Some((c, c.value?))) else {
            if wanted.is_none() {
                continue;
            }
            return Err(Why {
                line: "a size that it needs cannot be used".into(),
                more: format!("{}: {}", row.size, row.remark),
            });
        };
        let mut why: Vec<String> = doubts.get(&i).cloned().unwrap_or_default();
        if let Some(tap) = kept.sizes[i].tap.as_ref().filter(|t| t.assumed) {
            why.insert(
                0,
                format!(
                    "The drawing does not say the drill. This is the usual one for {}.",
                    tap.name
                ),
            );
        }
        let mark = call.args["comment"].as_str().unwrap_or_default();
        let comment = if why.is_empty() {
            mark.to_string()
        } else {
            out.doubtful += 1;
            format!("check this: {} {mark}", short(&why.join(" "), 600))
        };
        out.all.push(json!({
            "name": call.args["name"], "expr": call.args["expression"], "unit": call.args["unit"], "comment": comment,
        }));
        out.names[i] = call.args["name"].as_str().map(String::from);
        out.values[i] = value;
    }
    Ok(out)
}

/// All sizes as parameters, for a person who wants to see them before there is a part.
/// Also what stands on the drawing and is none of them.
pub fn review(read: Read) -> Result<(Params, Vec<String>), Why> {
    let mut kept = Kept::new(read.file, None);
    table::start(&mut kept, &[]);
    let rows = table::rows(&kept, &[]);
    let params = params(&kept, &rows, &read.doubts, None)?;
    let without = (0..rows.len()).filter(|i| params.names[*i].is_none());
    let not = without.map(|i| match kept.sizes[i].kind {
        Kind::Note => format!("the note \"{}\"", rows[i].size),
        _ => format!("{} ({})", rows[i].size, rows[i].remark),
    });
    let not = not.collect();
    Ok((params, not))
}

/// The part with its parameters, or why there is none.
pub fn part(read: Read) -> Result<Built, Why> {
    // Without dimensions that only carry a tolerance: the comments of the parameters have them all.
    let plan = plan_with(&read.file, Which::None);
    let mut kept = Kept::new(read.file, None);
    kept.part = match plan {
        Ok(plan) => Its::Can(Box::new(plan)),
        Err(stop) => Its::Cannot(stop),
    };
    table::start(&mut kept, &[]);
    let rows = table::rows(&kept, &[]);
    let plan: &Plan = match &kept.part {
        Its::Can(plan) => plan,
        Its::Cannot(stop) => return Err(refused(stop, &rows)),
    };
    let texts = plan.steps.iter().map(|s| s.1.to_string());
    let mut needed: BTreeSet<usize> = texts
        .flat_map(|t| sizes_in(&t).collect::<Vec<_>>())
        .collect();
    needed.extend(&plan.sizes);
    let params = params(&kept, &rows, &read.doubts, Some(&needed))?;
    let unknown = || Why::new("it has a shape that cannot be checked");
    let features = features(&plan.steps, &params.values).ok_or_else(unknown)?;
    let solid = Solid::new(&features).ok_or_else(unknown)?;
    let ends = Skin::new(&solid).ends().ok_or_else(unknown)?;
    let shots = shots(&solid, &plan.sheet).ok_or_else(unknown)?;
    let whole = json!({"bbox": {"min": ends[0], "max": ends[1]}});
    let looks = flat::thick(&plan.sheet, &whole).and_then(|()| look::unlike(&plan.sheet, &shots));
    looks.map_err(|why| Why {
        line: "what its sizes make does not look like the drawing".into(),
        more: format!("{}.", told(&why, &rows)),
    })?;
    let all = |list: &[String]| list.iter().map(|t| told(t, &rows)).collect::<Vec<_>>();
    Ok(Built {
        body: body_name(&kept, &[]),
        assumed: all(&plan.assumed),
        not: all(&[plan.not.as_slice(), &plan.over].concat()),
        params,
        features,
        solid,
    })
}
