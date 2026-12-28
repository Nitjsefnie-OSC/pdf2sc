//! The importer of pdf2sc (#166, #168): a PDF drawing that is opened in SolidCraft, or dropped on its window, becomes a new
//! design with the sheet as a picture, its lines as a sketch, and beside it the part that its sizes make.
//! Provenance: original code; the interface is SolidCraft's (wit/plugin.wit).

pub mod compare;
#[cfg(target_arch = "wasm32")]
mod component;
mod design;
mod edges;
mod features;
mod formula;
mod meet;
mod model;
mod nothing;
mod part;
mod path;
mod report;
#[cfg(test)]
mod said_tests;
mod sha256;
mod sheet;
mod shot;
mod sizes;
mod solid;
mod surfaces;
#[cfg(test)]
mod tests;
mod unit;
#[cfg(test)]
mod unit_tests;

use compare::{Host, compare};
use design::{FIRST, More, design};
use features::written;
use part::{Built, Params, Why};
use pdf2sc_reader::sizes::Unit;
use pdf2sc_reader::{Drawing, Refusal};
use report::Report;
use serde_json::Value;
use sizes::{Source, read};
use unit::Choice;

/// What the person wants from a drawing: the options of the importer, which SolidCraft remembers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Want {
    pub then: Then,
    /// None: from the drawing.
    pub unit: Option<Unit>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Then {
    #[default]
    Model,
    /// The sizes first, and no part.
    Review,
}

/// The words of plugin.json for them.
const REVIEW: &str = "Review first";
const INCHES: &str = "Inches";
const MILLIMETERS: &str = "Millimeters";

impl Want {
    /// `options`: what SolidCraft hands over, by the schema in plugin.json.
    pub fn new(options: &str) -> Self {
        let options: Value = serde_json::from_str(options).unwrap_or_default();
        let word = |name: &str| options.get(name).and_then(Value::as_str);
        Self {
            then: match word("then") {
                Some(REVIEW) => Then::Review,
                _ => Then::Model,
            },
            unit: match word("unit") {
                Some(INCHES) => Some(Unit::Inch),
                Some(MILLIMETERS) => Some(Unit::Mm),
                _ => None,
            },
        }
    }
}

/// The new design, as SolidCraft's own file, and the report that SolidCraft shows after it is open.
pub struct Opened {
    pub design: String,
    pub report: Value,
}

/// The part in the design, once SolidCraft has built it as the drawing's sizes say.
fn with_part(
    built: Built,
    whole: &dyn Fn(&More) -> String,
    host: &mut dyn Host,
) -> Result<(More, Params), Why> {
    let made = written(&built.features, &built.params.names, &built.body, FIRST);
    let params = [built.params.all.as_slice(), &made.params].concat();
    let more = More {
        params,
        features: made.features,
        body: Some(built.body.clone()),
        from: Some(built.solid.ends[0][0]),
    };
    compare(host, &whole(&more), &built.body, &built.solid).map_err(|why| Why {
        line: "SolidCraft makes something else from its sizes".into(),
        more: format!("What it made was not kept: {why}."),
    })?;
    Ok((more, built.params))
}

/// `name`: that of the file.
pub fn open(
    bytes: Vec<u8>,
    name: &str,
    want: Want,
    host: &mut dyn Host,
) -> Result<Opened, Refusal> {
    let sha256 = sha256::sha256(&bytes);
    let drawing = Drawing::open(bytes)?;
    let page = drawing.read(0)?;
    let picture = drawing.paint(0)?;
    let mut report = Report::new(&page, drawing.pages(), picture.is_some());
    let source = Source {
        name,
        sha256: &sha256,
        pages: drawing.pages(),
    };
    let sizes = page
        .sizes_in(want.unit)
        .map_err(|why| Why::new(why.to_string()));
    if let Ok(sizes) = &sizes {
        report.asides = page.asides(sizes);
    }
    let choice = want.unit.map(|unit| Choice::new(&page, unit)).transpose();
    let choice = choice.map_err(|why| Why::new(why.to_string()));
    if let Ok(Some(choice)) = &choice {
        report.against.clone_from(&choice.against);
    }
    let read = sizes.and_then(|sizes| read(&page, &sizes, &source, choice?.as_ref()));
    let mut more = More::default();
    let whole = |more: &More, picture| design(&page, picture, more).to_string();
    match (read, want.then) {
        (Err(why), _) => report.no_part(&why),
        (Ok(read), Then::Review) => {
            report.about(&read);
            match part::review(read) {
                Ok((params, not)) => {
                    report.review(&params, &not);
                    more.params = params.all;
                }
                Err(why) => report.no_part(&why),
            }
        }
        (Ok(read), Then::Model) => {
            let said = report::Said::new(&read);
            let made = part::part(read).and_then(|built| {
                let (assumed, not) = (built.assumed.clone(), built.not.clone());
                let (more, params) = with_part(built, &|more| whole(more, None), host)?;
                Ok((more, params, assumed, not))
            });
            match made {
                Ok((with, params, assumed, not)) => {
                    report.part(&params, &said, &assumed, &not);
                    more = with;
                }
                Err(why) => report.no_part(&why),
            }
        }
    }
    Ok(Opened {
        design: whole(&more, picture.as_ref()),
        report: report.json(),
    })
}
