//! What must not happen in silence: a size taken for another one, a name dropped, a size left out. The
//! same on a real design is in ci/again.py. Provenance: original code.

mod common;

use common::{made, make, old_plate, open, plate, set};
use pdf2sc_plugin::design::Parameter;
use pdf2sc_plugin::{panel, table};
use serde_json::{Value, json};

/// The plate with its third mark deleted and another one set, which gets the same id.
fn slot(mut file: Value) -> Value {
    set(
        &mut file["dimensions"][2],
        json!({"name": "slot width", "points": [[200, 220], [220, 220]]}),
    );
    if file["dimensions"][2].get("key").is_some() {
        file["dimensions"][2]["key"] = json!("0123456789abcdef");
    }
    file
}

#[test]
fn a_new_mark_with_the_id_of_a_deleted_one_is_a_new_size() {
    let design = made(&plate());
    let (mut kept, rows) = open(&slot(plate()), &design);
    assert_eq!(
        (rows[2].name.as_str(), rows[2].ticked),
        ("slot_width", false)
    );
    let why = "The design has plate_thickness (10 mm) from this page, and the file does not have it any more.";
    assert!(rows[2].remark.contains(why), "{}", rows[2].remark);
    assert!(rows[4].gone && rows[4].name == "plate_thickness");
    table::tick(&mut kept, &design, "d3").unwrap();
    let design = make(&mut kept, &design);
    assert_eq!(design.len(), 4);
    assert_eq!(design[2].name, "plate_thickness");
}

#[test]
fn without_a_key_the_person_chooses_between_the_same_and_a_new_size() {
    let design = made(&old_plate());
    let (mut kept, rows) = open(&slot(old_plate()), &design);
    let r = &rows[2];
    assert_eq!((r.name.as_str(), r.ticked), ("slot_width", false));
    assert_eq!(r.design, "plate_thickness: 10 mm");
    assert!(
        r.remark
            .contains("plate_thickness in the design may be this size")
    );
    assert!(r.call.is_some() && !r.settled);
    // A new one: the old one stays as it is, and is listed.
    table::rename(&mut kept, &design, "d3", "slot_width").unwrap();
    let rows = table::rows(&kept, &design);
    assert!(rows[4].gone && rows[4].name == "plate_thickness");
    table::tick(&mut kept, &design, "d3").unwrap();
    let both = make(&mut kept, &design);
    assert_eq!((both.len(), both[2].name.as_str()), (4, "plate_thickness"));
    // Opened again, the row leads to the parameter that was made from it.
    let (_, rows) = open(&slot(old_plate()), &both);
    assert_eq!(rows[2].design, "10 mm");
    // The same one: a tick changes the comment of the old one.
    let (mut kept, _) = open(&slot(old_plate()), &design);
    table::tick(&mut kept, &design, "d3").unwrap();
    let same = make(&mut kept, &design);
    assert_eq!(same.len(), 3);
    assert!(same[2].comment().contains("named \"slot width\""));
}

#[test]
fn two_unnamed_marks_with_one_id_and_one_number_are_not_taken_as_one() {
    let mut file = old_plate();
    file["dimensions"][2]["name"] = json!(null);
    let (_, rows) = open(&file, &made(&file));
    assert!(!rows[2].settled && rows[2].remark.contains("may be this size"));
    assert!(!rows[2].remark.contains("In the design already"));
}

#[test]
fn a_file_that_got_its_keys_later_asks_once() {
    let design = made(&old_plate());
    let (mut kept, rows) = open(&plate(), &design);
    assert!(rows.iter().all(|r| !r.ticked));
    table::tick(&mut kept, &design, "d1").unwrap();
    let design = make(&mut kept, &design);
    let (_, rows) = open(&plate(), &design);
    assert!(rows[0].settled && !rows[2].settled);
}

#[test]
fn another_page_of_the_same_drawing_is_another_size() {
    let mut one = plate();
    one["drawing"]["page"]["of"] = json!(2);
    let design = made(&one);
    for keyed in [true, false] {
        let mut two = if keyed { plate() } else { old_plate() };
        set(&mut two["drawing"]["page"], json!({"number": 2, "of": 2}));
        two["dimensions"].as_array_mut().unwrap().truncate(1);
        set(
            &mut two["dimensions"][0],
            json!({"name": "shaft length", "text": "77", "value": 77, "points": [[100, 400], [254, 400]]}),
        );
        if keyed {
            two["dimensions"][0]["key"] = json!("0123456789abcdef");
        }
        let (mut kept, rows) = open(&two, &design);
        assert_eq!(rows.len(), 1, "the sizes of page 1 are not missing here");
        assert_eq!(
            (rows[0].name.as_str(), rows[0].ticked),
            ("shaft_length", true)
        );
        assert!(kept.about.contains("page 2 of 2"));
        assert_eq!(make(&mut kept, &design)[0].expression, "120 mm");
    }
}

