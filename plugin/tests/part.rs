//! What the plugin says about the part before anything is built. The building itself is tested in SolidCraft:
//! ci/builds.py, and tools/roundtrip/by_plugin.py.
//! Provenance: original code.

mod common;

use common::{made, open, plate};
use pdf2sc_plugin::design::Parameter;
use pdf2sc_plugin::part::{self, Part};
use pdf2sc_plugin::{panel, table};
use serde_json::{Value, json};

fn with_lines() -> Value {
    serde_json::from_str(include_str!(
        "../../format/examples/plate-with-lines.pdf2sc.json"
    ))
    .unwrap()
}

/// What the panel says about the part of this file, in an empty design.
fn told(file: &Value) -> String {
    let (kept, rows) = open(file, &[]);
    part::lines(&kept, &rows).join("\n")
}

fn change(by: impl Fn(&mut Value)) -> String {
    let mut file = with_lines();
    by(&mut file);
    told(&file)
}

#[test]
fn the_panel_says_what_will_be_built_with_the_names_of_the_parameters() {
    let text = told(&with_lines());
    for words in [
        "Will be built: a plate of total_width (64 mm) x total_height (48 mm) x total_depth (14 mm)",
        "hole 1: hole_1_diameter (Ø5.5 mm), through",
        "hole 2: hole_2_diameter (Ø22 mm), hole_2_depth (9 mm deep) deep",
        "Press Build the part",
    ] {
        assert!(text.contains(words), "{words}: {text}");
    }
}

#[test]
fn a_name_of_the_person_wins_over_what_the_size_is_on_the_part() {
    let mut file = with_lines();
    file["dimensions"][8]["name"] = json!("plate length");
    let (mut kept, rows) = open(&file, &[]);
    assert_eq!(rows[8].name, "plate_length");
    table::rename(&mut kept, &[], "d9", "len").unwrap();
    let rows = table::rows(&kept, &[]);
    assert!(part::lines(&kept, &rows)[0].contains("a plate of len (64 mm)"));
}

#[test]
fn the_other_projection_is_never_the_same_part_without_a_word() {
    let third = told(&with_lines());
    let first = change(|f| f["drawing"]["projection"] = json!("first"));
    let open = change(|f| f["drawing"]["projection"] = json!(null));
    assert!(third.starts_with("Will be built"));
    assert_ne!(third, first);
    assert!(
        open.contains("does not name its projection") && open.contains("step 1"),
        "{open}"
    );
}

#[test]
fn a_refusal_names_the_size_and_what_to_do() {
    type Change = fn(&mut Value);
    let cases: [(Change, &str); 9] = [
        (
            |f| f["drawing"]["lines"] = json!(null),
            "no lines of the drawing",
        ),
        (
            |f| f["dimensions"][0]["confirmed"] = json!(false),
            "nobody has confirmed (length_1 (14 mm)). Confirm it",
        ),
        (
            |f| f["dimensions"][0]["points"] = json!([]),
            "without a place on the drawing (length_1 (14 mm))",
        ),
        (
            |f| {
                f["dimensions"][0]["value"] = json!(null);
                f["dimensions"][0]["confirmed"] = json!(false);
            },
            "a size without a number (length_1",
        ),
        (
            |f| {
                f["dimensions"][3]["words"] = json!(null);
                // Its hidden walls end inside of the plate: with whole ones the sheet shows that it goes through.
                let all = f["drawing"]["lines"].as_array_mut().unwrap();
                let hidden = all.iter_mut().find(|l| l["dash"] == "dash").unwrap();
                for line in hidden["lines"].as_array_mut().unwrap() {
                    if line[0].as_f64().unwrap() > 700.0 {
                        line[3] = json!(130.0);
                    }
                }
            },
            "neither THRU nor has a depth (diameter_2 (Ø5.5 mm); a line in the view from above ends inside the part there). Does it go through, or how deep is it?",
        ),
        (
            |f| f["dimensions"][9]["belongs_to"] = json!(null),
            "a depth that belongs to no hole",
        ),
        (
            |f| f["dimensions"][9]["text"] = json!("DEEP"),
            "a depth that is no plain number",
        ),
        (
            |f| {
                let mut more = f["dimensions"][9].clone();
                (more["id"], more["key"]) = (json!("d11"), json!("00000000000000ff"));
                more["text"] = json!("7 DEEP");
                f["dimensions"].as_array_mut().unwrap().push(more);
            },
            "two depths for one hole (diameter_1 (Ø22 mm))",
        ),
        (
            |f| f["drawing"]["turn"] = json!(10),
            "does not lie straight",
        ),
    ];
    for (by, words) in cases {
        let text = change(by);
        assert!(
            text.starts_with("The part cannot be built: ") && text.contains(words),
            "{words}: {text}"
        );
    }
    assert!(told(&plate()).contains("no lines of the drawing in the file"));
}

