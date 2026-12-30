//! Slice 10b on notes that gave a wrong depth in silence (#317, the review of its pull request): two mouths in one note, a fraction on
//! a sheet in mm, a note for all holes that leaves one out. On the made-up sheets of slice 10, without their hidden lines, so that
//! only the words speak. Provenance: original code; the rules are those of docs/decisions/301-unit-kinds.md and 201-always-a-file.md.

#[allow(dead_code)]
#[path = "../../10-features/examples/key/mod.rs"]
mod key;

use key::Any;
use pdf2sc_depth::{Doubt, depths};
use pdf2sc_features::{Doubt as Before, features};
use pdf2sc_sheet::{Deep, What};
use serde_json::{Value, json};

impl From<Doubt> for Any {
    fn from(doubt: Doubt) -> Self {
        Self::Depth(format!("{doubt:?}"))
    }
}

fn given(name: &str, dashes: bool) -> Value {
    let path = format!(
        "{}/../10-features/tests/keys/{name}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(path).expect("the key is there");
    let mut key: Value = serde_json::from_str(&text).expect("the key is JSON");
    if !dashes {
        let lines = key["drawn"]["lines"].as_array_mut().expect("lines");
        lines.retain(|l| l["dash"] != "dash");
    }
    key
}

/// The block with one note for its hole and all its mouths. `wider`: a third circle, so many times the radius of the counterbore.
fn block(note: &str, wider: Option<f64>) -> Value {
    let mut key = given("block", false);
    key["readings"][5]["text"] = json!(note);
    for n in [6, 7] {
        key["readings"][n] =
            json!({"run": n, "sort": "nothing", "text": "", "holds": "here", "doubts": []});
    }
    if let Some(times) = wider {
        let circle = key["spans"][6]["shows"]["round"][2].clone();
        let arcs = key["drawn"]["arcs"].as_array_mut().expect("arcs");
        let mouth = arcs.iter().find(|a| {
            let apart = |v: &Value| v.as_f64().unwrap_or(0.0) - circle.as_f64().unwrap_or(0.0);
            apart(&a["radius"]).abs() < 0.1
        });
        let mut more = mouth.expect("the counterbore is drawn").clone();
        more["radius"] = json!(more["radius"].as_f64().expect("a radius") * times);
        arcs.push(more);
    }
    key
}

/// For each feature: how deep it is, and the doubts of both slices that it has.
fn found(key: &Value) -> Vec<(Option<Deep>, Vec<Any>)> {
    let owned = key::read(key).expect("the key can be read");
    let before = features(&owned.sheet());
    let out = depths(&owned.sheet(), &before);
    let doubts = |n: usize| {
        let all = out.depths[n].doubts().iter();
        all.filter_map(|d| match &d.what {
            What::Doubt(what) => Some(what.clone()),
            What::Narrow => None,
        })
        .collect()
    };
    (0..out.depths.len())
        .map(|n| (out.depths[n].value().depth.deep, doubts(n)))
        .collect()
}

fn is_to(deep: Option<Deep>, mm: f64) -> bool {
    matches!(deep, Some(Deep::To(d)) if (d - mm).abs() < 1e-4)
}

fn says(doubts: &[Any], doubt: &Doubt) -> bool {
    doubts.contains(&Any::from(doubt.clone()))
}

#[test]
fn each_counterbore_of_a_note_has_its_own_depth() {
    let out = found(&block("Ø.406 THRU ⌴ Ø.688 ↧.5 ⌴ Ø1.032 ↧.25", Some(1.5)));
    assert_eq!(out.len(), 3);
    assert_eq!(out[0].0, Some(Deep::Through));
    let mut deep: Vec<_> = out[1..].iter().map(|o| o.0).collect();
    deep.sort_by_key(|d| matches!(d, Some(Deep::To(d)) if *d > 10.0));
    assert!(is_to(deep[0], 6.35) && is_to(deep[1], 12.7), "{deep:?}");
    assert!(out.iter().all(|o| o.1.is_empty()), "{out:?}");
}

#[test]
fn a_countersink_over_a_counterbore_goes_by_its_own_angle() {
    let out = found(&block("Ø.406 THRU ⌴ Ø.688 ↧.25 ⌵ Ø.8256 X 90°", Some(1.2)));
    assert_eq!(out.len(), 3);
    // Half of what the cone is wider than the counterbore, at 45 degrees a side.
    let cone = (0.8256 - 0.688) / 2.0 * 25.4;
    assert!(out[1..].iter().any(|o| is_to(o.0, 6.35)), "{out:?}");
    assert!(out[1..].iter().any(|o| is_to(o.0, cone)), "{out:?}");
}

#[test]
fn two_mouths_and_one_circle_leave_one_that_is_not_drawn() {
    let out = found(&block("Ø.406 THRU ⌴ Ø.688 ↧.25 ⌵ Ø.688 X 90°", None));
    let doubt = Any::Features(Before::MouthNotDrawn { reading: 5 });
    assert!(out[0].1.contains(&doubt), "{out:?}");
    assert!(is_to(out[1].0, 6.35), "{out:?}");
}

/// The bracket is in mm; its hole 1 is Ø11 through a wall of 8 mm, and its reading is 7.
fn bracket(note: &str) -> (Option<Deep>, Vec<Any>) {
    let mut key = given("bracket", false);
    assert_eq!(key["readings"][7]["value"], json!(11));
    key["readings"][7]["text"] = json!(note);
    found(&key).swap_remove(1)
}

#[test]
fn a_fraction_on_a_sheet_in_mm_is_in_inches_and_says_so() {
    let doubt = Doubt::DepthByFraction { reading: 7 };
    let (deep, doubts) = bracket("Ø11 ↧1/8");
    assert!(is_to(deep, 3.175), "{deep:?}");
    assert!(says(&doubts, &doubt), "{doubts:?}");
    // It names its unit, or it is no fraction: nothing is guessed.
    let (deep, doubts) = bracket("Ø11 ↧1/8\"");
    assert!(is_to(deep, 3.175) && doubts.is_empty(), "{doubts:?}");
    let (deep, doubts) = bracket("Ø11 ↧3.175");
    assert!(is_to(deep, 3.175) && doubts.is_empty(), "{doubts:?}");
}

#[test]
fn a_fraction_that_fits_its_line_in_mm_stays_in_mm() {
    let mut key = given("bracket", true);
    key["readings"][7]["text"] = json!("Ø11 ↧7/2");
    // The two walls of the hole run level through the wall of the bracket, 8 mm: they end at 3.5 mm now.
    let round = key["spans"][7]["shows"]["round"].clone();
    let n = |v: &Value| v.as_f64().expect("a number");
    let long = 8.0 * n(&round[2]) / 5.5;
    let mut count = 0;
    for line in key["drawn"]["lines"].as_array_mut().expect("lines") {
        let (a, b) = (n(&line["a"][0]), n(&line["b"][0]));
        let is_level = line["a"][1] == line["b"][1];
        if line["dash"] == "dash" && is_level && ((a - b).abs() - long).abs() < 0.1 {
            let end = a.min(b) + long * 3.5 / 8.0;
            line["a"][0] = json!(a.min(b));
            line["b"][0] = json!(end);
            count += 1;
        }
    }
    assert!(count >= 2, "the walls are drawn");
    let (deep, doubts) = found(&key).swap_remove(1);
    assert!(is_to(deep, 3.5), "{deep:?}");
    assert!(
        !says(&doubts, &Doubt::DepthByFraction { reading: 7 }),
        "{doubts:?}"
    );
}

#[test]
fn a_depth_that_is_a_reading_of_its_own_follows_the_same_rule() {
    let mut key = given("bracket", false);
    key["readings"][7]["text"] = json!("Ø11");
    let n = key["readings"].as_array().expect("readings").len();
    let depth = json!({"run": n, "sort": "depth", "text": "↧ 1/8", "value": 0.125, "holds": "here", "doubts": []});
    let tie = key["ties"].as_array().expect("ties")[7]["span"].clone();
    let list = |key: &mut Value, name: &str, one: Value| {
        key[name].as_array_mut().expect("a list").push(one);
    };
    list(&mut key, "readings", depth);
    list(
        &mut key,
        "ties",
        json!({"reading": n, "span": tie, "stands": true, "doubts": []}),
    );
    let (deep, doubts) = found(&key).swap_remove(1);
    assert!(is_to(deep, 3.175), "{deep:?}");
    assert!(
        says(&doubts, &Doubt::DepthByFraction { reading: n }),
        "{doubts:?}"
    );
}

#[test]
fn a_hole_without_the_sign_for_diameter_does_not_get_the_depth_of_its_mouth() {
    for note in [
        "11 C/BORE 15 X 3 DEEP",
        "11 DRILL C'BORE 15 X 3 DEEP",
        "11 C'BORE X 3 DEEP",
    ] {
        let (deep, doubts) = bracket(note);
        assert_eq!(deep, Some(Deep::Through), "{note}");
        let doubt = Any::Features(Before::MouthNotDrawn { reading: 7 });
        assert!(doubts.contains(&doubt), "{note}: {doubts:?}");
        assert!(says(&doubts, &Doubt::ThroughAssumed), "{note}: {doubts:?}");
    }
}

/// The plate whose holes have no word for a depth, with a note for all holes. The doubt of each hole about that note.
fn all_holes(note: &str, marked: Option<&str>) -> Vec<bool> {
    let mut key = given("plate", false);
    key["readings"][8]["text"] = json!("4X Ø0.281");
    key["readings"][9]["text"] = json!("Ø0.875");
    let n = key["readings"].as_array().expect("readings").len();
    let each = json!({"each": "diameter", "marked": marked});
    key["readings"].as_array_mut().expect("readings").push(
        json!({"run": n, "sort": "other", "text": note, "value": null, "holds": each, "doubts": []}),
    );
    key["ties"]
        .as_array_mut()
        .expect("ties")
        .push(json!({"reading": n, "span": null, "stands": true, "doubts": []}));
    let out = found(&key);
    assert!(out.iter().all(|o| o.0 == Some(Deep::Through)), "{out:?}");
    let doubt = Doubt::NotForAll { reading: n };
    out.iter()
        .map(|o| {
            assert_eq!(o.1.is_empty(), !says(&o.1, &doubt), "{:?}", o.1);
            says(&o.1, &doubt)
        })
        .collect()
}

#[test]
fn a_note_for_all_holes_that_says_more_is_a_doubt_at_each_hole() {
    assert_eq!(all_holes("ALL HOLES THRU", None), [false; 5]);
    let usual = "2. ALL HOLES THRU UNLESS OTHERWISE SPECIFIED";
    assert_eq!(all_holes(usual, None), [false; 5]);
    assert_eq!(all_holes("ALL 5 HOLES THRU", None), [false; 5]);
    for note in [
        "ALL HOLES THRU EXCEPT Ø.875",
        "ALL HOLES THRU ONE WALL",
        "ALL Ø.281 HOLES THRU",
        "ALL .281 HOLES THRU",
        "ALL HOLES .281 THRU",
        ".281 HOLES THRU",
        "ALL 9/32 HOLES THRU",
        "2. ALL .281 HOLES THRU",
        "ALL 8 HOLES THRU",
        "ALL 8 MM HOLES THRU",
        "8. HOLES THRU",
    ] {
        assert_eq!(all_holes(note, None), [true; 5], "{note}");
    }
    assert_eq!(all_holes("THRU", Some("A")), [true; 5]);
}
