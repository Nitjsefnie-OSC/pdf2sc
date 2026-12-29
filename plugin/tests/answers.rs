//! What a person says about a sheet that does not say it: the thickness, and what stands in the middle (#148, #188).
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down, one_view};
use common::{built, plate_with_lines, set, size};
use pdf2sc_plugin::answers::{Missing, centered, missing, thick};
use pdf2sc_plugin::build::plan::plan;
use pdf2sc_plugin::file::{File, Unit, read};
use pdf2sc_plugin::mark::{strip, words};
use serde_json::{Value, json};

fn opened(file: &Value) -> File {
    read(file.to_string().as_bytes()).ok().unwrap()
}

#[test]
fn a_plate_with_its_hole_in_the_middle_lacks_two_answers() {
    let mut file = opened(&one_view(300.0));
    let both = Missing {
        thickness: true,
        middle: vec![2],
    };
    assert_eq!(missing(&mut file).unwrap(), both);
    assert_eq!(file.dimensions.len(), 3, "the question changes nothing");
    thick(&mut file, 8.0);
    let one = missing(&mut file).unwrap();
    assert_eq!((one.thickness, one.middle.as_slice()), (false, &[2][..]));
    centered(&mut file, &one.middle);
    assert_eq!(missing(&mut file).unwrap(), Missing::default());
    assert!(plan(&file).is_ok());
}

/// The answer would not help: then the real reason is said, and nobody types a thickness for nothing.
#[test]
fn a_hole_beside_the_middle_is_the_reason() {
    let mut file = opened(&one_view(200.0));
    let why = missing(&mut file).unwrap_err();
    assert_eq!(why.rule, "a place without a size");
    assert_eq!(file.dimensions.len(), 3);
}

#[test]
fn nothing_is_missing_when_the_views_show_it() {
    let mut file = opened(&plate_with_lines());
    assert_eq!(missing(&mut file).unwrap(), Missing::default());
}

#[test]
fn a_typed_thickness_has_the_unit_of_the_drawing() {
    let mut file = opened(&one_view(300.0));
    file.drawing.unit = Some(Unit::Inch);
    thick(&mut file, 9.525);
    let d = file.dimensions.last().unwrap();
    assert_eq!((d.value, d.text.as_deref()), (Some(0.375), Some("0.375")));
}

/// The page gives "plate thickness" as its example for a size that is not there. Another name can mean a piece of the part.
#[test]
fn a_thickness_is_known_by_its_name() {
    let named = |name: &str| {
        let mut file = one_view(300.0);
        let n = size(&mut file, "length", 3.0, &[], None);
        set(&mut file["dimensions"][n], json!({"name": name}));
        file["dimensions"][2]["words"] = json!("CENTERED");
        file
    };
    for name in [
        "thickness",
        "Plate thickness",
        "part thickness",
        "thickness of the plate",
        "thickness of the part",
    ] {
        built(&named(name), "a plate of");
    }
    common::asked(&named("web thickness"), "without a place");
}

/// Above the sheet, so outside of the drawing's frame, and high enough for its letters.
#[test]
fn the_mark_stands_above_the_sheet() {
    let s = strip(297.0);
    assert!(s.letters > 4.0 && s.high > s.from[1] + s.letters, "{s:?}");
    assert!(words(true).starts_with(words(false)));
}

