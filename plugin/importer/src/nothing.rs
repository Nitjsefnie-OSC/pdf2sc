//! What a person can do when no size was found, for each of the reasons that the reader gives (#187). The next step for each
//! stands in reasons.txt.
//! Provenance: original code.

use crate::part::Why;
use pdf2sc_reader::sizes::NoSizes;

fn quoted(texts: &[String]) -> String {
    let texts: Vec<String> = texts.iter().map(|t| format!("\"{t}\"")).collect();
    texts.join("; ")
}

pub fn why(why: &NoSizes) -> Why {
    let (rule, more) = match why {
        NoSizes::Picture => (
            "it is a scan or a photo, and only text is read here",
            "Take the PDF that the CAD program saved, or the web page, which reads scans.".into(),
        ),
        NoSizes::PartPicture => (
            "its drawing is a picture, and only text is read here",
            "Take the PDF that the CAD program saved, or the web page, which reads such a picture.".into(),
        ),
        NoSizes::Alone { texts } => (
            "no number on it stands at a line of the drawing",
            format!("These have a number: {}.", quoted(texts)),
        ),
        NoSizes::Drawn => (
            "its numbers are drawn as lines, and only text is read here",
            "Save the PDF again so that its texts stay text, when the CAD program can do that. Or take the web page, which reads such a sheet as a picture.".into(),
        ),
        NoSizes::NotUnderstood { texts, strange } => {
            let mut more = if texts.is_empty() {
                String::from("No text of it has a number.")
            } else {
                format!("These have a number: {}.", quoted(texts))
            };
            if *strange {
                more += " The file does not say which letters some of its signs are. Save the PDF again with other letters.";
            }
            ("it has text, but none of it was understood as a size", more)
        }
        NoSizes::Nothing => ("no size was found on it", String::new()),
    };
    Why {
        more,
        ..Why::new(rule)
    }
}
