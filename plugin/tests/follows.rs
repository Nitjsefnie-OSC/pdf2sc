//! What a sheet says without a number of its own (#90 to #93, #74): a hole in pieces, 2X at one of two ribs, CENTERED, the
//! middle of a round below the total height, a depth at its own dimension line, a cut beside the middle of a hole. All on
//! the made-up shop sheet of tests/drawings/shop.py; the building is tested in SolidCraft: tools/roundtrip/test_follows.py.
//! Provenance: original code.

mod common;

use common::{draw, open, size};
use pdf2sc_plugin::part::{self, Part};
use serde_json::{Value, json};
use std::f64::consts::TAU;

fn shop() -> Value {
    serde_json::from_str(include_str!("../../format/examples/shop-sheet.pdf2sc.json")).unwrap()
}

fn told(file: &Value) -> String {
    let (kept, rows) = open(file, &[]);
    part::lines(&kept, &rows).join("\n")
}

fn built(file: &Value, words: &[&str]) {
    let text = told(file);
    assert!(text.starts_with("Will be built: "), "{text}");
    for w in words {
        assert!(text.contains(w), "{w}: {text}");
    }
}

fn asked(file: &Value, words: &[&str]) {
    let text = told(file);
    assert!(text.starts_with("The part cannot be built: "), "{text}");
    for w in words {
        assert!(text.contains(w), "{w}: {text}");
    }
}

/// The sizes of the sheet by where their dimension line begins: the page numbers them in the order in which it reads them,
/// and that can change.
const LENGTHS: [(&str, [f64; 2]); 6] = [
    ("total height", [594.0, 516.0]),
    ("middle height", [136.0, 534.0]),
    ("first gap", [690.0, 670.0]),
    ("rib", [744.0, 670.0]),
    ("slot", [780.0, 670.0]),
    ("other rib", [816.0, 670.0]),
];

fn is(d: &Value, name: &str) -> bool {
    match name {
        "wide end" => d["text"] == "Ø.750",
        "depth" => d["about"] == "depth",
        _ => {
            let place = LENGTHS.iter().find(|l| l.0 == name).unwrap().1;
            let on = |i: usize| d["points"][0][i].as_f64().unwrap_or(-99.0);
            let there = (0..2).all(|i| (on(i) - place[i]).abs() < 1.0);
            d["kind"] == "length" && there
        }
    }
}

fn by<'a>(file: &'a mut Value, name: &str) -> &'a mut Value {
    let mut all = file["dimensions"].as_array_mut().unwrap().iter_mut();
    all.find(|d| is(d, name)).unwrap()
}

fn without(file: &mut Value, names: &[&str]) {
    let all = file["dimensions"].as_array_mut().unwrap();
    let before = all.len();
    all.retain(|d| !names.iter().any(|name| is(d, name)));
    assert_eq!(before - all.len(), names.len());
}

/// The lines in the width of the outlines.
fn edges(file: &mut Value) -> &mut Value {
    let all = file["drawing"]["lines"].as_array_mut().unwrap();
    all.iter_mut()
        .find(|g| g["width"] == 1.0 && g["dash"] == "none")
        .unwrap()
}

/// Each small hole as five pieces: three that the page saw as arcs, and two of three strokes. `grid`: what the places of the
/// strokes are rounded to. `gap`: one stroke is not there.
fn in_pieces(grid: f64, gap: bool) -> Value {
    let mut file = shop();
    let edges = edges(&mut file);
    let mut strokes = Vec::new();
    let arcs = edges["arcs"].as_array_mut().unwrap();
    let small: Vec<Value> = arcs
        .iter()
        .filter(|a| a[2].as_f64().unwrap() < 4.0)
        .cloned()
        .collect();
    assert_eq!(small.len(), 4);
    arcs.retain(|a| a[2].as_f64().unwrap() > 4.0);
    for a in small {
        let [x, y, r] = [0, 1, 2].map(|i| a[i].as_f64().unwrap());
        for (from, to) in [(0.0, 90.0_f64), (180.0, 270.0), (270.0, 360.0)] {
            let sweep = (to - from).to_radians();
            arcs.push(json!([x, y, r, from.to_radians(), sweep]));
        }
        let at = |k: i32| {
            let t = (90.0 + 15.0 * f64::from(k)).to_radians();
            let end = k == 0 || k == 6;
            let round = |v: f64| {
                if end || grid == 0.0 {
                    v
                } else {
                    (v / grid).round() * grid
                }
            };
            [round(x + r * t.cos()), round(y + r * t.sin())]
        };
        for k in (0..6).filter(|k| !(gap && *k == 2)) {
            let (p, q) = (at(k), at(k + 1));
            strokes.push(json!([p[0], p[1], q[0], q[1]]));
        }
    }
    edges["lines"].as_array_mut().unwrap().extend(strokes);
    file
}

#[test]
fn a_thread_hole_in_pieces_is_a_hole() {
    for grid in [0.0, 0.12] {
        built(
            &in_pieces(grid, false),
            &["(4 times) for the thread #4-40, drilled"],
        );
    }
}

