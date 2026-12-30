//! A general tolerance of which nobody knows which sizes it is for (#73) stands at each size as a doubt, and gives none of them a value.
//! The sizes and the part stay as they are. Original code.

use crate::said_tests::{onto, text};
use crate::tests::{built_from, sheet};
use serde_json::Value;

const VALUE: &str = "general tolerance ±0.01 in";
const OPEN: &str = "general tolerance of the drawing not clear";

/// Of each parameter of the part its formula and its comment.
fn sizes(more: &str) -> Vec<[String; 2]> {
    let built = built_from(onto(sheet(), more));
    let word = |v: &Value| v.as_str().expect("words").to_string();
    let all = built.params.all.iter();
    all.map(|p| [word(&p["expr"]), word(&p["comment"])])
        .collect()
}

#[test]
fn an_open_general_tolerance_stands_at_each_size_that_a_clear_one_is_for() {
    let general = text("GENERAL TOLERANCES ±.010", 0);
    let (plain, clear) = (sizes(""), sizes(&general));
    let is_for = clear.iter().filter(|[_, c]| c.contains(VALUE));
    assert!(is_for.count() > 3, "{clear:#?}");
    for [_, comment] in plain.iter().chain(&clear) {
        assert!(!comment.contains(OPEN), "{comment}");
    }
    for by in ["HOLES ±.001", "PINS ±.001"] {
        let open = sizes(&(general.clone() + &text(by, 3)));
        assert_eq!(open.len(), clear.len());
        for ([number, comment], [before, was]) in open.iter().zip(&clear) {
            assert_eq!(number, before);
            let named = comment.contains(OPEN) && comment.contains(by);
            assert_eq!(named, was.contains(VALUE), "{comment}\nbefore: {was}");
            assert!(!comment.contains(VALUE), "{comment}");
        }
    }
}
