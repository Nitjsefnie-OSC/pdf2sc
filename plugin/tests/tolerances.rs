//! What the plugin plans and says about tolerances (#57). What SolidCraft then has on its dimensions is tested there:
//! tools/roundtrip/test_precision.py.
//! Provenance: original code.

mod common;

use common::sheet::pin;
use common::{made, open, set, told};
use pdf2sc_plugin::build::plan::Plan;
use pdf2sc_plugin::holds::Whole;
use pdf2sc_plugin::part::{self, Part};
use pdf2sc_plugin::table;
use pdf2sc_plugin::tolerated::old_parts;
use serde_json::{Value, json};

const HOLE: usize = 1; // Ø22, 9 deep
const THROUGH: usize = 3; // Ø5.5 THRU
const WIDTH: usize = 8; // 64
const THICK: usize = 0; // 14

fn with(changes: &[(usize, Value)]) -> Value {
    let text = include_str!("../../format/examples/plate-with-lines.pdf2sc.json");
    let mut file: Value = serde_json::from_str(text).unwrap();
    for (i, fields) in changes {
        set(&mut file["dimensions"][*i], fields.clone());
    }
    file
}

fn plan_of<T>(file: &Value, see: impl Fn(&Plan, String) -> T) -> T {
    let (kept, rows) = open(file, &[]);
    let Part::Can(plan) = &kept.part else {
        panic!("{}", part::lines(&kept, &rows).join("\n"))
    };
    see(plan, part::lines(&kept, &rows).join("\n"))
}

fn tolerance(upper: f64, lower: f64) -> Value {
    json!({"tolerance": {"upper": upper, "lower": lower}})
}

#[test]
fn each_tolerance_is_set_or_said_to_be_only_a_note() {
    let file = with(&[
        (THROUGH, tolerance(0.1, -0.05)),
        (WIDTH, tolerance(0.2, -0.2)),
        (THICK, tolerance(0.3, -0.3)),
    ]);
    plan_of(&file, |plan, text| {
        assert_eq!(plan.tolerated, [THROUGH, WIDTH]);
        for words in [
            "On the dimensions in the sketches: hole_1_diameter (Ø5.5 mm +0.1 -0.05), total_width (64 mm ±0.2).",
            "Only in the comment of the parameter, because no dimension of a sketch carries it: total_depth (14 mm ±0.3).",
            "The part has each size as it is written, not the middle of its limits: hole_1_diameter (Ø5.5 mm +0.1 -0.05) is not in the middle of its limits 5.45 mm and 5.6 mm.",
        ] {
            assert!(text.contains(words), "{words}: {text}");
        }
    });
}

#[test]
fn a_part_without_tolerances_is_built_as_before() {
    plan_of(&with(&[]), |plan, text| {
        assert!(!text.contains("olerance"), "{text}");
        assert!(
            plan.steps
                .iter()
                .all(|s| !s.0.starts_with("sketch.dimension"))
        );
    });
}

#[test]
fn a_tolerance_changes_no_number_of_the_part() {
    let numbers = |plan: &Plan| {
        let mut out: Vec<(String, Value)> = plan.steps.clone();
        out.retain(|s| s.0.starts_with("solid.") || s.0 == "sketch.circle.center");
        for (_, args) in &mut out {
            args.as_object_mut().unwrap().remove("center");
        }
        out
    };
    let limits = with(&[
        (THROUGH, tolerance(0.0, -0.3)),
        (WIDTH, tolerance(2.0, 1.0)),
    ]);
    let plain = plan_of(&with(&[]), |plan, _| numbers(plan));
    plan_of(&limits, |plan, text| {
        assert_eq!(numbers(plan), plain);
        for words in [
            "is at its upper limit, the lower one is 5.2 mm",
            "is outside of its limits 65 mm and 66 mm",
        ] {
            assert!(text.contains(words), "{words}: {text}");
        }
    });
}