#[test]
fn a_size_that_is_not_ticked_and_not_in_the_design_holds_the_part_back() {
    let file = with_lines();
    let (mut kept, _) = open(&file, &[]);
    table::tick(&mut kept, &[], "d9").unwrap();
    let rows = table::rows(&kept, &[]);
    let Part::Can(plan) = &kept.part else {
        panic!("a plan")
    };
    let why = part::ready(plan, &rows).unwrap_err();
    assert!(
        why.contains("needs 1 size that is not ticked: total_width"),
        "{why}"
    );
    // All in the design: ready. One with another value there: not.
    let mut design = made(&file);
    let (kept, rows) = open(&file, &design);
    let Part::Can(plan) = &kept.part else {
        panic!("a plan")
    };
    assert_eq!(part::ready(plan, &rows), Ok(()));
    let i = design.iter().position(|p| p.name == "total_width").unwrap();
    let p = &design[i];
    design[i] = Parameter::new(&p.name, "70 mm", Some(70.0), &p.unit, p.comment(), true);
    let (kept, rows) = open(&file, &design);
    assert!(part::lines(&kept, &rows).join(" ").contains("total_width"));
    let Part::Can(plan) = &kept.part else {
        panic!("a plan")
    };
    assert!(part::ready(plan, &rows).is_err());
}

#[test]
fn a_depth_is_a_parameter_that_says_so() {
    let file = with_lines();
    let design = made(&file);
    let depth = design.iter().find(|p| p.name == "hole_2_depth").unwrap();
    assert_eq!(depth.expression, "9 mm");
    assert!(
        depth.comment().contains(": a depth, "),
        "{}",
        depth.comment()
    );
    let hole = design.iter().find(|p| p.name == "hole_1_diameter").unwrap();
    assert!(hole.comment().contains("with \"THRU\" beside it"));
    let (_, rows) = open(&file, &design);
    assert!(rows.iter().all(|r| r.settled), "found again");
}

#[test]
fn the_body_has_a_name_of_its_own_and_says_from_which_drawing_it_is() {
    let mut file = with_lines();
    file["drawing"]["file_name"] = json!("own.pdf");
    let (kept, _) = open(&file, &[]);
    assert_eq!(part::body_name(&kept, &[]), "Part from own.pdf");
    let used = ["Part from own.pdf".into(), "Part from own.pdf 2".into()];
    assert_eq!(part::body_name(&kept, &used), "Part from own.pdf 3");
    file["drawing"]["title_block"]["part_name"] = json!("COVER {1} @body \"x\"");
    let (kept, _) = open(&file, &[]);
    let name = part::body_name(&kept, &[]);
    assert!(
        name.ends_with(", from own.pdf") && !name.contains(['{', '@', '"']),
        "{name}"
    );
}

#[test]
fn too_much_for_one_click_is_said() {
    let (mut kept, _) = open(&with_lines(), &[]);
    let Part::Can(plan) = &mut kept.part else {
        panic!("a plan")
    };
    assert_eq!(part::room(plan, 10), Ok(()));
    assert!(
        part::room(plan, 220)
            .unwrap_err()
            .contains("Make parameters first")
    );
    let step = plan.steps[0].clone();
    plan.steps.resize(300, step);
    assert!(
        part::room(plan, 0)
            .unwrap_err()
            .contains("cannot be built: it needs")
    );
}

#[test]
fn the_status_speaks_of_building_only_when_there_is_a_part() {
    let (kept, rows) = open(&with_lines(), &[]);
    assert!(panel::opened(&rows, &kept, None).contains("Build the part, which makes them too."));
    let (kept, rows) = open(&plate(), &[]);
    assert!(!panel::opened(&rows, &kept, None).contains("Build the part"));
}

/// The example with one more line across the front view, in this width.
fn one_more_line(width: f64) -> String {
    change(|f| {
        let line =
            json!({"width": width, "dash": "none", "lines": [[430, 230, 500, 230]], "arcs": []});
        f["drawing"]["lines"].as_array_mut().unwrap().push(line);
    })
}

#[test]
fn a_line_inside_of_a_view_is_never_passed_over_without_a_word() {
    // As wide as the edges, but in a group of its own: it is an edge.
    let text = one_more_line(1.42);
    assert!(text.starts_with("The part cannot be built: "), "{text}");
    // In another width it could be a leader, or an edge of another program.
    let text = one_more_line(0.5);
    let words = "; 1 line inside of the front view, in another width than its edges (if it is an edge, this is not the whole part).";
    assert!(
        text.starts_with("Will be built") && text.contains(words),
        "{text}"
    );
    assert!(!told(&with_lines()).contains("another width"));
}
