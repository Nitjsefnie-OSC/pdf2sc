//! What SolidCraft shows in a box after each import: one line about the part, and more only when something is missing or was
//! taken without the drawing saying it.
//! Provenance: original code; the fields are those of SolidCraft's report for importers (docs/plugins.md, v0.75.0).

use crate::part::{Params, Why};
use crate::sizes::Read;
use crate::unit::{Against, WRONG};
use pdf2sc_plugin::short;
use pdf2sc_reader::Page;
use pdf2sc_reader::sizes::{Aside, Topic};
use serde_json::{Value, json};

/// Letters of one message. The rest of a long list stands on the drawing.
const LONG: usize = 900;
/// Letters of the first line. With more of them SolidCraft 0.75.0 does not open the drawing at all.
const LINE: usize = 240;

pub struct Report {
    what: String,
    summary: String,
    items: Vec<Value>,
    /// What stands on the sheet and is in no size.
    pub asides: Vec<Aside>,
    /// The unit that the person chose is not the one of the drawing.
    pub against: Option<Against>,
}

/// What was not sure when the sizes were read.
pub struct Said {
    about: Vec<(&'static str, String)>,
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

/// `the 1 size is`, `the 14 sizes are`
fn sizes_are(n: usize) -> String {
    if n == 1 {
        "1 size is".into()
    } else {
        format!("{n} sizes are")
    }
}

/// How SolidCraft shows it: its severity, its code and its title.
fn shown(topic: Topic) -> [&'static str; 3] {
    match topic {
        Topic::General => ["degraded", "general", "The general tolerance is not used"],
        Topic::Tolerances => ["degraded", "tolerances", "Tolerances that no size has"],
        Topic::NoNumber => ["degraded", "no_number", "A size may be missing"],
        Topic::Unseen => ["degraded", "unseen", "Texts that nobody sees"],
        Topic::Hidden => ["degraded", "hidden", "Texts that may be hidden"],
        Topic::Comments => ["degraded", "comments", "Comments in the file"],
        Topic::Scales => ["degraded", "scales", "More than one scale"],
        Topic::Notes => ["degraded", "notes", "Notes that are not used"],
        Topic::Marks => ["degraded", "marks", "Signs that are not read"],
        Topic::TitleBlock => ["degraded", "title_block", "In the title block"],
        Topic::Pictures => ["info", "pictures", "Pictures on the page"],
        Topic::Plan => ["info", "plan", "Numbers in circles"],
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
            asides: Vec::new(),
            against: None,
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

    fn aside(&mut self, wanted: fn(Topic) -> bool) {
        for a in std::mem::take(&mut self.asides) {
            if wanted(a.topic) {
                let [severity, code, title] = shown(a.topic);
                self.add(severity, code, title, &a.text);
            }
        }
    }

    /// A unit from the last drawing can still be chosen, so this stands in the first line. All sizes are doubtful then, and there
    /// is no room to say both.
    fn doubt(&mut self, params: &Params) -> String {
        let against = self.against.take();
        against.map_or_else(
            || doubtful(params),
            |a| format!("{} Check each size.", a.line),
        )
    }

    /// The first line alone must not sound as if all were well. Each point counts, however mild: it can be what is missing.
    fn point_to_items(&mut self) {
        if !self.items.is_empty() {
            self.summary += " Look at the points of this report too.";
        }
    }

    fn said(&mut self, said: &Said) {
        self.aside(|_| true);
        for (title, text) in &said.about {
            self.add("degraded", "drawing", title, text);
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

    pub fn review(&mut self, params: &Params, not: &[String]) {
        let all = sizes_are(params.all.len());
        let doubt = self.doubt(params);
        self.summary = format!(
            "{} is open, and its {all} in Parameters. No part is built: you chose to review first. {doubt}",
            self.what,
        );
        if !not.is_empty() {
            let text = format!("On the drawing, and not in Parameters: {}.", not.join("; "));
            self.add("degraded", "left", "No parameter", &text);
        }
        self.point_to_items();
    }

    pub fn part(&mut self, params: &Params, said: &Said, assumed: &[String], not: &[String]) {
        let page = if self.what.starts_with("Page") {
            format!(" of {}", self.what.to_lowercase())
        } else {
            String::new()
        };
        let doubt = self.doubt(params);
        self.summary = format!("The part{page} is built, and nobody has checked it yet. {doubt}");
        self.said(said);
        if !assumed.is_empty() {
            let text = format!("{}.", first_large(&assumed.join("; ")));
            self.add("degraded", "assumed", "Taken as it usually is", &text);
        }
        if !not.is_empty() {
            let text = format!("On the drawing, and not in the part: {}.", not.join("; "));
            self.add("degraded", "left", "Not built", &text);
        }
        self.point_to_items();
    }

    /// The sheet is there, and no part. One line says why; the box shows more behind it.
    pub fn no_part(&mut self, why: &Why) {
        self.items
            .retain(|i| i["code"] != "unused" && i["title"] != WRONG);
        // In a wrong unit a good sheet can give no part, and the reason then sends the person to the wrong place.
        let mut against = String::new();
        if let Some(a) = self.against.take() {
            against = format!(" {}", a.line);
            let text = format!(
                "{} If you did not mean to choose it, open the drawing again with the Unit \"From the drawing\".",
                a.whole
            );
            self.add("degraded", "drawing", WRONG, &text);
        }
        // These can be the reason. The others are about a part that is there.
        self.aside(|topic| {
            use Topic::{Comments, Hidden, NoNumber, Pictures, Scales, Unseen};
            matches!(
                topic,
                NoNumber | Unseen | Hidden | Comments | Scales | Pictures
            )
        });
        self.summary = format!(
            "{} is open.{against} No part is built: {}.",
            self.what, why.line
        );
        if !why.more.is_empty() {
            self.add("dropped", "part", "Why there is no part", &why.more);
        }
    }

    pub fn json(self) -> Value {
        json!({"summary": short(&self.summary, LINE), "items": self.items})
    }
}