/// Its outline goes by angles, and the builder knows it as a flat part only when there is a thickness (#195).
#[test]
fn a_flat_part_with_an_angle_lacks_its_thickness() {
    let text = include_str!("../../format/examples/flat-plate.pdf2sc.json");
    let mut sheet: Value = serde_json::from_str(text).unwrap();
    let sizes = sheet["dimensions"].as_array_mut().unwrap();
    sizes.retain(|d| d["name"] != "thickness");
    let mut file = opened(&sheet);
    let only = Missing {
        thickness: true,
        middle: Vec::new(),
    };
    assert_eq!(missing(&mut file).unwrap(), only);
    thick(&mut file, 7.0);
    assert!(plan(&file).is_ok());

    // With another view the angle is the reason, and a thickness would not help.
    let mut sheet = plate_with_lines();
    let corner = [[200.0, 418.0], [240.0, 418.0], [230.0, 440.0]];
    let angle = size(&mut sheet, "angle", 30.0, &corner, None);
    set(&mut sheet["dimensions"][angle], json!({"unit": "degree"}));
    assert_eq!(missing(&mut opened(&sheet)).unwrap_err().rule, "an angle");
}

/// The builder does not use it, so the person is asked, and what is typed counts.
#[test]
fn a_thickness_for_reference_is_none() {
    let mut sheet = one_view(300.0);
    let n = size(&mut sheet, "length", 3.0, &[], None);
    let its = json!({"name": "thickness", "role": "reference"});
    set(&mut sheet["dimensions"][n], its);
    let mut file = opened(&sheet);
    let lacks = missing(&mut file).unwrap();
    assert!(lacks.thickness && lacks.middle == [2]);
    thick(&mut file, 8.0);
    centered(&mut file, &lacks.middle);
    assert_eq!(missing(&mut file).unwrap(), Missing::default());
}

/// A depth can be the largest number of the sheet, and nobody has typed a thickness that it could contradict.
#[test]
fn a_deep_hole_does_not_hide_that_the_thickness_is_missing() {
    let mut sheet = one_view(300.0);
    common::depth(&mut sheet, "150 DEEP", 2);
    let missing = missing(&mut opened(&sheet)).unwrap();
    assert!(missing.thickness && missing.middle == [2]);
}

/// The person deleted a size on the web page: the next free number is not the number of the sizes.
#[test]
fn a_typed_thickness_takes_no_number_that_is_there() {
    let mut sheet = one_view(300.0);
    for (i, n) in [1, 2, 4].into_iter().enumerate() {
        let its = json!({"id": format!("d{n}"), "key": format!("{n:016x}")});
        set(&mut sheet["dimensions"][i], its);
    }
    let mut file = opened(&sheet);
    thick(&mut file, 8.0);
    let ids: Vec<&str> = file.dimensions.iter().map(|d| d.id.as_str()).collect();
    assert_eq!(ids, ["d1", "d2", "d4", "d5"]);
    let keys: std::collections::BTreeSet<_> = file.dimensions.iter().map(|d| &d.key).collect();
    assert_eq!(keys.len(), 4);
}

/// 80 x 40 and 10 x 40 side by side in one kind of line: no flat part, and both outlines are plain rectangles. An angle that the
/// outline shows changes nothing about what stops the builder (#148, #200).
#[test]
fn a_right_angle_on_two_outlines_is_not_the_reason() {
    let sheet = |angle: bool| {
        let mut d = Drawing::new();
        d.solid.extend(box_of(100.0, 150.0, 340.0, 270.0));
        d.solid.extend(box_of(440.0, 150.0, 470.0, 270.0));
        d.sizes.extend([
            across(80.0, 100.0, 340.0, 300.0),
            down(40.0, 150.0, 270.0, 60.0),
            across(10.0, 440.0, 470.0, 300.0),
        ]);
        let mut file = d.file();
        if angle {
            let corner = [[100.0, 150.0], [140.0, 150.0], [100.0, 190.0]];
            let n = size(&mut file, "angle", 90.0, &corner, None);
            set(&mut file["dimensions"][n], json!({"unit": "degree"}));
        }
        file
    };
    let mut file = opened(&sheet(true));
    let why = missing(&mut file).unwrap_err();
    assert_eq!(file.dimensions.len(), 4, "the question changes nothing");
    assert_eq!(why, missing(&mut opened(&sheet(false))).unwrap_err());
    assert!(!why.rule.contains("straight edges"));
}
