//! The rows of the report: what is not in the part, or was taken as it usually is, each as one short message.
//! Provenance: original code; the texts are those of `reader/` and of `plugin/src/build`.

use crate::part::Params;
use pdf2sc_plugin::build::frame::of_the_sheet;
use pdf2sc_reader::sizes::{Aside, Topic};

/// In rows of at most so many letters, between words where that is possible. A row that goes on ends with "...".
pub fn split(text: &str, most: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest: Vec<char> = text.chars().collect();
    while rest.len() > most {
        let room = most - 2;
        let space = rest[..room].iter().rposition(|c| *c == ' ');
        let at = space.filter(|i| *i > room / 2).unwrap_or(room);
        let row: String = rest[..at].iter().collect();
        out.push(format!("{row} \u{2026}"));
        let next = rest[at..].iter().skip_while(|c| **c == ' ');
        rest = "\u{2026} ".chars().chain(next.copied()).collect();
    }
    out.push(rest.into_iter().collect());
    out
}

/// With a large letter at its beginning.
pub fn large(text: &str) -> String {
    let mut all = text.chars();
    all.next()
        .map_or(String::new(), |c| c.to_uppercase().chain(all).collect())
}

/// The code of a topic, and what stands behind its rows.
pub fn behind(topic: Topic) -> (&'static str, &'static str) {
    const NOTHING: &str = "Nothing was made from it. If it is about the shape, change the part.";
    match topic {
        Topic::General => ("general", "No size has this tolerance."),
        Topic::Tolerances => ("tolerances", "No size has it, and one may need it."),
        Topic::NoNumber => ("no_number", "Look on the drawing which size it is."),
        Topic::Unseen => (
            "unseen",
            "They are invisible, very small, very large, cut away or far outside of the page.",
        ),
        Topic::Hidden => ("hidden", "The PDF has it as a text that may be hidden."),
        Topic::Comments => ("comments", "Comments, stamps and form fields are not read."),
        Topic::Scales => ("scales", "The part has the numbers of the sizes."),
        Topic::Notes => ("notes", NOTHING),
        Topic::Marks => ("marks", NOTHING),
        Topic::TitleBlock => ("title_block", NOTHING),
        Topic::Pictures => ("pictures", "Only lines and texts are read."),
        Topic::Plan => ("plan", "Each of them stands there once."),
    }
}

/// A row for each thing that stands on the sheet and is in no size.
pub fn of_topic(aside: &Aside) -> Vec<String> {
    let first = aside.each.first().map_or("", |e| e[0].as_str());
    match aside.topic {
        Topic::NoNumber if first.is_empty() => {
            return vec![match aside.each.len() {
                1 => "A size may be missing: 1 dimension line has no number".into(),
                n => format!("A size may be missing: {n} dimension lines have no number"),
            }];
        }
        Topic::Scales => {
            let all: Vec<&str> = aside.each.iter().map(|e| e[0].as_str()).collect();
            let all = all.join(", ");
            return vec![format!(
                "The sheet has several scales, and none was used: {all}"
            )];
        }
        _ => {}
    }
    let row = |[text, why]: &[String; 2]| match aside.topic {
        Topic::General if why.is_empty() => {
            format!("General tolerance for angles \"{text}\": it is not clear")
        }
        Topic::General => {
            let why = why.replace("says more than one thing", "has several");
            format!("General tolerance \"{text}\": {why}")
        }
        Topic::Tolerances => format!("The tolerance \"{text}\": which size is it for?"),
        Topic::NoNumber => format!("A size may be missing: a line of {text} has no number"),
        Topic::Unseen if text == "1" => "1 text that nobody can see: compare the sizes".into(),
        Topic::Unseen => format!("{text} texts that nobody can see: compare the sizes"),
        Topic::Hidden => format!("Does the drawing show \"{text}\"? The PDF may hide it"),
        Topic::Comments => format!("Comments and stamps in the PDF ({text})"),
        Topic::Pictures => format!("What stands in pictures on the page ({text})"),
        Topic::Plan => {
            format!("The numbers 1 to {text} in circles were taken as an inspection plan")
        }
        Topic::Notes => format!("The note \"{text}\""),
        Topic::Marks => format!("\"{text}\" {why}"),
        Topic::TitleBlock => format!("\"{text}\" in the title block"),
        Topic::Scales => String::new(),
    };
    aside.each.iter().map(row).collect()
}

