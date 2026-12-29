//! The questions that a person new to CAD can answer when the sizes alone make no part (#201): whether it is one flat plate, all
//! missing lengths in one list, and one line that does not fit the others. What is asked about is lit up in the drawing: `points`
//! are the ends of its lines, two for each.
//! Provenance: original code. When a yes makes a part, only the plugin's rules say (plate.rs, measured.rs, build/look_odd.rs).

use pdf2sc_plugin::answers::{has_thickness, thick};
use pdf2sc_plugin::assume::{Taken, take_all, undo};
use pdf2sc_plugin::build::Stop;
use pdf2sc_plugin::build::given::Turn;
use pdf2sc_plugin::build::page::{Line, P};
use pdf2sc_plugin::file::{Dimension, File, Kind};
use pdf2sc_plugin::measured::measure;
use pdf2sc_plugin::plate::plate_of;
use serde_json::{Value, json};

/// The question in the shape that the page knows; `choices` as in make.rs.
pub fn ask(what: &str, text: &str, sizes: &[usize], choices: &Value) -> Value {
    json!({"state": "ask", "what": what, "text": text, "sizes": sizes, "choices": choices})
}

fn round(v: f64, by: f64) -> f64 {
    (v * by).round() / by
}

/// The places of the file, for some of the page as it is turned.
pub fn on_the_file(file: &File, points: &[P]) -> Vec<P> {
    let Ok(turn) = Turn::new(file.drawing.turn) else {
        return Vec::new();
    };
    let back = |p: &P| turn.back(*p).map(|v| round(v, 100.0));
    points.iter().map(back).collect()
}

/// Whether the thickness alone makes a part of the one view. Then nobody has to know what goes through.
pub fn thickness_is_enough(file: &mut File, middle: bool) -> bool {
    let factor = file.drawing.unit.map_or(1.0, |u| u.factor());
    let lengths = file.dimensions.iter().filter(|d| d.kind != Kind::Angle);
    let largest = lengths.filter_map(|d| d.value).fold(1.0, f64::max) * factor;
    thick(file, largest);
    let (taken, stop) = take_all(file, middle);
    undo(file, taken);
    file.dimensions.pop();
    stop.is_none()
}

/// How much has to speak for a plate before it is asked about.
#[derive(Clone, Copy, PartialEq)]
pub enum Least {
    /// All other views show its edge, and a yes makes the part.
    Edges,
    /// A yes makes the part.
    Part,
    /// With a yes the lines show all that is still missing.
    Lines,
}

/// Whether the sizes make a part when all that is missing is measured.
pub fn can_be_measured(file: &mut File, middle: bool) -> bool {
    let first = file.dimensions.len();
    let can = measure(file, middle).is_ok();
    file.dimensions.truncate(first);
    can
}

/// "Is this one flat plate?"
pub fn plate(file: &mut File, middle: bool, least: Least) -> Option<Value> {
    let plate = plate_of(file, middle)?;
    if least != Least::Lines && !plate.whole || least == Least::Edges && !plate.edges_only {
        return None;
    }
    let known = has_thickness(file);
    let mut text = "Is this one flat plate, cut right through?".to_string();
    if !known {
        text += " How thick is it?";
    }
    if !plate.edges_only {
        text += " It is made from the marked view, without what the other views show.";
    }
    let choices = if known {
        json!([{"say": "Yes, one flat plate", "plate": plate.at}])
    } else {
        json!([])
    };
    let mut out = ask("plate", &text, &[], &choices);
    out["plate"] = json!(plate.at);
    let factor = file.drawing.unit.map_or(1.0, |u| u.factor());
    out["value"] = json!(plate.thick.map(|mm| round(mm / factor, 1e4)));
    let [x0, y0, x1, y1] = plate.bounds;
    let ends = [
        [x0, y0],
        [x1, y0],
        [x1, y0],
        [x1, y1],
        [x1, y1],
        [x0, y1],
        [x0, y1],
        [x0, y0],
    ];
    out["points"] = json!(on_the_file(file, &ends));
    Some(out)
}

/// All sizes that no text gives and the lines show, in one list. None when they make no part, or when one length alone is
/// missing: that one the person types.
pub fn lengths(file: &mut File, middle: bool, why: &Stop) -> Option<Value> {
    let first = file.dimensions.len();
    let taken = measure(file, middle).ok()?;
    let many = taken.len();
    let new = file.dimensions.split_off(first);
    if many < 2 && why.gap.is_some() {
        return None;
    }
    let text = if many == 1 {
        "The page found no number for 1 size, and the lines of the drawing show it. Take it?".into()
    } else {
        format!(
            "The page found no numbers for {many} sizes, and the lines of the drawing show them. Take them all?"
        )
    };
    let choices =
        json!([{"say": "Yes, take what the lines show, and mark it \"check this\"", "take": true}]);
    let mut out = ask("lengths", &text, &[], &choices);
    let ends = new.iter().flat_map(|d| d.points.iter().take(2));
    out["points"] = json!(ends.collect::<Vec<_>>());
    // `whole` goes into the mark of the size: what the lines measure, and what was taken for it.
    let item = |(d, t): (&Dimension, &Taken)| json!({"kind": d.kind, "text": d.text, "value": d.value, "points": d.points, "whole": t.whole});
    out["items"] = json!(new.iter().zip(&taken).map(item).collect::<Vec<_>>());
    Some(out)
}

/// "Build it all the same?" `about`: which line it is, and what the others show there.
pub fn line(file: &File, about: &str, (a, b): Line) -> Value {
    let text = format!(
        "One line does not fit the others: {} Build the part all the same?",
        about
    );
    let points = json!(on_the_file(file, &[a, b]));
    let choices = json!([{"say": "Yes, and mark it \"check this\"", "despite": points}]);
    let mut out = ask("line", &text, &[], &choices);
    out["points"] = points;
    out
}
