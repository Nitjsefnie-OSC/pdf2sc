//! Prints the sizes, the unit and the scale of the first page of each PDF as JSON, one line for a file, for web/tests/sizes.mjs.
//! Usage: cargo run --example sizes -- <file.pdf>... Provenance: original code.

use pdf2sc_reader::Drawing;
use pdf2sc_reader::sizes::{Doubt, Kind, Size, Sizes, State};
use serde_json::{Value, json};

/// The name of a doubt without what it tells: "NotYet(Tolerance)", "Near".
fn code(doubt: &Doubt) -> String {
    let name = format!("{doubt:?}");
    let whole = matches!(doubt, Doubt::NotYet(_));
    let end = name.find(['(', ' ', '{']).filter(|_| !whole);
    name[..end.unwrap_or(name.len())].into()
}

fn size(s: &Size) -> Value {
    let kind = match s.kind {
        Kind::Length => "length",
        Kind::Diameter => "diameter",
        Kind::Radius => "radius",
    };
    let doubts = s.doubts.iter();
    json!({
        "kind": kind, "text": s.text, "value": s.value, "count": s.count, "points": s.points, "fits": s.fits,
        "reference": s.reference, "basic": s.basic, "sure": s.sure(), "at": s.at,
        "doubts": doubts.map(|d| json!([code(d), d.to_string()])).collect::<Vec<_>>(),
    })
}

fn as_json(got: &Sizes) -> Value {
    let state = match got.scale.state {
        State::None => "none",
        State::Lines => "lines",
        State::Words => "words",
        State::Agree => "agree",
        State::Differ => "differ",
        State::Unit => "unit",
    };
    let left = got.left.iter();
    json!({
        "unit": got.unit.map(|u| u.to_string()),
        "units": got.units.iter().map(ToString::to_string).collect::<Vec<_>>(),
        "foreign": got.foreign, "scale": state, "perPoint": got.scale.per_point, "perWords": got.scale.per_words,
        "said": got.scale.said, "fit": got.scale.fit, "of": got.scale.of,
        "sizes": got.sizes.iter().map(size).collect::<Vec<_>>(),
        "left": left.map(|l| json!([l.text, l.why])).collect::<Vec<_>>(),
    })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    for path in std::env::args().skip(1) {
        let page = Drawing::open(std::fs::read(path)?)?.read(0);
        let line = match page.and_then(|page| page.sizes()) {
            Ok(sizes) => as_json(&sizes),
            Err(why) => json!({"refused": why.to_string()}),
        };
        println!("{line}");
    }
    Ok(())
}
