//! The scale of a sheet as a fact: the one that its words name, that it is not drawn to scale, or a question when it says both
//! or two scales. The scale at the name of a view belongs to that view and never to the sheet.
//! Provenance: original code (#311). The words are read in said.rs and areas.rs; docs/standards/RULES.md, rule 51.

use super::{Fact, ScaleSaid, Sure};
use crate::sizes::Sizes;
use crate::sizes::letters::tidy;
use crate::sizes::said::{is_bare, says_none, scale_of};

/// The texts that are no size and that this is true of, each once.
fn texts(sizes: &Sizes, is: fn(&str) -> bool) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for text in sizes.left.iter().map(|l| tidy(&l.text)) {
        if is(&text) && !out.contains(&text) {
            out.push(text);
        }
    }
    out
}

fn ratio_of(text: &str) -> Option<[f64; 2]> {
    scale_of(text).map(|s| [s.of, s.to])
}

/// The scale of the sheet, and those of single views.
pub fn scale(sizes: &Sizes) -> (Fact<ScaleSaid>, Vec<Fact<[f64; 2]>>) {
    let sc = &sizes.scale;
    let at_view = "it stands at the name of one view";
    let views = sc.views.iter().filter_map(|text| {
        let ratio = ratio_of(text)?;
        Some(Fact::new(
            Some(ratio),
            Sure::Sure,
            vec![text.clone()],
            at_view,
        ))
    });
    let views: Vec<Fact<[f64; 2]>> = views.collect();
    let none = texts(sizes, says_none);
    let said: Vec<String> = sc.said.iter().cloned().collect();
    let asked = |by: Vec<String>, why: &str| Fact::new(None, Sure::Asked, by, why);
    let fact = match (sc.ratio, none.is_empty()) {
        (Some(ratio), true) => Fact::new(
            Some(ScaleSaid::Ratio(ratio)),
            Sure::Sure,
            said,
            "named in words",
        ),
        (Some(_), false) => asked(
            [said, none].concat(),
            "it names a scale, and it says that it is not drawn to scale",
        ),
        (None, _) if !sc.unsure.is_empty() => asked(
            [sc.unsure.clone(), none].concat(),
            "it names scales that do not agree",
        ),
        (None, false) => Fact::new(
            Some(ScaleSaid::NotToScale),
            Sure::Sure,
            none,
            "it says that it is not drawn to scale: its lines are no witness",
        ),
        (None, true) => alone(sizes, &views),
    };
    (fact, views)
}

/// No word for a scale of the sheet: a ratio that stands alone, or only the scales of views.
fn alone(sizes: &Sizes, views: &[Fact<[f64; 2]>]) -> Fact<ScaleSaid> {
    let bare = texts(sizes, is_bare);
    let mut ratios: Vec<[f64; 2]> = bare.iter().filter_map(|t| ratio_of(t)).collect();
    ratios.dedup_by(|a, b| (a[0] * b[1] - b[0] * a[1]).abs() < 1e-9);
    match (&ratios[..], views.is_empty()) {
        ([one], _) => Fact::new(
            Some(ScaleSaid::Ratio(*one)),
            Sure::Marked,
            bare,
            "a ratio alone, without the word for a scale: it can be a taper too",
        ),
        ([], true) => Fact::unsaid("no text speaks of a scale"),
        ([], false) => Fact::new(
            None,
            Sure::Asked,
            views.iter().flat_map(|v| v.by.clone()).collect(),
            "only single views have a scale; that of the sheet is not said",
        ),
        _ => Fact::new(
            None,
            Sure::Asked,
            bare,
            "ratios that do not agree, and no word for a scale",
        ),
    }
}
