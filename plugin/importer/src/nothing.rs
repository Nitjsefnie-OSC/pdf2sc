//! What a person can do when no size was found, for each of the reasons that the reader gives (#187). The next step for each
//! stands in reasons.txt.
//! Provenance: original code.

use crate::part::Why;
use pdf2sc_reader::sizes::NoSizes;

pub fn why(why: &NoSizes) -> Why {
    let (rule, more) = match why {
        NoSizes::Picture => (
            "it is a scan or a photo, and only text is read here",
            "Take the PDF that the CAD program saved, or the web page, which reads scans.".into(),
        ),
        NoSizes::Drawn => (
            "its numbers are drawn as lines, and only text is read here",
            "Save the PDF again so that its texts stay text, when the CAD program can do that. Or take the web page, which reads such a sheet as a picture.".into(),
        ),
        NoSizes::NotUnderstood { texts, strange } => {
            let texts: Vec<String> = texts.iter().map(|t| format!("\"{t}\"")).collect();
            let mut more = if texts.is_empty() {
                String::from("No text of it has a number.")
            } else {
                format!("These have a number: {}.", texts.join("; "))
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
