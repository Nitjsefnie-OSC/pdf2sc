//! What the numbers, the names and the table make of a file. The clicks on a real design are in
//! ci/clicks.py. Provenance: original code.

use pdf2sc_plugin::comment;
use pdf2sc_plugin::design::Parameter;
use pdf2sc_plugin::file::{Kind, Unit, read};
use pdf2sc_plugin::kept::Kept;
use pdf2sc_plugin::{names, number, table};
use serde_json::{Value, json};
use std::collections::HashSet;

fn size(text: &str, value: f64, kind: Kind, unit: Unit) -> (String, bool) {
    match number::size(text, value, kind, unit) {
        Ok(s) => (s.expression, s.remark.is_some()),
        Err(why) => (why, true),
    }
}

#[test]
fn the_expression_keeps_what_stood_on_the_drawing() {
    use Kind::{Angle, Diameter, Length, Radius};
    use Unit::{Degree, Inch, Mm};
    let cases = [
        ("2.40", 2.4, Length, Inch, "2.40 in"),
        ("3 7/16", 3.4375, Length, Inch, "3 7/16 in"),
        ("3-7/16\"", 3.4375, Length, Inch, "3 7/16 in"),
        ("7\u{2044}16 in.", 0.4375, Length, Inch, "7/16 in"),
        (".5", 0.5, Length, Inch, ".5 in"),
        ("12,5", 12.5, Length, Mm, "12.5 mm"),
        ("0,125", 0.125, Length, Inch, "0.125 in"),
        ("Ø 9 mm", 9.0, Diameter, Mm, "9 mm"),
        ("⌀9", 9.0, Diameter, Mm, "9 mm"),
        ("1.375 DIA.", 1.375, Diameter, Inch, "1.375 in"),
        ("R5", 5.0, Radius, Mm, "5 mm"),
        ("45°", 45.0, Angle, Degree, "45 deg"),
        ("7.5 deg", 7.5, Angle, Degree, "7.5 deg"),
        ("45° 30'", 45.5, Angle, Degree, "45.5 deg"),
        ("45° 0' 36\"", 45.01, Angle, Degree, "45.01 deg"),
    ];
    for (text, value, kind, unit, want) in cases {
        assert_eq!(
            size(text, value, kind, unit),
            (want.into(), false),
            "{text}"
        );
    }
}

#[test]
fn a_text_that_can_mean_two_things_gets_a_remark() {
    use Kind::{Diameter, Length};
    for (text, value, kind, want) in [
        ("1,250", 1.25, Length, "1.250 in"),
        ("1,250", 1250.0, Length, "1250 in"),
        ("DIA.5", 0.5, Diameter, ".5 in"),
        ("630/620", 630.0 / 620.0, Length, "630/620 in"),
        ("1/3", 0.333_333_3, Length, "1/3 in"),
    ] {
        let got = size(text, value, kind, Unit::Inch);
        assert_eq!(got, (want.into(), true), "{text}");
    }
}

#[test]
fn a_text_that_is_no_plain_number_gets_a_remark() {
    for text in [
        "1.5 THK",
        "2 HOLES",
        "1/0",
        "3 17/16",
        "x",
        "",
        "1.2.3",
        "12345678901234567890123456789",
    ] {
        assert_eq!(
            size(text, 1.5, Kind::Length, Unit::Inch),
            ("1.5 in".into(), true),
            "{text}"
        );
    }
}

#[test]
fn a_text_that_says_another_number_is_not_taken() {
    for (text, value, kind, unit) in [
        ("3.5", 35.0, Kind::Length, Unit::Mm),
        ("3 7/16", 37.4375, Kind::Length, Unit::Inch),
        ("40 mm", 40.0, Kind::Length, Unit::Inch),
        ("45° 30'", 45.3, Kind::Angle, Unit::Degree),
    ] {
        let why = number::size(text, value, kind, unit).err().unwrap();
        assert!(why.contains("Correct it on the web page"), "{why}");
    }
    assert!(number::size("1", 1e-9, Kind::Length, Unit::Mm).is_err());
}

#[test]
fn names_are_plain_and_allowed() {
    for (words, want) in [
        (Some("plate length"), "plate_length"),
        (Some("  Hole -- Ø (4x) "), "hole_ø_4x"),
        (Some("2nd step"), "size_2nd_step"),
        (Some("max"), "size_max"),
        (Some("Länge"), "länge"),
        (Some("../;'\""), "length_3"),
        (None, "length_3"),
    ] {
        let name = names::propose(words, None, Kind::Length, 3);
        assert_eq!(name, want);
        assert_eq!(names::check(&name), Ok(()));
    }
    let long = names::propose(Some(&"ü".repeat(80)), None, Kind::Length, 1);
    assert!(long.len() <= 50 && names::check(&long).is_ok());
    let used = HashSet::from(["a".to_string(), "a_2".to_string()]);
    assert_eq!(names::free("a".into(), &used), "a_3");
    for bad in ["", "1a", "a b", "a.b", "in", "a-b", &"a".repeat(65)] {
        assert!(names::check(bad).is_err(), "{bad}");
    }
}

fn plate() -> Value {
    serde_json::from_str(include_str!("../../format/examples/plate.pdf2sc.json")).unwrap()
}

fn kept(file: &Value) -> Kept {
    Kept::new(read(file.to_string().as_bytes()).ok().unwrap(), None)
}

/// The design after the calls of a table, as SolidCraft would list it.
fn made(calls: &[table::Call]) -> Vec<Parameter> {
    let text = |c: &table::Call, k: &str| c.args[k].as_str().unwrap().to_string();
    calls
        .iter()
        .map(|c| {
            let [name, expression, unit, comment] =
                ["name", "expression", "unit", "comment"].map(|k| text(c, k));
            Parameter::new(&name, &expression, c.value, &unit, &comment, true)
        })
        .collect()
}