#[test]
fn a_fit_is_one_of_solidcraft_and_numbers_go_before_it() {
    let file = with(&[(THROUGH, json!({"words": "THRU H7"}))]);
    plan_of(&file, |plan, text| {
        let step = plan
            .steps
            .iter()
            .find(|s| s.0 == "sketch.dimension_tolerance")
            .unwrap();
        assert_eq!(step.1["tolerance"], json!({"fit": "H7"}));
        assert!(text.contains("hole_1_diameter (Ø5.5 mm) H7"), "{text}");
    });
    let mut fields = tolerance(0.012, 0.0);
    fields["words"] = json!("THRU H7");
    plan_of(&with(&[(THROUGH, fields)]), |plan, _| {
        let step = plan
            .steps
            .iter()
            .find(|s| s.0 == "sketch.dimension_tolerance")
            .unwrap();
        assert_eq!(step.1["tolerance"]["plus"], json!(0.012));
    });
}

#[test]
fn a_size_for_reference_gets_no_tolerance() {
    let mut fields = tolerance(0.1, -0.1);
    fields["words"] = json!("THRU, for reference");
    plan_of(&with(&[(THROUGH, fields)]), |plan, text| {
        let step = plan
            .steps
            .iter()
            .find(|s| s.0 == "sketch.dimension_tolerance")
            .unwrap();
        assert_eq!(step.1["role"], "auxiliary");
        assert_eq!(step.1["tolerance"], Value::Null);
        assert!(
            text.contains("for reference, without a tolerance"),
            "{text}"
        );
    });
}

#[test]
fn an_inch_becomes_millimeters_before_solidcraft_is_asked() {
    let mut file = with(&[(THROUGH, tolerance(0.005, -0.003))]);
    file["drawing"]["unit"] = json!("inch");
    for d in file["dimensions"].as_array_mut().unwrap() {
        if d["unit"] == "mm" {
            d["unit"] = json!("inch");
        }
    }
    plan_of(&file, |plan, _| {
        let step = plan
            .steps
            .iter()
            .find(|s| s.0 == "sketch.dimension_tolerance")
            .unwrap();
        let n = |key: &str| step.1["tolerance"][key].as_f64().unwrap();
        assert!((n("plus") - 0.127).abs() < 1e-12 && (n("minus") - 0.0762).abs() < 1e-12);
    });
}

#[test]
fn a_tolerance_that_nobody_can_measure_by_is_a_note() {
    plan_of(&with(&[(THROUGH, tolerance(0.0, 0.0))]), |plan, text| {
        assert!(plan.tolerated.is_empty());
        assert!(
            text.contains("Only in the comment") && text.contains("hole_1_diameter"),
            "{text}"
        );
    });
}

#[test]
fn a_part_from_before_is_spoken_of_when_a_tolerance_changes_or_goes() {
    let before = made(&with(&[(HOLE, tolerance(0.1, -0.1))]));
    for (now, speaks) in [
        (with(&[(HOLE, tolerance(0.2, -0.2))]), true),
        (with(&[]), true),
        (with(&[(HOLE, tolerance(0.1, -0.1))]), false),
        (with(&[(WIDTH, json!({"role": "basic"}))]), true),
    ] {
        let (mut kept, rows) = open(&now, &before);
        for row in rows.iter().filter(|r| r.call.is_some() && !r.ticked) {
            table::tick(&mut kept, &before, &row.id).unwrap();
        }
        let calls = table::calls(&mut kept, &before).unwrap_or_default();
        assert_eq!(!old_parts(&calls, &before).is_empty(), speaks);
    }
    // A new parameter has no part from before.
    let (mut kept, _) = open(&with(&[(HOLE, tolerance(0.1, -0.1))]), &[]);
    let calls = table::calls(&mut kept, &[]).unwrap();
    assert_eq!(old_parts(&calls, &[]), "");
}

fn steps(plan: &Plan) -> Vec<&Value> {
    let mine = plan.steps.iter();
    mine.filter(|s| s.0 == "sketch.dimension_tolerance")
        .map(|s| &s.1)
        .collect()
}

