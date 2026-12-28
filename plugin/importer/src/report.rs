//! What SolidCraft shows in a box after each import (#188): the first line says how it stands and the one thing to do next, and
//! each row below is a whole message, short enough to be read there. What can never matter for the part has no row (rows.rs).
//! Provenance: original code; the fields are those of SolidCraft's report for importers (docs/plugins.md, v0.75.0).

use crate::part::{Built, Params, Why};
use crate::rows::{assumed, behind, large, left, of_topic, split};
use crate::sizes::Read;
use crate::words::plain;
use pdf2sc_plugin::short;
use pdf2sc_reader::Page;
use pdf2sc_reader::sizes::{Aside, Topic};
use serde_json::{Value, json};

/// Letters that a row shows for sure. SolidCraft 0.75.0 cuts a longer one off with "...": its own test
/// `import_report_shows_whole_type_labels_and_notes` holds a row of 68 in its smallest window.
pub const ROW: usize = 68;
/// Rows. A sheet with more is no simple part, or it is meant to do harm.
const MOST: usize = 200;
/// Letters of the text behind a row.
const LONG: usize = 900;

/// Something that is not in the part: SolidCraft puts "Left out" before it, and shows these first.
const LEFT: &str = "dropped";
/// Something to look at: "Note".
const LOOK: &str = "info";

pub struct Report {
    /// Which page it is, when the file has more.
    page: String,
    summary: String,
    items: Vec<Value>,
    /// What stands on the sheet and is in no size.
    pub asides: Vec<Aside>,
}

/// What was not sure when the sizes were read.
pub struct Said {
    about: Vec<[String; 2]>,
    unused: Vec<[String; 2]>,
}

impl Said {
    pub fn new(read: &Read) -> Self {
        Said {
            about: read.about.clone(),
            unused: read.unused.clone(),
        }
    }
}

impl Report {
    pub fn new(page: &Page, pages: usize, painted: bool) -> Self {
        let mut out = Report {
            page: if pages > 1 {
                format!("This is page 1 of {pages}. ")
            } else {
                String::new()
            },
            summary: String::new(),
            items: Vec::new(),
            asides: Vec::new(),
        };
        if page.font_missing {
            out.add(
                LOOK,
                "font",
                "Some signs may be missing: compare the numbers with the PDF",
                "A font of this PDF could not be read.",
            );
        }
        if page.unsure > 0 {
            out.add(
                LOOK,
                "unsure",
                "Some lines may not be on the drawing: compare with the picture",
                "The PDF may hide them, or gives them no place on the sheet.",
            );
        }
        if !painted {
            out.add(
                LEFT,
                "picture",
                "The picture of the sheet: only its lines are here",
                "",
            );
        }
        out
    }

    /// One message, in more than one row when it is too long for one: nothing of it is cut off.
    fn add(&mut self, severity: &str, code: &str, row: &str, behind: &str) {
        // SolidCraft opens no design whose report has an empty message.
        let behind = if behind.is_empty() { row } else { behind };
        for (i, title) in split(&short(row, LONG), ROW).into_iter().enumerate() {
            let message = if i == 0 { behind } else { "It goes on." };
            self.items.push(json!({
                "severity": severity, "code": code, "title": title, "subject": "", "message": short(message, LONG),
            }));
        }
    }

    fn aside(&mut self, wanted: fn(Topic) -> bool) {
        for a in std::mem::take(&mut self.asides) {
            if !wanted(a.topic) {
                continue;
            }
            let look = matches!(a.topic, Topic::Hidden | Topic::Scales | Topic::Plan);
            let severity = if look { LOOK } else { LEFT };
            let (code, more) = behind(a.topic);
            for row in of_topic(&a) {
                self.add(severity, code, &row, more);
            }
        }
    }

    fn said(&mut self, said: &Said) {
        for [size, why] in &said.unused {
            let row = format!("The size \"{size}\": {why}");
            self.add(LEFT, "unused", &row, "Nothing was made from it.");
        }
        self.aside(|_| true);
        for [row, more] in &said.about {
            self.add(LOOK, "drawing", row, more);
        }
    }

    /// Each doubtful size with its value and what is asked about it.
    fn checks(&mut self, params: &Params) {
        for [row, more] in &params.checks {
            self.add(LOOK, "check", row, more);
        }
    }

    fn left(&mut self, not: &[String]) {
        for text in not {
            if let Some(row) = left(text) {
                self.add(LEFT, "left", &row, &format!("{}.", large(text)));
            }
        }
    }

    /// `all`: what to do when there is no point below; `some`: when there is one.
    fn next(&mut self, how: &str, all: &str, some: &str) {
        let next = if self.items.is_empty() { all } else { some };
        self.summary = format!("{}{how} Next: {next}.", self.page);
    }

    /// The person wants to see the sizes first.
    pub fn review(&mut self, said: &Said, params: &Params, not: &[String]) {
        self.left(not);
        self.said(said);
        self.checks(params);
        let how = match params.all.len() {
            1 => "The sheet is open, with 1 size in Parameters and no part.".to_string(),
            n => format!("The sheet is open, with {n} sizes in Parameters and no part."),
        };
        self.next(
            &how,
            "check each size against the sheet",
            "check the points below against the sheet",
        );
    }

    pub fn part(&mut self, said: &Said, built: &Built) {
        self.left(&built.not);
        self.said(said);
        self.checks(&built.params);
        for text in &built.assumed {
            if let Some(row) = assumed(text, &built.params) {
                self.add(LOOK, "assumed", &row, &format!("{}.", large(text)));
            }
        }
        self.next(
            "The part is built, but nobody has checked it yet.",
            "compare it with the sheet beside it",
            "check the points below against the sheet beside it",
        );
    }

    /// The sheet is there, and no part: why, and what to do.
    pub fn no_part(&mut self, why: &Why) {
        let (said, next) = plain(&why.rule);
        let more = [why.about.as_str(), &why.more, next.more()].map(str::trim);
        let more: Vec<&str> = more.into_iter().filter(|m| !m.is_empty()).collect();
        self.add(LEFT, "part", &format!("No part: {said}."), &more.join(" "));
        // A list of all views is no row.
        let about = why.about.split("; on the sheet are ").next();
        let about = about.unwrap_or_default().trim_end_matches('.');
        if !about.is_empty() && !about.contains("on the sheet are ") {
            self.add(LOOK, "about", &format!("Look here: {about}"), "");
        }
        // These can be the reason. The others are about a part that is there.
        self.aside(|topic| {
            use Topic::{Comments, Hidden, NoNumber, Pictures, Scales, Unseen};
            matches!(
                topic,
                NoNumber | Unseen | Hidden | Comments | Scales | Pictures
            )
        });
        self.summary = format!("{}There is no part yet. Next: {}", self.page, next.said());
    }

    pub fn json(mut self) -> Value {
        if self.items.len() > MOST {
            let more = self.items.len() - MOST;
            self.items.truncate(MOST);
            let row = format!("{more} more points: this sheet has too many to list");
            self.add(LEFT, "more", &row, "Look at the drawing itself.");
        }
        json!({"summary": self.summary, "items": self.items})
    }
}
