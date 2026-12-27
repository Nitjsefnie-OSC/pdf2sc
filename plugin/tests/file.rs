//! The reader takes the examples of the format and refuses each broken copy, as format/test.mjs has them.
//! Provenance: original code.

use pdf2sc_plugin::file::{MAX_BYTES, Refused, read};
use serde_json::{Value, json};

const PLATE: &str = include_str!("../../format/examples/plate.pdf2sc.json");
const PIN: &str = include_str!("../../format/examples/pin-from-a-reader.pdf2sc.json");
const BRACKET: &str = include_str!("../../format/examples/bracket-not-finished.pdf2sc.json");

fn refused(bytes: &[u8]) -> String {
    match read(bytes) {
        Ok(_) => panic!("it was taken"),
        Err(Refused::Broken(why) | Refused::NotForUs(why)) => why,
    }
}

/// The message for a copy of `text` with `value` at the JSON pointer `at`; without a value, the field
/// is taken out.
fn broken(text: &str, at: &str, value: Option<Value>) -> String {
    let mut file: Value = serde_json::from_str(text).unwrap();
    let (parent, key) = at.rsplit_once('/').unwrap();
    let parent = file.pointer_mut(parent).unwrap();
    match (parent, value) {
        (Value::Object(o), Some(v)) => {
            o.insert(key.into(), v);
        }
        (Value::Object(o), None) => {
            o.remove(key).unwrap();
        }
        (Value::Array(a), Some(v)) => a[key.parse::<usize>().unwrap()] = v,
        (Value::Array(a), None) => {
            a.remove(key.parse().unwrap());
        }
        _ => panic!("{at} has no fields"),
    }
    refused(file.to_string().as_bytes())
}

#[test]
fn the_examples_are_taken() {
    for (text, n) in [(PLATE, 4), (PIN, 4), (BRACKET, 3)] {
        assert_eq!(read(text.as_bytes()).ok().unwrap().dimensions.len(), n);
        let marked = [b"\xef\xbb\xbf", text.as_bytes()].concat();
        assert!(read(&marked).is_ok(), "a byte order mark does no harm");
    }
}

#[test]
fn each_kind_of_drawing_is_taken() {
    for kind in ["pdf", "png", "jpeg", "webp", "gif", "bmp", "avif", "heic"] {
        let mut file: Value = serde_json::from_str(PLATE).unwrap();
        file["drawing"]["kind"] = json!(kind);
        assert!(read(file.to_string().as_bytes()).is_ok(), "{kind}");
    }
    assert!(broken(PLATE, "/drawing/kind", Some(json!("tiff"))).contains("unknown variant"));
}

#[test]
fn broken_copies_are_refused_with_the_reason() {
    let d0 = |key: &str| format!("/dimensions/0/{key}");
    let cases = [
        (
            PLATE,
            "/picture".into(),
            json!("data"),
            "unknown field `picture`",
        ),
        (
            PLATE,
            "/drawing/sha256".into(),
            json!("A".repeat(64)),
            "sha256 has a form",
        ),
        (
            PLATE,
            "/drawing/page/number".into(),
            json!(2),
            "there is no such page",
        ),
        (PLATE, "/drawing/turn".into(), json!(-180), "out of range"),
        (
            PLATE,
            "/drawing/unit".into(),
            json!(null),
            "a scale needs a unit",
        ),
        (
            PLATE,
            "/drawing/unit".into(),
            json!("degree"),
            "must be mm or inch",
        ),
        (
            PLATE,
            "/drawing/scale/to".into(),
            json!([100, 400]),
            "two points are the same",
        ),
        (
            PLATE,
            "/drawing/views/0/lines_up_with/0/view".into(),
            json!("v9"),
            "does not exist",
        ),
        (
            PLATE,
            "/drawing/views/1/id".into(),
            json!("v1"),
            "used twice",
        ),
        (
            PLATE,
            "/dimensions/1/id".into(),
            json!("d1"),
            "dimension 2: its id is used twice",
        ),
        (PLATE, d0("id"), json!("D 1"), "the id has a form"),
        (
            PLATE,
            d0("key"),
            json!("5B0C9E2F7A41D836"),
            "its key has a form",
        ),
        (PLATE, d0("key"), json!("5b0c"), "its key has a form"),
        (PLATE, d0("key"), json!(null), "invalid type: null"),
        (
            PLATE,
            d0("key"),
            json!("c27e40b1986fd35a"),
            "dimension 2: its key is used twice",
        ),
        (PLATE, d0("points/1"), json!(null), "invalid type"),
        (PLATE, d0("points/1"), json!([900, 400]), "not on the page"),
        (
            PLATE,
            d0("points/1"),
            json!([100, 400]),
            "two marks are the same",
        ),
        (
            PLATE,
            d0("points"),
            json!([[1, 2]]),
            "wrong number of marks",
        ),
        (PLATE, d0("value"), json!(0), "out of range"),
        (PLATE, d0("value"), json!(-120), "out of range"),
        (PLATE, d0("value"), json!("120"), "invalid type: string"),
        (PLATE, d0("text"), json!(null), "is a guess"),
        (PLATE, d0("unit"), json!(null), "is a guess"),
        (
            PLATE,
            d0("unit"),
            json!("inch"),
            "not the one of the drawing",
        ),
        (PLATE, d0("unit"), json!("degree"), "does not fit"),
        (
            PLATE,
            d0("tolerance"),
            json!({"upper": -1, "lower": 1}),
            "lower limit is above",
        ),
        (PLATE, d0("view"), json!("v7"), "no such view"),
        (
            PLATE,
            d0("read_by/name"),
            json!("A Person"),
            "a person has no name",
        ),
        (PLATE, d0("confidence"), json!(0.5), "a person has no name"),
        (PLATE, d0("name"), json!("x".repeat(81)), "too long"),
        (
            PLATE,
            "/dimensions/1/count".into(),
            json!(1.5),
            "whole number",
        ),
        (
            PLATE,
            "/dimensions/3/about".into(),
            json!(null),
            "what it is about",
        ),
        (
            PLATE,
            "/dimensions/3/value".into(),
            json!(1),
            "a note has no value",
        ),
        (
            PIN,
            d0("read_by/name"),
            json!(null),
            "a reader needs a name",
        ),
        (PIN, d0("confidence"), json!(1.1), "out of range"),
        (
            PIN,
            d0("other_readings"),
            json!(["1", "1", "1", "1", "1", "1"]),
            "too many other readings",
        ),
        (
            BRACKET,
            "/dimensions/1/value".into(),
            json!(361),
            "360 degrees or less",
        ),
        (
            BRACKET,
            "/dimensions/2/name".into(),
            json!(null),
            "which size is missing",
        ),
    ];
    for (text, at, value, words) in cases {
        let why = broken(text, &at, Some(value));
        assert!(why.contains(words), "{at}: {why}");
        assert!(
            why.starts_with("The file is damaged or was changed by hand."),
            "{why}"
        );
        assert!(why.chars().count() < 300, "messages stay short: {why}");
    }
}

