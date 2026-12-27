//! The answer for the page against the plugin's own words, on the examples of the format.
//! Provenance: original code.

use pdf2sc_page::answer::answer;
use pdf2sc_page::here::{HERE, here};
use pdf2sc_plugin::build::views::{NO_LINE_UP, SMALL_SHAPE};
use pdf2sc_plugin::file::read;
use pdf2sc_plugin::{part, table};
use serde_json::{Value, json};

fn sheet() -> Value {
    let text = include_str!("../../../format/examples/shop-sheet.pdf2sc.json");
    serde_json::from_str(text).unwrap()
}

fn asked(file: &Value) -> Value {
    answer(file.to_string().as_bytes())
}

/// What the panel of the plugin says about the part.
fn panel(file: &Value) -> String {
    let file = read(file.to_string().as_bytes()).ok().unwrap();
    let kept = table::opened(file, None, &[]);
    let rows = table::rows(&kept, &[]);
    part::lines(&kept, &rows).join(" ")
}

/// Both say no, for the same reason.
fn both_refuse(file: &Value, rule: &str) -> Value {
    let said = asked(file);
    assert_eq!(
        (&said["state"], &said["rule"]),
        (&json!("cannot"), &json!(rule))
    );
    let panel = panel(file);
    assert!(
        panel.starts_with(&format!("The part cannot be built: {rule}")),
        "{panel}"
    );
    said
}

fn size(file: &mut Value, text: &str) -> usize {
    let all = file["dimensions"].as_array().unwrap();
    all.iter().position(|d| d["text"] == text).unwrap()
}

#[test]
fn a_part_that_can_be_built() {
    let said = asked(&sheet());
    assert_eq!(
        said,
        json!({"state": "can", "look": [], "assumed": true, "open": 0})
    );
    assert!(panel(&sheet()).contains("Press Build the part when this is what you want."));
}

#[test]
fn before_the_sizes_are_confirmed_it_is_the_answer_for_later() {
    let mut file = sheet();
    let all = file["dimensions"].as_array_mut().unwrap();
    let n = all.len();
    all.iter_mut().for_each(|d| d["confirmed"] = json!(false));
    let said = asked(&file);
    assert_eq!((&said["state"], &said["open"]), (&json!("can"), &json!(n)));
    file["drawing"]["projection"] = Value::Null;
    let said = asked(&file);
    assert_eq!(said["rule"], "the sheet does not name its projection");
    assert_eq!(said["open"], json!(n));
}

#[test]
fn a_reason_about_an_open_size_waits_until_somebody_has_looked_at_it() {
    let mut file = sheet();
    let i = size(&mut file, ".62");
    let d = &mut file["dimensions"][i];
    (d["value"], d["text"], d["confirmed"]) = (Value::Null, Value::Null, json!(false));
    assert_eq!(asked(&file), json!({"state": "open", "open": 1}));
    file["dimensions"][i]["confirmed"] = json!(true);
    let said = both_refuse(&file, "a size without a number");
    assert_eq!(said["sizes"], json!([i]));
}

#[test]
fn a_reason_names_the_sizes_by_their_numbers_on_the_page() {
    let mut file = sheet();
    let i = size(&mut file, ".62");
    file["dimensions"][i]["points"] = json!([]);
    let said = both_refuse(&file, "a size without a place on the drawing");
    assert_eq!(said["about"], format!("size {}: .62 in", i + 1));
    assert_eq!(said["advice"], "Mark in step 2 where it belongs.");
}

#[test]
fn a_size_in_doubt_is_named_before() {
    let mut file = sheet();
    let i = size(&mut file, ".62");
    file["dimensions"][i]["doubtful"] = json!(true);
    let said = asked(&file);
    assert_eq!(said["look"], json!([format!("size {}: .62 in", i + 1)]));
    assert!(panel(&file).contains("The part needs 1 size that is not ticked"));
}

#[test]
fn a_number_that_the_plugin_cannot_take_is_no_yes() {
    let mut file = sheet();
    let i = size(&mut file, ".62");
    file["dimensions"][i]["text"] = json!(".63");
    let said = asked(&file);
    assert_eq!(said["rule"], "a size that the plugin cannot take");
    assert_eq!(said["sizes"], json!([i]));
    assert!(panel(&file).contains("Read the last column there."));
}

#[test]
fn what_is_no_file_for_the_plugin_is_said_too() {
    assert_eq!(asked(&json!({}))["state"], "cannot");
    let mut file = sheet();
    let one = file["dimensions"][0].clone();
    let many = (0..201).map(|i| {
        let mut d = one.clone();
        (d["id"], d["key"]) = (json!(format!("d{i}")), json!(format!("{i:016x}")));
        d
    });
    file["dimensions"] = many.collect();
    let said = asked(&file)["advice"].to_string();
    assert!(
        said.contains("takes at most 200. Split them into two files."),
        "{said}"
    );
    file["dimensions"] = json!([]);
    assert_eq!(asked(&file), json!({"state": "open", "open": 0}));
}

/// The views of one part are chosen in SolidCraft (#102). The page has no such field, so it says where the field is.
#[test]
fn which_views_are_meant_is_said_in_solidcraft() {
    for rule in [NO_LINE_UP, SMALL_SHAPE, "two views on the same side"] {
        let words = here(rule);
        assert!(
            words.contains("when you open it in SolidCraft, type") && !words.contains("again"),
            "{rule}: {words}"
        );
    }
}

/// Every rule of the plugin that has advice: none of it sends the person to where they are already, and each rule that
/// has words of its own here is still one of the plugin.
#[test]
fn the_advice_is_for_somebody_on_the_page() {
    let source = include_str!("../../src/build/advice.rs");
    let rules: Vec<&str> = source.split('"').skip(1).step_by(2).collect();
    assert!(rules.len() > 40);
    for rule in rules {
        let words = here(rule);
        assert!(
            !words.contains("web page") && !words.contains(" ,"),
            "{rule}: {words}"
        );
    }
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../src/build");
    let files = std::fs::read_dir(folder).unwrap();
    let all: String = files
        .map(|f| std::fs::read_to_string(f.unwrap().path()).unwrap())
        .collect();
    for (rule, words) in HERE {
        assert!(
            all.contains(&format!("\"{rule}\"")),
            "{rule}: not a rule of the plugin"
        );
        assert!(!words.contains("web page"), "{words}");
    }
}
