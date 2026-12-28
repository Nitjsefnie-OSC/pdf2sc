//! What SolidCraft shows in a box after each import: one line about the part, and more only when something is missing or was
//! taken without the drawing saying it.
//! Provenance: original code; the fields are those of SolidCraft's report for importers (docs/plugins.md, v0.75.0).

use crate::part::{Params, Why};
use crate::sizes::Read;
use pdf2sc_plugin::short;
use pdf2sc_reader::Page;
use serde_json::{Value, json};

/// Letters of one message. The rest of a long list stands on the drawing.
const LONG: usize = 900;

pub struct Report {
    what: String,
    summary: String,
    items: Vec<Value>,
}

/// What was not sure when the sizes were read.
pub struct Said {
    about: Vec<String>,
    unused: Vec<String>,
}

impl Said {
    pub fn new(read: &Read) -> Self {
        Said {
            about: read.about.clone(),
            unused: read.unused.clone(),
        }
    }
}

fn first_large(text: &str) -> String {
    let mut all = text.chars();
    all.next()
        .map_or(String::new(), |c| c.to_uppercase().chain(all).collect())
}

/// `2 of its 14 sizes are doubtful: ...`
fn doubtful(params: &Params) -> String {
    let marked = "in Parameters: look for \"check this\"";
    match (params.doubtful, params.all.len()) {
        (0, _) => "No size of it is marked as doubtful.".into(),
        (1, all) => format!("1 of its {all} sizes is doubtful, and marked {marked}."),
        (n, all) => format!("{n} of its {all} sizes are doubtful, and marked {marked}."),
    }
}

impl Report {
    pub fn new(page: &Page, pages: usize, painted: bool) -> Self {
        let mut out = Report {
            what: if pages > 1 {
                format!("Page 1 of {pages}")
            } else {
                "The drawing".into()
            },
            summary: String::new(),
            items: Vec::new(),
        };
        if page.font_missing {
            out.add(
                "degraded",
                "font",
                "Some texts may be missing",
                "A font of this PDF could not be read. Compare the numbers with the PDF.",
            );
        }
        if page.unsure > 0 {
            out.add(
                "degraded",
                "unsure",
                "Some lines may not be right",
                "The PDF may hide them, or gives them no place on the sheet. Compare the lines with the picture.",
            );
        }
        if !painted {
            out.add(
                "degraded",
                "picture",
                "The picture of the sheet is missing",
                "Only its lines are here.",
            );
        }
        out
    }

    fn add(&mut self, severity: &str, code: &str, title: &str, message: &str) {
        self.items.push(json!({
            "severity": severity, "code": code, "title": title, "subject": "", "message": short(message, LONG),
        }));
    }

    fn said(&mut self, said: &Said) {
        for text in &said.about {
            self.add(
                "degraded",
                "drawing",
                "Taken without the drawing saying it",
                text,
            );
        }
        if !said.unused.is_empty() {
            let text = format!(
                "They stand on the drawing, and nothing was made from them: {}.",
                said.unused.join("; ")
            );
            self.add("degraded", "unused", "Sizes that are not used", &text);
        }
    }

    /// The person wants to see the sizes first.
    pub fn about(&mut self, read: &Read) {
        self.said(&Said::new(read));
    }

    pub fn review(&mut self, params: &Params) {
        let all = params.all.len();
        self.summary = format!(
            "{} is open, and its {all} sizes are in Parameters. No part is built: you chose to review first. {}",
            self.what,
            doubtful(params)
        );
    }

    pub fn part(&mut self, params: &Params, said: &Said, assumed: &[String], not: &[String]) {
        let page = if self.what.starts_with("Page") {
            format!(" of {}", self.what.to_lowercase())
        } else {
            String::new()
        };
        self.summary = format!(
            "The part{page} is built, and nobody has checked it yet. {}",
            doubtful(params)
        );
        self.said(said);
        if !assumed.is_empty() {
            let text = format!("{}.", first_large(&assumed.join("; ")));
            self.add("degraded", "assumed", "Taken as it usually is", &text);
        }
        if !not.is_empty() {
            let text = format!("On the drawing, and not in the part: {}.", not.join("; "));
            self.add("info", "left", "Not built", &text);
        }
    }

    /// The sheet is there, and no part. One line says why; the box shows more behind it.
    pub fn no_part(&mut self, why: &Why) {
        self.items.retain(|i| i["code"] != "unused");
        self.summary = format!("{} is open. No part is built: {}.", self.what, why.line);
        if !why.more.is_empty() {
            self.add("dropped", "part", "Why there is no part", &why.more);
        }
    }

    pub fn json(self) -> Value {
        json!({"summary": self.summary, "items": self.items})
    }
}
