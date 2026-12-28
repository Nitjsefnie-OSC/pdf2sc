//! What the person typed into the form that SolidCraft shows before it opens the drawing (#188), put to the sizes that were read.
//! An answer that is not needed is not used, and that is said. An answer that is missing is the reason why there is no part.
//! Provenance: original code; which answer is missing, `plugin/src/answers.rs` says.

use crate::ask::Question;
use crate::part::{Why, refusal};
use crate::rows::is_thickness;
use crate::sizes::Read;
use pdf2sc_plugin::answers::{ONE_VIEW, centered, missing, thick};
use pdf2sc_plugin::build::floors::{AS_DEEP, NOT_SHOWN};
use pdf2sc_plugin::build::num::sizes_in;
use pdf2sc_plugin::build::plan::{Which, plan_with};
use pdf2sc_plugin::file::{File, Kind, Unit};
use pdf2sc_plugin::measure::tidy;
use pdf2sc_plugin::short;
use pdf2sc_reader::sizes::Aside;
use serde_json::Value;

/// The reasons of the importer itself (reasons.txt).
const MIDDLE: &str = "places that are only drawn in the middle";
const BELOW: &str = "a thickness below zero";
const BOTH: &str = "only one view, and places that are only drawn in the middle";
/// Letters of a text of the sheet in a row.
const TEXT: usize = 24;
/// Notes about the thickness that have a row of their own. All of them stand among the notes in the report too.
const NOTES: usize = 5;

/// The answers, as the form has them. SolidCraft gives a length in mm, whatever unit the person typed.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Answers {
    /// None also for 0, which an empty field may give. One below zero is refused when the part needs it.
    pub thickness: Option<f64>,
    /// What is drawn in the middle is meant to be there.
    pub middle: bool,
}

impl Answers {
    pub fn new(options: &Value) -> Self {
        let thickness = options.get("thickness").and_then(Value::as_f64);
        Answers {
            thickness: thickness.filter(|mm| mm.is_finite() && *mm != 0.0),
            middle: options.get("middle").and_then(Value::as_bool) == Some(true),
        }
    }
}

/// `10 mm`, or `0.375 in` on a sheet in inches.
fn long(mm: f64, file: &File) -> String {
    let unit = file.drawing.unit.unwrap_or(Unit::Mm);
    format!("{} {}", tidy(mm / unit.factor(), 4), unit.sign())
}

fn called(file: &File, sizes: &[usize]) -> String {
    let one = |i: &usize| {
        let d = file.dimensions.get(*i)?;
        let what = if d.kind == Kind::Diameter {
            "the hole"
        } else {
            "the distance"
        };
        Some(format!("{what} {}", short(d.text.as_deref()?, TEXT)))
    };
    let all: Vec<String> = sizes.iter().filter_map(one).collect();
    all.join(" and ")
}

/// One view cannot show how deep a hole is. The part has it through, and the person is asked. So also when its depth is just
/// the thickness: a drawing hardly says a depth then.
fn through(read: &mut Read) {
    let Ok(plan) = plan_with(&read.file, Which::None) else {
        return;
    };
    for text in &plan.assumed {
        let whole = if text.ends_with(NOT_SHOWN) {
            "Nothing beside its size says how deep it is, and one view cannot show it."
        } else if text.ends_with(AS_DEEP) {
            "Its depth is the thickness of the part. Compare both with the drawing."
        } else {
            continue;
        };
        if let Some(i) = sizes_in(text).next() {
            let ask = Question::new("does it go through?", whole);
            read.doubts.entry(i).or_default().push(ask);
        }
    }
}

/// Puts the answers to the sizes, or says which one is missing. `asides`: what stands on the sheet and is in no size.
pub fn answered(mut read: Read, typed: Answers, asides: &[Aside]) -> Result<Read, Why> {
    let mut lacks = match missing(&mut read.file) {
        Ok(lacks) => lacks,
        Err(stop) => return Err(refusal(read.file, &stop)),
    };
    if let Some(mm) = typed.thickness {
        if lacks.thickness && mm < 0.0 {
            return Err(Why::new(BELOW));
        }
        if lacks.thickness {
            thick(&mut read.file, mm);
            lacks.thickness = false;
            // It can be left over from another drawing, and the sheet is hidden: so the report always has it.
            read.about.push([
                format!(
                    "Thickness {}: you typed it, no size says it",
                    long(mm, &read.file)
                ),
                "The part is as thick as you typed. Compare it with the drawing.".into(),
            ]);
            let notes = asides.iter().flat_map(|a| a.each.iter().map(|e| &e[0]));
            for text in notes.filter(|t| is_thickness(t)).take(NOTES) {
                let row = format!(
                    "Check the thickness: you typed {}, the sheet says \"{}\"",
                    long(mm, &read.file),
                    short(text, TEXT)
                );
                read.about
                    .push([row, "The part has what you typed.".into()]);
            }
        } else {
            read.about.push([
                format!(
                    "The thickness that you typed, {}, was not used",
                    long(mm, &read.file)
                ),
                "The part does not need it: the drawing shows its shape without it. Compare the two.".into(),
            ]);
        }
    }
    if typed.middle && !lacks.thickness {
        centered(&mut read.file, &std::mem::take(&mut lacks.middle));
    }
    let rule = match (lacks.thickness, lacks.middle.is_empty()) {
        (false, true) => {
            through(&mut read);
            return Ok(read);
        }
        (true, true) => ONE_VIEW,
        (true, false) => BOTH,
        (false, false) => MIDDLE,
    };
    let about = match lacks.middle.as_slice() {
        [] => String::new(),
        all => format!("{}: meant to be in the middle?", called(&read.file, all)),
    };
    Err(Why {
        about,
        ..Why::new(rule)
    })
}
