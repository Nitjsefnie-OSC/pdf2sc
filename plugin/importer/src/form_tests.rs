//! The form that SolidCraft shows before it opens the drawing (#211): its order, its names, and answers under the names of before.
//! Provenance: original code; how SolidCraft sorts was read in its own source (plugin_menu.rs, v0.76.0).

use crate::answers::Answers;
use serde_json::{Map, Value, json};

const MANIFEST: &str = include_str!("../plugin.json");

/// The fields of each form, as plugin.json has them. Its order is only in the text: `Value` sorts by name.
fn forms() -> Vec<Map<String, Value>> {
    let manifest: Value = serde_json::from_str(MANIFEST).expect("JSON");
    let entries = manifest["runtime"]["entries"].as_array().expect("entries");
    let fields = |e: &Value| e["input_schema"]["properties"].as_object().cloned();
    entries.iter().filter_map(fields).collect()
}

/// With a file chosen, SolidCraft 0.76.0 sorts the fields by their names and forgets the declared order.
#[test]
fn the_declared_order_is_the_one_that_solidcraft_makes() {
    let forms = forms();
    assert_eq!(forms.len(), 2);
    let texts: Vec<&str> = MANIFEST.split("\"properties\": {").skip(1).collect();
    for (form, text) in forms.iter().zip(texts) {
        let mut names: Vec<&String> = form.keys().collect();
        names.sort();
        let at = |n: &&String| text.find(&format!("\"{n}\": {{")).expect("the field");
        assert!(names.is_sorted_by_key(at), "{names:?}");
        // What most people need comes first, and the plate beside its thickness.
        assert_eq!(names[..2], ["how_thick", "is_flat_plate"]);
    }
    let then = |n: &String| forms[0].keys().filter(|k| *k < n).count();
    assert_eq!(then(&"then".into()), 5, "the answers stand together");
}

/// Nobody has to hover to know when a field is to be left alone.
#[test]
fn each_name_says_what_it_is_for() {
    for form in forms() {
        let title = |n: &str| form[n]["title"].as_str().expect("a title").to_string();
        assert_eq!(title("how_thick"), "Thickness, if the drawing lacks it");
        assert_eq!(title("middle"), "Holes without a place: in the middle");
        let section = form["how_thick"]["x-solidcraft-section"].as_str();
        assert!(section.is_some_and(|s| s.starts_with("Leave these as they are")));
        for field in form.values() {
            assert!(
                field["title"]
                    .as_str()
                    .is_some_and(|t| t.chars().count() <= 40)
            );
        }
    }
}

/// A report that names a tick names it as the form does.
#[test]
fn the_report_names_the_ticks_of_the_form() {
    let titles: Vec<String> = forms()
        .iter()
        .flat_map(|f| f.values())
        .filter_map(|f| f["title"].as_str().map(String::from))
        .collect();
    let mut found = 0;
    let texts = [
        include_str!("reasons.txt"),
        include_str!("report.rs"),
        include_str!("answers.rs"),
        include_str!("measured.rs"),
        include_str!("one_plate.rs"),
    ];
    for text in texts {
        let text = text.replace("\\\"", "\"");
        let before = text.match_indices("tick \"").map(|(i, t)| i + t.len());
        let named = before.filter_map(|i| text[i..].split('"').next());
        let behind = text.match_indices("\" is ticked").map(|(i, _)| i);
        let named = named.chain(behind.filter_map(|i| text[..i].rsplit('"').next()));
        for name in named {
            assert!(titles.iter().any(|t| t == name), "{name}");
            found += 1;
        }
    }
    assert!(found >= 9, "{found}");
}

/// A script that has the names of before gets the same part. The new name goes before the old one.
#[test]
fn the_names_of_before_still_count() {
    let old =
        json!({"thickness": 8.0, "plate": true, "middle": true, "measure": true, "despite": true});
    let new = json!({"how_thick": 8.0, "is_flat_plate": true, "middle": true, "measure": true, "odd_line": true});
    let all = Answers {
        thickness: Some(8.0),
        middle: true,
        plate: true,
        measure: true,
        despite: true,
    };
    assert_eq!(Answers::new(&old), all);
    assert_eq!(Answers::new(&new), all);
    let both = json!({"how_thick": 5.0, "thickness": 8.0, "is_flat_plate": false, "plate": true});
    let both = Answers::new(&both);
    assert_eq!((both.thickness, both.plate), (Some(5.0), false));
}