#[test]
fn doubts_are_shown_and_not_ticked() {
    let mut file = plate();
    file["dimensions"][0]["doubtful"] = json!(true);
    file["dimensions"][1]["confirmed"] = json!(false);
    file["dimensions"][2]["text"] = json!("100");
    let mut k = kept(&file);
    table::start(&mut k, &[]);
    let rows = table::rows(&k, &[]);
    assert!(rows.iter().all(|r| !r.ticked));
    assert!(rows[0].call.is_some() && rows[0].remark.contains("Marked as doubtful"));
    assert!(rows[1].call.is_none() && rows[1].remark.contains("Nobody has confirmed"));
    assert!(rows[2].call.is_none() && rows[2].remark.contains("The text says \"100\""));
    assert!(table::tick(&mut k, &[], "d2").is_err());
    assert!(table::tick(&mut k, &[], "d1").is_ok());
    let calls = table::calls(&mut k, &[]).unwrap();
    assert_eq!(calls.len(), 1);
    let comment = calls[0].args["comment"].as_str().unwrap();
    assert!(
        comment.contains("marked as doubtful"),
        "the doubt is in the result too: {comment}"
    );
}

#[test]
fn the_same_name_twice_and_a_hostile_name() {
    let mut file = plate();
    file["dimensions"][1]["name"] = json!("plate length");
    file["drawing"]["file_name"] = json!("a] [pdf2sc d9 bbbbbbbbbbbb p1: x]\n.pdf");
    let mut k = kept(&file);
    table::start(&mut k, &[]);
    let rows = table::rows(&k, &[]);
    assert_eq!(
        (rows[0].name.as_str(), rows[1].name.as_str()),
        ("plate_length", "plate_length_2")
    );
    let calls = table::calls(&mut k, &[]).unwrap();
    let design = made(&calls);
    let mark = design[0].mark().unwrap();
    assert_eq!(
        (mark.key(), mark.hash, mark.page),
        (Some("5b0c9e2f7a41d836"), "aaaaaaaaaaaa", 1)
    );
    assert_eq!(
        mark.text,
        design[0].comment(),
        "a name cannot end the mark or start another"
    );
}

#[test]
fn another_drawing_with_the_same_name_asks_first() {
    let mut k = kept(&plate());
    table::start(&mut k, &[]);
    let design = made(&table::calls(&mut k, &[]).unwrap());
    let mut file = plate();
    file["drawing"]["sha256"] = json!("b".repeat(64));
    file["dimensions"][0]["value"] = json!(130);
    file["dimensions"][0]["text"] = json!("130");
    let mut k = kept(&file);
    table::start(&mut k, &design);
    let rows = table::rows(&k, &design);
    assert!(!rows[0].ticked && rows[0].remark.contains("from another drawing"));
    table::tick(&mut k, &design, "d1").unwrap();
    let calls = table::calls(&mut k, &design).unwrap();
    assert_eq!(
        (calls[0].command, &calls[0].args["expression"]),
        ("parameters.change", &json!("130 mm"))
    );
}

#[test]
fn another_kind_of_size_is_never_changed() {
    let mut k = kept(&plate());
    table::start(&mut k, &[]);
    let mut design = made(&table::calls(&mut k, &[]).unwrap());
    design[0].unit = "deg".into();
    table::start(&mut k, &design);
    let rows = table::rows(&k, &design);
    assert!(rows[0].call.is_none() && rows[0].remark.contains("another kind of size"));
}

#[test]
fn a_comment_keeps_what_a_person_wrote() {
    let new = "[pdf2sc d1 aaaaaaaaaaaa p1: new]";
    assert_eq!(comment::put("", new), new);
    assert_eq!(comment::put("mine", new), format!("mine {new}"));
    let old = "a [pdf2sc #5b0c9e2f7a41d836 bbbbbbbbbbbb p2: old] b";
    assert_eq!(comment::put(old, new), format!("a {new} b"));
    for none in [
        "",
        "[pdf2sc ",
        "[pdf2sc d1 short p1: x]",
        "[pdf2sc d1 aaaaaaaaaaaa: x]",
        "[pdf2sc d1 aaaaaaaaaaaa p: x]",
        "[pdf2sc d1]",
        "] [pdf2sc",
    ] {
        assert!(comment::find(none).is_none(), "{none}");
    }
}

#[test]
fn the_record_comes_back_and_stays_small() {
    let mut file = plate();
    let one = file["dimensions"][0].clone();
    let many: Vec<Value> = (0..200)
        .map(|i| {
            let mut d = one.clone();
            d["id"] = json!(format!("d{i}"));
            d["key"] = json!(format!("{i:016x}"));
            d["name"] = json!(format!("the length of step number {i}"));
            d
        })
        .collect();
    file["dimensions"] = json!(many);
    let mut k = kept(&file);
    table::start(&mut k, &[]);
    let text = k.save().unwrap();
    let mut back = Kept::load(&text).unwrap();
    assert_eq!(table::calls(&mut back, &[]).unwrap().len(), 200);
    assert!(Kept::load("{}").is_none());
    assert!(Kept::load(&text.replacen("\"form\":4", "\"form\":5", 1)).is_none());
    for (i, d) in file["dimensions"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .enumerate()
    {
        d["name"] = json!("長".repeat(80));
        d["text"] = json!(format!("{i} {}", "長".repeat(200)));
    }
    let why = kept(&file).save().unwrap_err();
    assert!(why.contains("too much text"), "{why}");
}
