//! The way with a file that the web page saved (docs/format.md): the part from the sizes that a person confirmed there, as a new
//! design, or without a part the sizes alone. There is no sheet: the file has only its lines.
//! Provenance: original code; the rules are those of the plugin that worked in the open design (plugin/src).

use crate::answers::{Answers, answered};
use crate::ask::Question;
use crate::compare::Host;
use crate::design::{More, design};
use crate::kept::Kept;
use crate::part::review;
use crate::report::{Report, Said};
use crate::sizes::Read;
use crate::{Opened, built};
use pdf2sc_plugin::build::views;
use pdf2sc_plugin::file::{self, Kind, Refused};
use serde_json::Value;

/// One more than such a file may have: no more of it is read, and it is refused.
pub const MOST_BYTES: u64 = file::MAX_BYTES as u64 + 1;

/// The file, with the views that the person chose, and what the person doubted on the page.
fn read(bytes: &[u8], options: &Value) -> Result<Read, String> {
    let mut file = file::read(bytes).map_err(|why| {
        let (Refused::Broken(why) | Refused::NotForUs(why)) = why;
        why
    })?;
    let text = options.get("views").and_then(Value::as_str);
    file.picked = views::typed(text.unwrap_or_default())?;
    let doubtful = file
        .dimensions
        .iter()
        .enumerate()
        .filter(|(_, d)| d.doubtful);
    let ask = Question::new(
        "it is marked as doubtful in the file",
        "It was marked so on the web page.",
    );
    let doubts = doubtful.map(|(i, _)| (i, vec![ask.clone()])).collect();
    Ok(Read {
        file,
        doubts,
        unused: Vec::new(),
        unit: None,
        about: Vec::new(),
    })
}

/// `options`: as the form has them. An error is a sentence for the person.
pub fn open(bytes: &[u8], options: &str, host: &mut dyn Host) -> Result<Opened, String> {
    let options: Value = serde_json::from_str(options).unwrap_or_default();
    let mut report = Report::of_a_file();
    let mut more = More::default();
    let sizes = read(bytes, &options)?;
    let said = Said::new(&sizes);
    let whole = |more: &More| design(None, None, more).to_string();
    let (typed, made) = answered(sizes, Answers::new(&options), &[]);
    report.typed = typed;
    let made = made.and_then(|sizes| {
        let said = Said::new(&sizes);
        built(sizes, &whole, host).map(|made| (said, made))
    });
    match made {
        Ok((said, (with, part))) => {
            report.part(&said, &part);
            more = with;
        }
        Err(why) => {
            // The person confirmed these sizes, and can draw with them.
            let again = read(bytes, &options)?;
            let kinds: Vec<Kind> = again.file.dimensions.iter().map(|d| d.kind).collect();
            if let Ok((params, not)) = review(again) {
                // Those that are not there, each with its reason. A note is no size.
                let without = params.names.iter().zip(&kinds).filter(|(n, _)| n.is_none());
                let not = without
                    .zip(not)
                    .filter(|((_, kind), _)| **kind != Kind::Note);
                report.kept = Kept {
                    there: params.all.len(),
                    not: not.map(|(_, text)| text).collect(),
                };
                more.params = params.all;
            }
            report.no_part(&why, Some(&said));
        }
    }
    Ok(Opened {
        design: whole(&more),
        report: report.json(),
    })
}