#[test]
fn a_mark_that_was_set_again_does_not_get_a_second_parameter_by_itself() {
    let design = made(&plate());
    let mut file = plate();
    set(
        &mut file["dimensions"][0],
        json!({"key": "0123456789abcdef"}),
    );
    let (kept, rows) = open(&file, &design);
    assert_eq!(
        (rows[0].name.as_str(), rows[0].ticked),
        ("plate_length_2", false)
    );
    assert!(
        rows[0]
            .remark
            .contains("The design has plate_length already (120 mm)")
    );
    let status = panel::opened(&rows, &kept, Some("a.json"));
    assert!(
        status.contains("1 size in the design, but not in this file"),
        "{status}"
    );
}

#[test]
fn a_parameter_from_another_drawing_is_named_as_such() {
    let mut other = plate();
    set(
        &mut other["drawing"],
        json!({"sha256": "b".repeat(64), "file_name": "other.pdf"}),
    );
    for d in other["dimensions"].as_array_mut().unwrap() {
        d.as_object_mut().unwrap().remove("key");
    }
    let (kept, rows) = open(&other, &made(&plate()));
    for r in &rows[..3] {
        let words = ["from another drawing", "from cover-plate.pdf"];
        assert!(words.iter().all(|w| r.remark.contains(w)), "{}", r.remark);
        assert!(!r.ticked && !r.settled);
    }
    let status = panel::opened(&rows, &kept, None);
    assert!(status.contains("3 sizes not as in the design"), "{status}");
}

#[test]
fn a_name_that_changed_in_the_file_is_shown() {
    let design = made(&plate());
    let mut file = plate();
    file["dimensions"][0]["name"] = json!("Length over all");
    file["dimensions"][1]["name"] = json!("hole 1.5 (deep)");
    let (_, rows) = open(&file, &design);
    assert!(
        rows[0]
            .remark
            .contains("The file calls it \"Length over all\".")
    );
    let (_, rows) = open(&file, &[]);
    assert!(!rows[0].renamed, "{}", rows[0].remark);
    assert!(rows[1].renamed && rows[1].remark.contains("\"hole 1.5 (deep)\""));
}

#[test]
fn a_new_name_is_no_look_at_the_number() {
    let mut file = plate();
    file["dimensions"][0]["doubtful"] = json!(true);
    let (mut kept, _) = open(&file, &[]);
    let told = table::rename(&mut kept, &[], "d1", "len").unwrap();
    assert_eq!(
        told,
        "plate_length is now len. It is not ticked: double-click it if you want it."
    );
    let told = table::rename(&mut kept, &[], "d2", "hole").unwrap();
    assert_eq!(told, "hole_diameter is now hole. It is ticked.");
    table::tick(&mut kept, &[], "d3").unwrap();
    table::rename(&mut kept, &[], "d3", "thick").unwrap();
    assert_eq!(table::calls(&mut kept, &[]).unwrap().len(), 1);
}

#[test]
fn a_tick_to_change_a_parameter_is_no_tick_for_a_new_one() {
    let design = made(&old_plate());
    let (mut kept, _) = open(&slot(old_plate()), &design);
    table::tick(&mut kept, &design, "d3").unwrap();
    table::rename(&mut kept, &design, "d3", "slot").unwrap();
    assert!(table::calls(&mut kept, &design).is_err());
}

#[test]
fn the_status_does_not_count_what_was_just_made() {
    let mine = Parameter::new("plate_length", "50 mm", Some(50.0), "mm", "", true);
    let (mut kept, _) = open(&old_plate(), std::slice::from_ref(&mine));
    let calls = table::calls(&mut kept, std::slice::from_ref(&mine)).unwrap();
    let design = make(&mut kept, &[mine]);
    table::finish(&mut kept, &design);
    assert_eq!(
        panel::made(&calls, &table::rows(&kept, &design), &[]),
        "2 sizes made. One Undo takes it back. 1 size not taken: read the last column."
    );
    let (kept, rows) = open(&old_plate(), &design);
    let status = panel::opened(&rows, &kept, None);
    assert!(
        status.contains("1 size not taken")
            && status.contains("2 sizes may be in the design already"),
        "{status}"
    );
}