fn with_general(from: &str, changes: &[(usize, Value)]) -> Value {
    let mut file = with(changes);
    file["drawing"]["general_tolerance"] = json!({"from": from, "text": "ALL ±0.3", "standard": null,
        "rules": [{"for": "all", "places": null, "upper": 0.3, "lower": -0.3}]});
    file
}

#[test]
fn a_size_without_its_own_gets_the_general_tolerance_and_it_is_called_so() {
    let file = with_general("drawing", &[(WIDTH, tolerance(0.05, -0.05))]);
    plan_of(&file, |plan, text| {
        let plus = |size: usize| {
            let mine = steps(plan).into_iter().find(|a| a["size"] == size);
            mine.map(|a| a["tolerance"]["plus"].clone())
        };
        assert_eq!(plus(WIDTH), Some(json!(0.05)), "its own wins");
        assert_eq!(plus(THROUGH), Some(json!(0.3)));
        for words in [
            "hole_1_diameter (Ø5.5 mm) general tolerance ±0.3 mm of the drawing",
            "total_width (64 mm ±0.05)",
        ] {
            assert!(text.contains(words), "{words}: {text}");
        }
        assert!(!text.contains("ASSUMED"), "{text}");
    });
}

#[test]
fn an_assumed_one_is_called_assumed_before_it_is_set() {
    plan_of(&with_general("assumed", &[]), |plan, text| {
        assert!(plan.tolerated.contains(&THROUGH));
        let words =
            "hole_1_diameter (Ø5.5 mm) ASSUMED general tolerance ±0.3 mm, not on the drawing";
        assert!(text.contains(words), "{text}");
    });
}

#[test]
fn a_basic_size_is_exact_and_one_for_reference_is_auxiliary() {
    let role = |name: &str| json!({ "role": name });
    let file = with_general(
        "drawing",
        &[(WIDTH, role("basic")), (THROUGH, role("reference"))],
    );
    plan_of(&file, |plan, text| {
        for (size, role) in [(WIDTH, "exact"), (THROUGH, "auxiliary")] {
            let all = steps(plan);
            let step = all.iter().find(|a| a["size"] == size).unwrap();
            assert_eq!(
                (&step["role"], &step["tolerance"]),
                (&json!(role), &Value::Null)
            );
        }
        for words in [
            "total_width (64 mm) basic, without a tolerance",
            "hole_1_diameter (Ø5.5 mm) for reference, without a tolerance",
        ] {
            assert!(text.contains(words), "{words}: {text}");
        }
    });
}

#[test]
fn a_size_that_the_general_tolerance_does_not_cover_is_named() {
    let mut file = with_general("drawing", &[]);
    file["drawing"]["general_tolerance"]["rules"] =
        json!([{"for": "decimals", "places": 1, "upper": 0.1, "lower": -0.1}]);
    plan_of(&file, |plan, text| {
        assert!(plan.tolerated.contains(&THROUGH) && !plan.tolerated.contains(&WIDTH));
        let words = "total_width (64 mm): none is given for sizes with no decimals";
        assert!(
            text.contains("Without any tolerance: ") && text.contains(words),
            "{text}"
        );
    });
}

/// What the comments of the parameters say, one line for each.
fn comments(file: &Value) -> Vec<String> {
    made(file).iter().map(|p| p.comment().into()).collect()
}

const DEPTH: usize = 9; // the note "x 9 DEEP" at the Ø22

#[test]
fn the_depth_of_a_hole_gets_the_general_tolerance_too() {
    let general = "general tolerance ±0.3 mm of the drawing";
    let depth = |file: &Value| {
        let all = comments(file);
        let mine = all
            .iter()
            .find(|c| c.contains("9 DEEP") || c.contains("\"9"));
        mine.cloned().unwrap_or_else(|| panic!("{all:?}"))
    };
    let file = with_general("drawing", &[]);
    assert!(depth(&file).contains(general), "{}", depth(&file));
    plan_of(&file, |plan, text| {
        assert!(!plan.tolerated.contains(&DEPTH));
        let (_, notes) = text
            .split_once("no dimension of a sketch carries it: ")
            .unwrap();
        assert!(notes.contains(&format!("(9 mm deep) {general}")), "{text}");
    });
    // Its number is not in the unit of the drawing, so no limit fits it.
    let inches = with_general("drawing", &[(DEPTH, json!({"text": "x 9 inch DEEP"}))]);
    let (kept, _) = open(&inches, &[]);
    assert!(matches!(kept.sizes[DEPTH].general, Some(Whole::None(_))));
}

