//! A flat part from its outline and its thickness (#31): what the plugin says before it builds, for good and bad files.
//! That SolidCraft builds the right one is tested in ci/flat.py.
//! Provenance: original code.

mod common;

use common::open;
use pdf2sc_plugin::part;
use serde_json::{Value, json};

fn plate() -> Value {
    serde_json::from_str(include_str!("../../format/examples/flat-plate.pdf2sc.json")).unwrap()
}

fn told(file: &Value) -> String {
    let (kept, rows) = open(file, &[]);
    part::lines(&kept, &rows).join("\n")
}

fn change(by: impl Fn(&mut Value)) -> String {
    let mut file = plate();
    by(&mut file);
    told(&file)
}

fn sizes(file: &mut Value) -> &mut Vec<Value> {
    file["dimensions"].as_array_mut().unwrap()
}

/// Every point of the file goes through `to`: the same drawing, mirrored or turned on the page.
fn moved(file: &mut Value, to: impl Fn(f64, f64) -> [f64; 2]) {
    for d in sizes(file) {
        for p in d["points"].as_array_mut().unwrap() {
            *p = json!(to(p[0].as_f64().unwrap(), p[1].as_f64().unwrap()));
        }
    }
    for line in file["drawing"]["lines"][0]["lines"].as_array_mut().unwrap() {
        let v: Vec<f64> = line
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_f64().unwrap())
            .collect();
        let ([a, b], [c, d]) = (to(v[0], v[1]), to(v[2], v[3]));
        *line = json!([a, b, c, d]);
    }
}

const BUILT: &str =
    "Will be built: a flat plate of total_width (80 mm) x total_height (58 mm) x thickness (10 mm)";

#[test]
fn it_says_what_it_builds_and_which_sizes_it_does_not_go_by() {
    let text = told(&plate());
    for words in [
        BUILT,
        "with 8 corners",
        "slope (33.94 mm), corner_angle (135 deg): that follows",
    ] {
        assert!(text.contains(words), "{words}: {text}");
    }
    assert!(!text.contains("picture"), "{text}");
}

#[test]
fn a_mirrored_outline_is_solved_too() {
    let sideways = change(|f| moved(f, |x, y| [1100.0 - x, y]));
    let upside = change(|f| moved(f, |x, y| [x, 900.0 - y]));
    for text in [sideways, upside] {
        assert!(text.contains(BUILT), "{text}");
    }
}

#[test]
fn the_angle_alone_gives_the_slope_in_a_mirrored_outline_too() {
    for flip in [false, true] {
        let text = change(|f| {
            sizes(f).retain(|d| d["id"] != "d4" && d["id"] != "d6");
            if flip {
                moved(f, |x, y| [1100.0 - x, y]);
            }
        });
        assert!(text.contains(BUILT), "{flip}: {text}");
        assert!(!text.contains("picture"), "{flip}: {text}");
    }
}

#[test]
fn what_is_missing_or_does_not_fit_is_refused_with_its_name() {
    type Change = fn(&mut Value);
    let cases: [(Change, &str); 9] = [
        (
            |f| sizes(f).retain(|d| d["id"] != "d9"),
            "a corner without a size",
        ),
        (
            |f| {
                f["dimensions"][1]["text"] = json!("15");
                f["dimensions"][1]["value"] = json!(15);
            },
            "do not add up",
        ),
        (
            |f| {
                f["dimensions"][3]["text"] = json!("34.6");
                f["dimensions"][3]["value"] = json!(34.6);
            },
            "do not add up (slope (34.6 mm)",
        ),
        (
            |f| f["dimensions"][10]["confirmed"] = json!(false),
            "nobody has confirmed (thickness (10 mm))",
        ),
        (
            |f| f["dimensions"][0]["points"] = json!([[200, 762], [298.184, 762]]),
            "a size that ends at no edge (width_between_corners",
        ),
        (
            |f| f["dimensions"][0]["points"] = json!([]),
            "a size without a place on the drawing (width_between_corners",
        ),
        (
            |f| f["dimensions"][0]["count"] = json!(2),
            "more than one place (width_between_corners",
        ),
        (
            |f| {
                f["drawing"]["lines"][0]["lines"]
                    .as_array_mut()
                    .unwrap()
                    .pop();
            },
            "not one closed line",
        ),
        (
            |f| {
                f["dimensions"][0]["kind"] = json!("diameter");
                f["dimensions"][0]["points"] = json!([[200, 762], [220, 742], [240, 762]]);
            },
            "a round on a part with straight edges only",
        ),
    ];
    for (by, words) in cases {
        let text = change(by);
        assert!(text.starts_with("The part cannot be built: "), "{text}");
        assert!(text.contains(words), "{words}: {text}");
    }
}

/// The sizes agree with each other, but the picture is another one: that is said before anything is built.
#[test]
fn a_picture_that_is_off_from_the_sizes_is_told() {
    let text = change(|f| {
        sizes(f).retain(|d| !["d4", "d6", "d10"].contains(&d["id"].as_str().unwrap()));
        let mut foot = f["dimensions"][0].clone();
        foot["id"] = json!("d6");
        foot["key"] = json!("0000000000000006");
        foot["name"] = json!("lower edge");
        foot["text"] = json!("30");
        foot["value"] = json!(30);
        foot["points"] = json!([[298.184, 761.997], [693.845, 761.997]]);
        sizes(f).push(foot);
    });
    assert!(text.contains("the picture of the outline"), "{text}");
    assert!(text.contains("mm off from what the sizes say"), "{text}");
}

#[test]
fn edges_that_would_cross_are_no_part() {
    // The left edge would end above the upper one.
    let text = change(|f| {
        f["dimensions"][8]["text"] = json!("60");
        f["dimensions"][8]["value"] = json!(60);
    });
    assert!(text.starts_with("The part cannot be built: "), "{text}");
    assert!(text.contains("the edges would cross"), "{text}");
}