#[test]
fn a_hole_that_is_not_whole_names_its_thread() {
    asked(
        &in_pieces(0.0, true),
        &[
            "a thread whose hole is not drawn as a whole circle",
            "#4-40 UNC-2B THRU",
        ],
    );
}

#[test]
fn a_dimension_line_with_drawn_arrows_is_no_view() {
    let mut file = shop();
    for (y, a, b) in [(738.0, 190.0, 550.0), (696.0, 690.0, 906.0)] {
        for (x, s) in [(a, 9.0), (b, -9.0)] {
            let arrow = [
                [x, y, x + s, y - 1.5],
                [x + s, y - 1.5, x + s, y + 1.5],
                [x + s, y + 1.5, x, y],
            ];
            draw(&mut file, 0.25, "none", &arrow, &[]);
        }
    }
    built(&file, &[]);
}

#[test]
fn a_count_at_one_rib_holds_for_the_equal_one() {
    // The second rib has no width of its own.
    let mut file = shop();
    without(&mut file, &["other rib"]);
    asked(&file, &["a place without a size"]);
    by(&mut file, "rib")["count"] = json!(2);
    built(&file, &["length_", "(.50 in) counts for 2 equal places"]);
    // It says three, and there are two.
    by(&mut file, "rib")["count"] = json!(3);
    asked(&file, &["more or fewer equal places", "3 times, and 2 in"]);
    // The gap between them has no size either: that one is no rib.
    by(&mut file, "rib")["count"] = json!(2);
    without(&mut file, &["slot"]);
    asked(&file, &["a place without a size"]);
}

#[test]
fn a_slot_that_is_centered_has_its_place() {
    let mut file = shop();
    without(&mut file, &["first gap"]);
    // That it looks centered is no size.
    asked(&file, &["a place without a size"]);
    for words in ["CENTERED", "CENTERED AS SHOWN", "centred"] {
        by(&mut file, "slot")["words"] = json!(words);
        built(
            &file,
            &["lies evenly about the middle of the view from the right"],
        );
        assert!(!told(&file).contains(&format!("\"{words}\" beside")));
    }
    // Another word is not used, and said.
    by(&mut file, "slot")["words"] = json!("CENTERED ON BOSS");
    asked(&file, &["a place without a size"]);
    // A rib that does not lie about the middle.
    let mut file = shop();
    without(&mut file, &["first gap", "slot", "other rib"]);
    by(&mut file, "rib")["words"] = json!("CENTERED");
    asked(&file, &["CENTERED", "about which middle"]);
}

#[test]
fn centered_against_the_other_sizes_does_not_add_up() {
    let mut file = shop();
    by(&mut file, "slot")["words"] = json!("CENTERED");
    built(&file, &[]);
    for id in ["first gap", "rib"] {
        (by(&mut file, id)["text"], by(&mut file, id)["value"]) = match id {
            "first gap" => (json!(".752"), json!(0.752)),
            _ => (json!(".498"), json!(0.498)),
        };
    }
    built(&file, &[]);
    (
        by(&mut file, "first gap")["text"],
        by(&mut file, "first gap")["value"],
    ) = (json!(".755"), json!(0.755));
    asked(&file, &["do not add up"]);
}

#[test]
fn the_middle_of_a_round_is_one_radius_below_the_total_height() {
    let mut file = shop();
    without(&mut file, &["middle height"]);
    let total = by(&mut file, "total height");
    total["words"] = json!(null);
    total.as_object_mut().unwrap().remove("role");
    built(
        &file,
        &["one radius, radius_1 (R.25 in), from the outer end of the part that it touches"],
    );
    // With a flat place beside the round at the same height nobody knows which of them has it.
    let edges = edges(&mut file)["lines"].as_array_mut().unwrap();
    edges.push(json!([310.0, 516.0, 330.0, 516.0]));
    asked(&file, &[]);
}

/// The depth of the counterbore stands only at its own dimension line, in the section.
fn depth_in_section() -> Value {
    let mut file = shop();
    without(&mut file, &["depth"]);
    by(&mut file, "wide end")["words"] = json!(null);
    asked(&file, &["neither THRU nor has a depth"]);
    size(
        &mut file,
        "length",
        0.25,
        &[[930.0, 606.0], [930.0, 624.0]],
        None,
    );
    let last = file["dimensions"].as_array_mut().unwrap();
    let last = last.last_mut().unwrap();
    (last["unit"], last["text"]) = (json!("inch"), json!(".25"));
    file
}