#[test]
fn a_chamfer_gets_the_general_tolerance_of_the_drawing_but_not_the_table_of_iso_2768() {
    let all = json!([{"for": "all", "places": null, "upper": 0.3, "lower": -0.3}]);
    for (standard, rules, words) in [
        (
            json!(null),
            all,
            "chamfer (2 mm) general tolerance ±0.3 mm of the drawing",
        ),
        (
            json!("ISO 2768-m"),
            json!([]),
            "chamfer (2 mm): ISO 2768-m has a table of its own for chamfers: look it up there",
        ),
    ] {
        let mut file = pin(Some("2 X 45°")).file();
        file["drawing"]["general_tolerance"] =
            json!({"from": "drawing", "text": "as drawn", "standard": standard, "rules": rules});
        let text = told(&file);
        assert!(text.contains(words), "{words}: {text}");
    }
}

#[test]
fn a_role_and_a_tolerance_do_not_contradict_each_other_in_the_comment() {
    for (role, what) in [
        ("basic", "a basic size"),
        ("reference", "only for reference"),
    ] {
        let mut fields = tolerance(0.1, -0.1);
        fields["role"] = json!(role);
        let all = comments(&with(&[(WIDTH, fields)])).join("\n");
        let words = format!("{what}: its tolerance ±0.1 mm does not count");
        assert!(all.contains(&words), "{all}");
        assert!(!all.contains("without a tolerance"), "{all}");
    }
}

#[test]
fn bsc_in_small_letters_is_a_basic_size() {
    for words in ["BSC", "bsc", "Basic", "bsc."] {
        let mut fields = tolerance(0.1, -0.1);
        fields["words"] = json!(words);
        plan_of(&with(&[(WIDTH, fields)]), |plan, text| {
            let all = steps(plan);
            let step = all.iter().find(|a| a["size"] == WIDTH).unwrap();
            let got = (&step["role"], &step["tolerance"]);
            assert_eq!(got, (&json!("exact"), &Value::Null), "{words}: {text}");
        });
    }
}

#[test]
fn a_tolerance_left_off_for_a_shorter_plan_is_said_to_be_so() {
    let (mut kept, rows) = open(&with_general("drawing", &[]), &[]);
    let Part::Can(plan) = &mut kept.part else {
        panic!("no part")
    };
    assert!(plan.left_off.is_empty());
    plan.tolerated.retain(|i| *i != WIDTH);
    plan.left_off.push(WIDTH);
    let text = part::lines(&kept, &rows).join("\n");
    let words =
        "because with it on a dimension too the plan would be too long: total_width (64 mm)";
    assert!(text.contains(words), "{text}");
}

#[test]
fn a_role_that_a_person_chose_stands_in_the_comment_and_an_old_part_is_spoken_of() {
    let before = made(&with(&[]));
    for (role, words) in [
        ("basic", "a basic size, without a tolerance"),
        ("reference", "only for reference, without a tolerance"),
    ] {
        let now = with(&[(WIDTH, json!({ "role": role }))]);
        let comments: Vec<String> = made(&now).iter().map(|p| p.comment().into()).collect();
        assert_eq!(comments.iter().filter(|c| c.contains(words)).count(), 1);
        let (mut kept, rows) = open(&now, &before);
        for row in rows.iter().filter(|r| r.call.is_some() && !r.ticked) {
            table::tick(&mut kept, &before, &row.id).unwrap();
        }
        let calls = table::calls(&mut kept, &before).unwrap();
        assert!(!old_parts(&calls, &before).is_empty(), "{role}");
    }
}