/// What the builder did not use. None for the frame of the sheet and small marks: they are never a part of the shape.
pub fn left(text: &str) -> Option<String> {
    if of_the_sheet(text) {
        return None;
    }
    let (before, _) = text.split_once(" (").unwrap_or((text, ""));
    let many = |text: &str| !text.starts_with("1 ");
    if let Some((lines, _)) = before.split_once(" in other kinds of lines beside the views") {
        let ask = if many(lines) {
            "are they edges"
        } else {
            "is it an edge"
        };
        return Some(format!("{lines} beside the views: {ask} of the part?"));
    }
    if let Some((lines, _)) = before.split_once(", in another width than its edges") {
        let ask = if many(lines) {
            "are they edges"
        } else {
            "is it an edge"
        };
        return Some(format!("{lines}: {ask} of the part?"));
    }
    if let Some((shapes, _)) = before.split_once(", in line with no view") {
        let shapes = shapes.split(" in ").next().unwrap_or(shapes);
        let ask = if many(shapes) { "is one" } else { "is it" };
        return Some(format!(
            "{shapes} beside the views: {ask} a view of the part?"
        ));
    }
    Some(large(text))
}

/// What the drawing does not say. None when a question about the size says it already.
pub fn assumed(text: &str, params: &Params) -> Option<String> {
    let drill = text.strip_prefix("the drill of the thread ");
    if let Some((thread, _)) = drill.and_then(|t| t.split_once(", ")) {
        let ask = format!("drill for {thread}?");
        if params.checks.iter().any(|c| c[0].contains(&ask)) {
            return None;
        }
    }
    let typical = " of its view, because TYP stands beside it";
    let row = if let Some(size) = text.strip_suffix(typical) {
        format!("{size} (TYP)")
    } else if text.starts_with("the drawing shows no hidden lines") {
        "nothing is hidden, as the drawing has no dashed lines".into()
    } else if let Some((size, _)) = text.split_once(" is for reference only, and it is taken") {
        format!("{size} is used, though it is only for reference")
    } else {
        text.into()
    };
    Some(format!("Assumed: {row}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_text_goes_on_and_nothing_is_lost() {
        let long = "DIMENSIONS IN INCHES, UNLESS OTHERWISE SPECIFIED TOLERANCES DECIMALS ±.005, ANGLES ±0° -30'";
        let one = "x".repeat(200);
        for text in [long, &one, "short"] {
            let rows = split(text, 68);
            assert!(rows.iter().all(|r| r.chars().count() <= 68), "{rows:?}");
            let bare = |t: &str| t.replace(['\u{2026}', ' '], "");
            assert_eq!(bare(&rows.concat()), bare(text));
        }
        assert_eq!(split(long, 68).len(), 2);
    }

    /// The texts are those that the builder makes (over.rs, beside.rs, frame.rs).
    #[test]
    fn lines_that_can_be_edges_are_asked_about() {
        let says = |text: &str| left(text).expect("a row");
        let if_so = "if they are edges of a view, this is not the whole part)";
        let beside = format!(
            "7 lines in other kinds of lines beside the views that close nothing and belong to no size ({if_so}"
        );
        assert_eq!(
            says(&beside),
            "7 lines beside the views: are they edges of the part?"
        );
        let inside = "1 line inside of the front view, in another width than its edges (if it is an edge, this is not the whole part)";
        assert_eq!(
            says(inside),
            "1 line inside of the front view: is it an edge of the part?"
        );
        let shape = "1 closed shape in another kind of line, in line with no view, such as the frame of the sheet (if one is a view of the part, this is not the whole part)";
        assert_eq!(
            says(shape),
            "1 closed shape beside the views: is it a view of the part?"
        );
        assert_eq!(says("the note \"2 X 45°\""), "The note \"2 X 45°\"");
    }
}