#[test]
fn a_depth_at_its_own_dimension_line_is_the_one_of_its_hole() {
    let mut file = depth_in_section();
    built(&file, &["hole_3_depth (.25 in) deep"]);
    // Another hole at the same height of the view from above can be the one that the section shows. It stands where the two
    // windows at the right are.
    let edges = edges(&mut file);
    edges["lines"].as_array_mut().unwrap().retain(|l| {
        let inside = |i: usize| (440.0..507.0).contains(&l[i].as_f64().unwrap());
        let high = |i: usize| (229.0..339.0).contains(&l[i].as_f64().unwrap());
        !(inside(0) && inside(2) && high(1) && high(3))
    });
    let round = json!([470.0, 284.0, 30.0, 0, TAU]);
    edges["arcs"].as_array_mut().unwrap().push(round);
    size(
        &mut file,
        "diameter",
        60.0 / 72.0,
        &[[500.0, 284.0], [470.0, 314.0], [440.0, 284.0]],
        Some("THRU"),
    );
    let ends = [[190.0, 100.0], [470.0, 100.0]];
    size(&mut file, "length", 280.0 / 72.0, &ends, None);
    let all = file["dimensions"].as_array_mut().unwrap();
    for new in all.iter_mut().rev().take(2) {
        new["unit"] = json!("inch");
    }
    asked(&file, &["neither THRU nor has a depth"]);
}

/// The two ribs at each side are one broad rib, and the section shows it behind the hole.
fn one_broad_rib(file: &mut Value) {
    let lines = edges(file)["lines"].as_array_mut().unwrap();
    let is = |l: &Value, all: &[[f64; 4]]| {
        let at = |i: usize| l[i].as_f64().unwrap();
        let same = |a: &[f64; 4], o: [usize; 4]| (0..4).all(|i| (a[i] - at(o[i])).abs() < 0.02);
        all.iter()
            .any(|a| same(a, [0, 1, 2, 3]) || same(a, [2, 3, 0, 1]))
    };
    // In the view from above and in the section: what lies between the two ribs goes.
    let mut gone = vec![[780.0, 516.0, 780.0, 606.0], [816.0, 606.0, 816.0, 516.0]];
    for (a, b) in [(234.64, 298.0), (442.0, 505.36)] {
        gone.extend([302.0, 266.0].map(|y| [a, y, b, y]));
    }
    let before = lines.len();
    lines.retain(|l| !is(l, &gone));
    assert_eq!(before - lines.len(), 6);
    for x in [234.64, 298.0, 442.0, 505.36] {
        lines.push(json!([x, 302.0, x, 266.0]));
    }
    lines.push(json!([780.0, 516.0, 816.0, 516.0]));
    let ends = [[744.0, 684.0], [852.0, 684.0]];
    size(file, "length", 1.5, &ends, None);
    let all = file["dimensions"].as_array_mut().unwrap();
    all.last_mut().unwrap()["unit"] = json!("inch");
    without(file, &["rib", "slot", "other rib"]);
}

#[test]
fn the_depth_begins_at_the_face_and_not_at_a_rib_behind_the_hole() {
    let mut file = shop();
    one_broad_rib(&mut file);
    built(&file, &["hole_3_depth (.25 in deep) deep"]);
    let mut file = depth_in_section();
    one_broad_rib(&mut file);
    built(&file, &["hole_3_depth (.25 in) deep"]);
}

/// The section is cut so many points beside the middle of the hole: its walls stand closer together.
fn cut_beside(file: &mut Value, off: f64) {
    let lines = edges(file)["lines"].as_array_mut().unwrap();
    let mut moved = 0;
    for l in lines.iter_mut() {
        for i in [0, 2] {
            let (x, y) = (l[i].as_f64().unwrap(), l[i + 1].as_f64().unwrap());
            let half = (x - 798.0_f64).abs();
            for r in [27.0, 14.616] {
                if (half - r).abs() < 0.01 && y > 600.0 {
                    let new = f64::sqrt(r * r - off * off);
                    l[i] = json!(798.0 + (x - 798.0).signum() * new);
                    moved += 1;
                }
            }
        }
    }
    assert_eq!(moved, 10);
}

#[test]
fn a_section_can_be_cut_beside_the_middle_of_a_hole() {
    for off in [0.0, 4.0, 8.0] {
        for mut file in [shop(), depth_in_section()] {
            cut_beside(&mut file, off);
            built(&file, &["hole_3_depth"]);
            let (kept, _) = open(&file, &[]);
            let Part::Can(plan) = &kept.part else {
                panic!("a plan")
            };
            // The middle is 2.5 in from the left end.
            let at = plan.sheet.section.unwrap().at / 25.4 - 2.5;
            assert!((at.abs() * 72.0 - off).abs() < 1.0, "{off}: {at}");
        }
    }
    // One wall that is not as far from the middle as the other is no cut through a hole.
    let mut file = shop();
    cut_beside(&mut file, 8.0);
    for l in edges(&mut file)["lines"].as_array_mut().unwrap() {
        for i in [0, 2] {
            if (l[i].as_f64().unwrap() - 810.232).abs() < 0.01 {
                l[i] = json!(806.0);
            }
        }
    }
    asked(&file, &[]);
}

#[test]
fn a_sheet_without_hidden_lines_says_what_that_means() {
    let words = "the drawing shows no hidden lines";
    let mut file = shop();
    assert!(!told(&file).contains(words));
    let all = file["drawing"]["lines"].as_array_mut().unwrap();
    all.retain(|g| g["dash"] != "dash");
    built(&file, &["Assumed: ", words]);
}
