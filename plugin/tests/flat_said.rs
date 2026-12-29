//! What stands on the drawing of a flat part is used, named or a question too (#31, #78, #92): words and counts beside its
//! sizes.
//! Provenance: original code.

mod common;

use common::open;
use pdf2sc_plugin::part;
use serde_json::{Value, json};

/// The plate with holes, 90 x 60 mm, after a change. Its holes are 66 mm apart along it and 36 mm up it, both evenly.
fn holes(by: impl Fn(&mut Value)) -> String {
    let file = include_str!("../../format/examples/flat-holes.pdf2sc.json");
    let mut file: Value = serde_json::from_str(file).unwrap();
    by(&mut file);
    let (kept, rows) = open(&file, &[]);
    part::lines(&kept, &rows).join("\n")
}

/// The first size with this text.
fn size<'a>(file: &'a mut Value, text: &str) -> &'a mut Value {
    let all = file["dimensions"].as_array_mut().unwrap();
    all.iter_mut().find(|d| d["text"] == text).unwrap()
}

/// One more entry, made from the size with this text.
fn more(file: &mut Value, text: &str, by: impl Fn(&mut Value)) {
    let mut one = size(file, text).clone();
    one["id"] = json!("d12");
    one["key"] = json!("000000000000000c");
    by(&mut one);
    file["dimensions"].as_array_mut().unwrap().push(one);
}

fn built(text: &str) {
    assert!(text.contains("Will be built: a flat plate"), "{text}");
}

fn asked(text: &str, words: &str) {
    assert!(text.starts_with("The part cannot be built: "), "{text}");
    assert!(text.contains(words), "{words}: {text}");
}

#[test]
fn centered_where_it_is_so_is_named() {
    for of in ["66", "36", "90"] {
        let text = holes(|f| size(f, of)["words"] = json!("CENTERED"));
        built(&text);
        assert!(text.contains("\"CENTERED\" beside "), "{of}: {text}");
    }
}

/// The large hole is 45 mm from the left edge and 30 mm from the lower one: in the middle of the plate.
#[test]
fn centered_beside_the_length_from_an_edge_to_a_hole_in_the_middle_is_named() {
    for of in ["45", "30"] {
        let text = holes(|f| size(f, of)["words"] = json!("CENTERED"));
        built(&text);
        assert!(text.contains("\"CENTERED\" beside "), "{of}: {text}");
    }
}

#[test]
fn centered_beside_the_length_to_a_hole_that_is_not_in_the_middle_is_a_question() {
    let text = holes(|f| {
        let own = size(f, "45");
        own["words"] = json!("CENTERED");
        own["text"] = json!("44");
        own["value"] = json!(44);
    });
    asked(&text, "23 mm off the middle, and its hole 1 mm");
    // From one hole to another the word is about both, also when one of them is in the middle.
    let text = holes(|f| {
        more(f, "45", |d| {
            d["points"] = json!([[285.837, 60.0], [549.867, 60.0]]);
            d["text"] = json!("33");
            d["value"] = json!(33);
            d["words"] = json!("CENTERED");
        });
    });
    asked(&text, "16.5 mm off the middle");
}

/// The right end of the upper edge lies 3 mm lower, from here on: a corner at this place.
fn step(file: &mut Value, x: f64) {
    let (left, right, up, low) = (190.048, 910.048, 189.949, 669.942);
    let down = up + 24.0;
    file["drawing"]["lines"][0]["lines"] = json!([
        [left, up, x, up],
        [x, up, x, down],
        [x, down, right, down],
        [right, down, right, low],
        [right, low, left, low],
        [left, low, left, up]
    ]);
    more(file, "12", |d| {
        d["id"] = json!("d13");
        d["key"] = json!("000000000000000d");
        d["points"] = json!([[1060.0, up], [1060.0, down]]);
        d["text"] = json!("3");
        d["value"] = json!(3);
    });
}

#[test]
fn centered_where_an_edge_and_a_hole_lie_at_one_end_means_the_length() {
    // An edge stands at the middle hole.
    let text = holes(|f| {
        step(f, 549.867);
        size(f, "45")["words"] = json!("CENTERED");
    });
    asked(&text, "22.5 mm off the middle)");
    // The length goes from one hole to another, and a corner is level with the first one.
    let text = holes(|f| {
        step(f, 813.834);
        more(f, "45", |d| {
            d["points"] = json!([[549.867, 60.0], [813.834, 60.0]]);
            d["text"] = json!("33");
            d["value"] = json!(33);
            d["words"] = json!("CENTERED");
        });
    });
    asked(&text, "16.5 mm off the middle)");
}

#[test]
fn centered_that_the_sizes_contradict_is_a_question() {
    for words in ["CENTERED", "centred as shown"] {
        let text = holes(|f| size(f, "12")["words"] = json!(words));
        asked(&text, "a size that is CENTERED");
        assert!(text.contains("24 mm off the middle"), "{text}");
    }
    // The drawing still looks even; the numbers are not.
    let text = holes(|f| {
        let own = size(f, "66");
        own["words"] = json!("CENTERED");
        own["text"] = json!("64");
        own["value"] = json!(64);
    });
    asked(&text, "1 mm off the middle");
}

#[test]
fn centered_at_a_size_for_reference_is_no_exception() {
    let beside =
        |text: &str| holes(|f| more(f, text, |d| d["words"] = json!("for reference CENTERED")));
    for of in ["66", "45"] {
        let text = beside(of);
        built(&text);
        assert!(text.contains("\"CENTERED\" beside "), "{of}: {text}");
    }
    asked(&beside("12"), "a size that is CENTERED");
}

#[test]
fn what_stands_beside_a_size_for_reference_is_named() {
    // Nobody has confirmed it, so nothing goes by it, and its count is not looked at.
    let text = holes(|f| {
        more(f, "66", |d| {
            d["words"] = json!("for reference THRU SLOT");
            d["count"] = json!(3);
            d["confirmed"] = json!(false);
        });
    });
    built(&text);
    for words in ["is there 3 times", "\"SLOT\" beside", "\"THRU\" beside"] {
        assert!(text.contains(words), "{words}: {text}");
    }
}

#[test]
fn thru_is_named_only_where_no_hole_goes_by_it() {
    let radius = holes(|f| {
        let hole = size(f, "Ø20");
        hole["kind"] = json!("radius");
        hole["text"] = json!("R10");
        hole["value"] = json!(10);
    });
    built(&radius);
    assert!(!radius.contains("\"THRU\""), "{radius}");
    let length = holes(|f| size(f, "66")["words"] = json!("THRU"));
    built(&length);
    assert!(length.contains("\"THRU\" beside "), "{length}");
}

/// One view shows nothing of the back: that is said, as for every sheet without hidden lines.
#[test]
fn what_the_one_view_does_not_show_is_assumed_and_said() {
    let text = holes(|_| {});
    built(&text);
    assert!(text.contains("shows no hidden lines"), "{text}");
}
