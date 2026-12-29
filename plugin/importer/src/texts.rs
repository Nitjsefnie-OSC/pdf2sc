//! What the sheet says beside its sizes and is only left out as text: notes, marks, the title block. One row of the report for all.
//! Provenance: original code; which words are about edges or the thickness, `reader/src/sizes/speaks.rs` says.

use pdf2sc_plugin::short;
use pdf2sc_reader::sizes::{Aside, Topic, speaks_of_shape};

/// Letters of that row: a small window shows them too.
const SHORT: usize = 60;
/// Letters of the texts behind their row: with the words around them they stay under those of one row (points.rs).
const TEXTS: usize = 700;

/// Words for a hole that stands in a note only. Those for edges and for the thickness are the reader's.
const HOLE: [&str; 7] = ["HOLE", "DRILL", "BORE", "TAP", "SLOT", "BOHR", "GEWINDE"];

fn is_of_the_shape(text: &str) -> bool {
    let upper = text.to_uppercase();
    speaks_of_shape(text) || HOLE.iter().any(|w| upper.contains(w))
}

/// The notes, the marks and the texts of the title block that are in no size: one row for all, and all of them behind it. The row says
/// how many can be about the shape, and these come first.
pub fn only_texts(asides: &[Aside]) -> Option<[String; 2]> {
    let of = |topic: Topic| asides.iter().filter(move |a| a.topic == topic);
    let mut all: Vec<(&str, String)> = Vec::new();
    for (topic, place) in [
        (Topic::Notes, ""),
        (Topic::TitleBlock, " in the title block"),
        (Topic::Marks, ""),
    ] {
        for [text, why] in of(topic).flat_map(|a| &a.each) {
            let why = match topic {
                Topic::Marks => format!(" {why}"),
                _ => place.into(),
            };
            all.push((text, format!("\"{text}\"{why}")));
        }
    }
    all.sort_by_key(|(text, _)| !is_of_the_shape(text));
    let (one, _) = all.first()?;
    let of_the_shape = all.iter().filter(|(t, _)| is_of_the_shape(t)).count();
    let (row, bare) = match (all.len(), of_the_shape) {
        (1, _) => (
            format!("Not in the part: the text \"{one}\""),
            "Not in the part: 1 text of the sheet. See Details".into(),
        ),
        (n, 0) => (
            format!("Not in the part: {n} texts, such as \"{one}\""),
            format!("Not in the part: {n} texts of the sheet. See Details"),
        ),
        (2, 1) => (
            format!("Not in the part: \"{one}\" and 1 other text"),
            "Not in the part: 2 texts, 1 can be about its shape".into(),
        ),
        (n, 1) => (
            format!("Not in the part: \"{one}\" and {} other texts", n - 1),
            format!("Not in the part: {n} texts, 1 can be about its shape"),
        ),
        (n, some) => {
            let row = format!("Not in the part: {n} texts, {some} can be about its shape");
            (row.clone(), row)
        }
    };
    let row = if row.chars().count() <= SHORT {
        row
    } else {
        bare
    };
    let more = match all.len() {
        1 => "Nothing was made from it. If it is about the shape, change the part.",
        _ => "Nothing was made from them. If one is about the shape, change the part.",
    };
    Some([row, format!("{}. {more}", listed(&all))])
}

/// The texts, as many as one row of the report has room for behind it, and how many more there are.
fn listed(all: &[(&str, String)]) -> String {
    let mut out = String::new();
    for (i, (_, text)) in all.iter().enumerate() {
        let text = short(text, TEXTS);
        if out.chars().count() + text.chars().count() > TEXTS {
            return format!("{out}, and {} more on the sheet", all.len() - i);
        }
        if i > 0 {
            out += ", ";
        }
        out += &text;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_are_one_row_that_says_when_one_is_about_the_shape() {
        let row = |texts: &[&str]| {
            let each = texts.iter().map(|t| [t.to_string(), String::new()]);
            let aside = Aside {
                topic: Topic::Notes,
                text: String::new(),
                each: each.collect(),
            };
            only_texts(&[aside]).expect("a row")
        };
        let no_part = "EXAMPLE, NO REAL PART";
        let [one, behind] = row(&[no_part]);
        assert_eq!(one, format!("Not in the part: the text \"{no_part}\""));
        assert!(behind.contains("Nothing was made from it."), "{behind}");
        for (texts, is) in [
            (
                vec!["PAINT", "GRAY"],
                "Not in the part: 2 texts, such as \"PAINT\"",
            ),
            (
                vec!["PAINT", "DRILL 4X"],
                "Not in the part: \"DRILL 4X\" and 1 other text",
            ),
            (
                vec!["PAINT", "DRILL 4X", "2 HOLES"],
                "Not in the part: 3 texts, 2 can be about its shape",
            ),
            (
                vec!["PAINT", "DRILL 4 HOLES, EVENLY SPACED, BEFORE BENDING"],
                "Not in the part: 2 texts, 1 can be about its shape",
            ),
        ] {
            assert_eq!(row(&texts)[0], is);
        }
        assert!(only_texts(&[]).is_none());
    }
}
