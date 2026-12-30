//! Slice 10b by the rules that are settled in docs/decisions (188, 201, 301-unit-kinds): what speaks against a hole that goes
//! through, a depth against the thickness, and the unit of a depth. On the made-up plate of slice 10, whose hole 4 is changed;
//! the plate is 0.375 inches thick. Provenance: original code.

#[allow(dead_code)]
#[path = "../../10-features/examples/key/mod.rs"]
mod key;

use key::Any;
use pdf2sc_depth::{Doubt, depths};
use pdf2sc_features::features;
use pdf2sc_sheet::{Deep, What};
use serde_json::{Value, json};

impl From<Doubt> for Any {
    fn from(doubt: Doubt) -> Self {
        Self::Depth(format!("{doubt:?}"))
    }
}

/// The plate with another note at its hole 4. `dashes`: with its hidden lines, which show each hole from face to face.
fn plate(note: &str, dashes: bool) -> Value {
    let path = format!(
        "{}/../10-features/tests/keys/plate.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(path).expect("the key is there");
    let mut key: Value = serde_json::from_str(&text).expect("the key is JSON");
    if !dashes {
        let lines = key["drawn"]["lines"].as_array_mut().expect("lines");
        lines.retain(|l| l["dash"] != "dash");
    }
    key["readings"][9]["text"] = json!(note);
    key
}

/// How deep hole 4 is, and its doubts of this slice.
fn hole(key: &Value) -> (Option<Deep>, Vec<String>) {
    let owned = key::read(key).expect("the key can be read");
    let before = features(&owned.sheet());
    let out = depths(&owned.sheet(), &before);
    let doubts = out.depths[4].doubts().iter().filter_map(|d| match &d.what {
        What::Doubt(Any::Depth(said)) => Some(said.clone()),
        _ => None,
    });
    (out.depths[4].value().depth.deep, doubts.collect())
}

fn is_to(deep: Option<Deep>, mm: f64) -> bool {
    matches!(deep, Some(Deep::To(d)) if (d - mm).abs() < 1e-6)
}

#[test]
fn a_depth_has_to_fit_into_the_thickness() {
    let (deep, doubts) = hole(&plate("Ø0.875 ↧0.25", false));
    assert!(
        is_to(deep, 6.35) && doubts.is_empty(),
        "{deep:?} {doubts:?}"
    );
    let (deep, doubts) = hole(&plate("Ø0.875 ↧0.375", false));
    assert_eq!(deep, Some(Deep::Through));
    assert_eq!(doubts, ["AsDeepAsPart"]);
    let (deep, doubts) = hole(&plate("Ø0.875 ↧0.5", false));
    assert_eq!(deep, None);
    assert_eq!(doubts, ["DeeperThanPart"]);
}

#[test]
fn a_view_with_hidden_lines_and_none_of_this_hole_speaks_against_through() {
    let mut key = plate("Ø0.875", true);
    // The view from the side stands beside the front view, so the walls of the hole are as high as its circle.
    let circle = key["spans"][9]["shows"]["round"].clone();
    let part = |n: usize| circle[n].as_f64().expect("a number");
    let walls = [part(1) - part(2), part(1) + part(2)];
    let lines = key["drawn"]["lines"].as_array_mut().expect("lines");
    let before = lines.len();
    lines.retain(|l| {
        let y = l["a"][1].as_f64().expect("a number");
        l["dash"] != "dash" || walls.iter().all(|w| (w - y).abs() > 0.1)
    });
    assert_eq!(before - lines.len(), 2, "the two walls of one hole");
    let (deep, doubts) = hole(&key);
    assert_eq!(deep, None);
    assert_eq!(doubts, [format!("{:?}", Doubt::NotInView { view: 1 })]);
}

#[test]
fn a_depth_that_is_at_no_hole_speaks_against_through() {
    let mut key = plate("Ø0.875", false);
    let mut loose = key["readings"][9].clone();
    loose["text"] = json!("BORE DEPTH .25");
    loose["sort"] = json!("other");
    loose["value"] = Value::Null;
    let readings = key["readings"].as_array_mut().expect("readings");
    readings.push(loose);
    let reading = readings.len() - 1;
    let (deep, doubts) = hole(&key);
    assert_eq!(deep, None);
    assert_eq!(doubts, [format!("{:?}", Doubt::DepthElsewhere { reading })]);
}

#[test]
fn a_depth_goes_by_its_own_sign_and_else_by_the_sheet() {
    let (deep, doubts) = hole(&plate("Ø0.875 X 6 MM DEEP", false));
    assert!(is_to(deep, 6.0) && doubts.is_empty(), "{deep:?} {doubts:?}");
    // The note is in mm on an inch sheet, and the depth has no sign.
    let mut key = plate("Ø22.225 X .25 DEEP", false);
    key["readings"][9]["value"] = json!(22.225);
    key["readings"][9]["unit"] = json!("mm");
    let (deep, doubts) = hole(&key);
    assert!(is_to(deep, 6.35), "{deep:?}");
    assert_eq!(doubts, [format!("{:?}", Doubt::DepthUnit { reading: 9 })]);
    key["readings"][9]["text"] = json!("Ø22.225 MM X .25 DEEP");
    let (deep, doubts) = hole(&key);
    assert_eq!(deep, None);
    assert_eq!(
        doubts,
        [format!("{:?}", Doubt::DepthUnitOpen { reading: 9 })]
    );
}

#[test]
fn a_depth_and_thru_in_one_note_are_a_question() {
    let (deep, doubts) = hole(&plate("Ø0.875 THRU ↧0.25", false));
    assert_eq!(deep, None);
    assert_eq!(doubts, ["WordsDiffer"]);
}

#[test]
fn the_one_depth_of_a_thread_says_check_this() {
    let (deep, doubts) = hole(&plate("1/2-13 UNC ↧0.25", false));
    assert!(is_to(deep, 6.35), "{deep:?}");
    assert_eq!(doubts, ["ThreadDepthOnly"]);
}
