//! What stands on a sheet and is in no size is said in a sentence, and nothing is said of a sheet that has no such thing. Original
//! code.

mod common;

use common::drawn::{length, others_are_sure, two};
use common::{text, with};
use pdf2sc_reader::sizes::Topic;

/// The topics of the sheet with this on it, each with its sentence.
fn asides(more: &str) -> Vec<(Topic, String)> {
    let page = with(&(two() + more)).read().unwrap();
    let sizes = page.sizes().unwrap();
    others_are_sure(&sizes);
    let all = page.asides(&sizes).into_iter();
    // This one stands on each of these sheets, and names the unit.
    all.map(|a| (a.topic, a.text.replace("\"ALL DIMENSIONS IN MM\"", "-")))
        .filter(|(_, text)| !text.ends_with(": -."))
        .collect()
}

fn says(more: &str, topic: Topic, words: &[&str]) {
    let all = asides(more);
    let one = all.iter().find(|a| a.0 == topic);
    let (_, one) = one.unwrap_or_else(|| panic!("no {topic:?}: {all:?}"));
    for w in words {
        assert!(one.contains(w), "{w}: {one}");
    }
}

#[test]
fn a_sheet_whose_texts_are_all_read_says_nothing() {
    assert_eq!(asides(""), []);
    // A general tolerance that is clear is used, and its text is no note.
    assert_eq!(
        asides(&text("GENERAL TOLERANCE \\2610.2", 300.0, 200.0)),
        []
    );
}

#[test]
fn what_is_not_used_is_said() {
    let note = "BREAK ALL EDGES 1 X 45\\260";
    let said = ["BREAK ALL EDGES 1 X 45°"];
    says(&text(note, 300.0, 200.0), Topic::Notes, &said);
    let general = text("GENERAL TOLERANCE \\2610.2", 300.0, 200.0)
        + &text("GENERAL TOLERANCE \\2610.5", 300.0, 180.0);
    let said = ["±0.2", "±0.5", "the sheet says more than one thing"];
    says(&general, Topic::General, &said);
    says(
        &text("\\2610.05", 300.0, 200.0),
        Topic::Tolerances,
        &["±0.05"],
    );
    // 80 points at 0.5 mm.
    let said = ["1 dimension line has no number", "about 40.0 mm"];
    says(&length("", 60.0, 200.0, 80.0), Topic::NoNumber, &said);
    let unseen = format!("q 3 Tr\n{}Q\n", text("40", 300.0, 200.0));
    says(&unseen, Topic::Unseen, &["(1)"]);
}

#[test]
fn a_long_list_ends() {
    let row = |i: u32| {
        text(
            &format!("SEE NOTE {i}{i}"),
            300.0,
            270.0 - 20.0 * f64::from(i),
        )
    };
    let rows: String = (1..12).map(row).collect();
    says(&rows, Topic::Notes, &["SEE NOTE 11", "more"]);
}