#[test]
fn every_field_has_to_be_there() {
    let file: Value = serde_json::from_str(PLATE).unwrap();
    for at in [
        "",
        "/drawing",
        "/drawing/page",
        "/drawing/scale",
        "/drawing/title_block",
        "/drawing/views/0",
        "/dimensions/0",
        "/dimensions/0/read_by",
    ] {
        let fields = file.pointer(at).unwrap().as_object().unwrap();
        for key in fields.keys().filter(|k| *k != "key" && *k != "unit_from") {
            broken(PLATE, &format!("{at}/{key}"), None);
        }
    }
}

#[test]
fn other_files_and_newer_versions_are_named() {
    for s in [
        "",
        "{",
        "\u{0}",
        "%PDF-1.4",
        "{\"format\": \"pdf2sc-dimensions\"",
        &"[".repeat(1_000_000),
    ] {
        assert!(
            refused(s.as_bytes()).contains("not a file of pdf2sc"),
            "{s:.20}"
        );
    }
    for s in [
        "null",
        "[]",
        "7",
        "\"x\"",
        "{}",
        "{\"format\": \"other\", \"version\": 1}",
    ] {
        assert!(
            refused(s.as_bytes()).starts_with("This is not a file of pdf2sc"),
            "{s}"
        );
    }
    assert!(refused(&[0x7b, 0xff, 0x7d]).contains("not a file of pdf2sc"));
    assert!(refused(&vec![b' '; MAX_BYTES + 1]).contains("too large"));
    let newer = broken(PLATE, "/version", Some(json!(3)));
    assert!(
        newer.contains("version 3") && newer.contains("Install a newer"),
        "{newer}"
    );
    assert!(broken(PLATE, "/version", Some(json!(0))).contains("which version"));
    let twice = PLATE.replacen("\"count\": 1,", "\"count\": 1, \"count\": 2,", 1);
    assert!(refused(twice.as_bytes()).contains("duplicate field"));
    let huge = PLATE.replacen("\"value\": 120,", "\"value\": 1e999,", 1);
    assert!(refused(huge.as_bytes()).contains("out of range"));
}

#[test]
fn the_file_with_the_picture_names_the_other_button() {
    let small = format!(
        "{{\n\"format\": \"pdf2sc-work\",\n\"version\": 1,\n\"work\": {PLATE},\n\"picture\": \"iVBO\"\n}}\n"
    );
    let large = small.replace("iVBO", &"iVBO".repeat(MAX_BYTES / 4));
    let marked = format!("\u{feff}{small}");
    for s in [small.as_str(), &large, &marked, &small[..60]] {
        assert!(
            refused(s.as_bytes()).contains("\"Save only the sizes\""),
            "{s:.80}"
        );
    }
}

#[test]
fn a_file_with_too_many_rows_says_what_to_do() {
    let mut file: Value = serde_json::from_str(PLATE).unwrap();
    let mut one = file["dimensions"][0].clone();
    one.as_object_mut().unwrap().remove("key");
    let many = |n: usize| {
        let mut all = vec![one.clone(); n];
        for (i, d) in all.iter_mut().enumerate() {
            d["id"] = json!(format!("d{i}"));
        }
        all
    };
    file["dimensions"] = json!(many(200));
    assert!(read(file.to_string().as_bytes()).is_ok());
    file["dimensions"] = json!(many(201));
    assert!(refused(file.to_string().as_bytes()).contains("at most 200"));
}