#[test]
fn the_status_counts_every_size_that_is_left_out() {
    let mut design = made(&plate());
    design.truncate(1);
    let p = &design[0];
    design[0] = Parameter::new(&p.name, &p.expression, p.value, &p.unit, "", true);
    let (mut kept, _) = open(&plate(), &design);
    let calls = table::calls(&mut kept, &design).unwrap();
    let design = make(&mut kept, &design);
    table::finish(&mut kept, &design);
    let status = panel::made(&calls, &table::rows(&kept, &design), &[]);
    assert!(status.starts_with("2 sizes made."), "{status}");
    assert!(
        status.contains("1 size not taken: read the last column."),
        "{status}"
    );
}

#[test]
fn a_copied_comment_does_not_hide_a_parameter() {
    let mut design = made(&plate());
    let mut copy = design[0].clone();
    copy.name = "copy".into();
    design.push(copy);
    let (_, rows) = open(&plate(), &design);
    assert!(
        rows[0].remark.contains("in the comment of copy too"),
        "{}",
        rows[0].remark
    );
}

#[test]
fn the_status_names_the_file() {
    let (kept, rows) = open(&plate(), &[]);
    let status = panel::opened(&rows, &kept, Some("drawing.pdf2sc (1).json"));
    assert_eq!(
        status,
        "Opened drawing.pdf2sc (1).json, sizes from cover-plate.pdf. 3 sizes ticked. Then press Make parameters."
    );
    assert!(panel::opened(&rows, &kept, None).starts_with("Opened the pasted text, "));
}

#[test]
fn a_new_size_waits_only_for_a_missing_one_of_its_kind() {
    let mut design = made(&plate());
    let mut file = plate();
    // The hole is gone from the file, and a length and a diameter are new.
    let mut length = file["dimensions"][0].clone();
    set(
        &mut length,
        json!({"id": "d8", "key": "00000000000000a8", "name": "rim"}),
    );
    set(
        &mut file["dimensions"][1],
        json!({"id": "d9", "key": "00000000000000a9", "name": "bore"}),
    );
    file["dimensions"].as_array_mut().unwrap().push(length);
    let (_, rows) = open(&file, &design);
    let row = |id: &str| rows.iter().find(|r| r.id == id).unwrap();
    assert!(row("d8").ticked, "no length is missing");
    assert!(!row("d9").ticked && row("d9").remark.contains("hole_diameter (9 mm)"));
    // Without the old parameter nothing is asked.
    design.retain(|p| p.name != "hole_diameter");
    let (_, rows) = open(&file, &design);
    assert!(rows.iter().find(|r| r.id == "d9").unwrap().ticked);
}

#[test]
fn a_size_without_a_name_whose_key_changed_asks() {
    let mut file = plate();
    file["dimensions"][0]["name"] = json!(null);
    let design = made(&file);
    assert_eq!(design[0].name, "length_1");
    file["dimensions"][0]["key"] = json!("0123456789abcdef");
    let (mut kept, rows) = open(&file, &design);
    assert!(!rows[0].ticked && !rows[0].settled);
    assert!(
        rows[0].remark.contains("Is this the same size"),
        "{}",
        rows[0].remark
    );
    table::tick(&mut kept, &design, "d1").unwrap();
    let after = make(&mut kept, &design);
    assert_eq!((after.len(), after[0].expression.as_str()), (4, "120 mm"));
}

#[test]
fn a_row_that_cannot_be_ticked_does_not_say_tick() {
    let design = made(&plate());
    let mut file = plate();
    set(
        &mut file["dimensions"][0],
        json!({"key": "0123456789abcdef", "confirmed": false}),
    );
    let (_, rows) = open(&file, &design);
    assert!(rows[0].call.is_none());
    let said = &rows[0].remark;
    assert!(
        said.contains("The design has plate_length already") && !said.contains("Tick this"),
        "{said}"
    );
}

#[test]
fn many_sizes_on_a_design_with_many_parameters_are_quick() {
    let mut file = plate();
    let one = file["dimensions"][0].clone();
    let many = (0..200).map(|i| {
        let mut d = one.clone();
        set(
            &mut d,
            json!({"id": format!("d{i}"), "key": format!("{i:016x}"), "name": format!("step {i}")}),
        );
        d
    });
    file["dimensions"] = many.collect();
    let mut design = made(&file);
    let more: Vec<Parameter> = (0..600)
        .map(|i| {
            let old = &design[i % 200];
            let comment = old.comment().replace("aaaaaaaaaaaa", "bbbbbbbbbbbb");
            Parameter::new(
                &format!("other_{i}"),
                "1 mm",
                Some(1.0),
                "mm",
                &comment,
                true,
            )
        })
        .collect();
    design.extend(more);
    let start = std::time::Instant::now();
    let (_, rows) = open(&file, &design);
    assert_eq!(rows.iter().filter(|r| r.settled).count(), 200);
    // ci/clicks.py does the same within the limits of SolidCraft.
    assert!(start.elapsed().as_secs() < 5, "{:?}", start.elapsed());
}
