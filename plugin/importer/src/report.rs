//! What SolidCraft shows in a box after each import (#188): the first line says how it stands and the one thing to do next, and
//! each row below is a whole message, short enough to be read there. What can never matter for the part has no row (rows.rs).
//! Provenance: original code; the fields are those of SolidCraft's report for importers (docs/plugins.md, v0.75.0).

use crate::kept::Kept;
use crate::part::{Built, Params, Why};
use crate::rows::{assumed, behind, fresh, large, left, of_topic, split, unread};
use crate::sizes::Read;
use crate::thick;
use crate::unit::Against;
use crate::words::{Next, plain};
use pdf2sc_plugin::short;
use pdf2sc_reader::Page;
use pdf2sc_reader::sizes::{Aside, Topic};
use serde_json::{Value, json};
use std::collections::HashSet;

/// Letters that a row shows for sure. SolidCraft 0.75.0 cuts a longer one off with "...": its own test
/// `import_report_shows_whole_type_labels_and_notes` holds a row of 68 in a window of 1280 x 720. A smaller one can cut it off.
pub const ROW: usize = 68;
/// Rows. A sheet with more is no simple part, or it is meant to do harm. A question about a size is never cut off.
const MOST: usize = 200;
/// Letters of the text behind a row.
const LONG: usize = 900;
/// Letters of the first line. With more of them SolidCraft 0.75.0 does not open the drawing at all.
const LINE: usize = 240;

/// Something that is not in the part: SolidCraft puts "Left out" before it, and shows these first.
const LEFT: &str = "dropped";
/// Something to look at: "Note".
const LOOK: &str = "info";

/// One message, which can take more than one row.
struct Point {
    severity: &'static str,
    code: &'static str,
    text: String,
    behind: String,
}

impl Point {
    /// Which points are cut off first when there are too many: texts of the sheet, then others. None: never.
    fn cut(&self) -> Option<u8> {
        match self.code {
            "notes" | "marks" | "title_block" | "hidden" => Some(0),
            "check" | "part" | "about" | "unit" | "drawing" => None,
            _ => Some(1),
        }
    }
}

pub struct Report {
    /// Which page it is, when the file has more.
    page: String,
    summary: String,
    points: Vec<Point>,
    /// What stands on the sheet and is in no size.
    pub asides: Vec<Aside>,
    from: From,
    /// The unit that the person chose is not the one of the drawing.
    pub against: Option<Against>,
    /// What the first line says of the chosen unit when there is a part.
    pub chose: Option<String>,
    /// The rows about the thickness that the person typed.
    pub typed: Vec<[String; 2]>,
}

/// What was opened, and so where the person finds the drawing.
#[derive(Clone, Copy, PartialEq, Eq)]
enum From {
    /// The sheet is a picture in the design.
    Picture,
    /// No picture of it could be made: its lines are a sketch.
    Lines,
    /// A file of sizes: the drawing is not in it.
    File,
}

/// What was not sure when the sizes were read.
pub struct Said {
    /// One row for all sizes.
    unit: Option<[String; 2]>,
    about: Vec<[String; 2]>,
    unused: Vec<[String; 2]>,
    material: Option<String>,
}

impl Said {
    pub fn new(read: &Read) -> Self {
        Said {
            unit: read.unit.clone(),
            about: read.about.clone(),
            unused: read.unused.clone(),
            material: read.file.drawing.title_block.material.clone(),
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
            points: Vec::new(),
            asides: Vec::new(),
            from: if painted { From::Picture } else { From::Lines },
            against: None,
            chose: None,
            typed: Vec::new(),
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

    /// Of a file that the web page saved (saved.rs).
    pub fn of_a_file() -> Self {
        Report {
            page: String::new(),
            summary: String::new(),
            points: Vec::new(),
            asides: Vec::new(),
            from: From::File,
            against: None,
            chose: None,
            typed: Vec::new(),
        }
    }

    fn add(&mut self, severity: &'static str, code: &'static str, text: &str, behind: &str) {
        // SolidCraft opens no design whose report has an empty message.
        let behind = if behind.is_empty() { text } else { behind };
        self.points.push(Point {
            severity,
            code,
            text: short(text, LONG),
            behind: short(behind, LONG),
        });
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

    fn typed(&mut self) {
        for [row, more] in std::mem::take(&mut self.typed) {
            self.add(LOOK, "drawing", &row, &more);
        }
    }

    fn unused(&mut self, said: &Said) {
        for [size, why] in &said.unused {
            let row = format!("The size \"{size}\": {why}");
            self.add(LEFT, "unused", &row, "Nothing was made from it.");
        }
    }

    /// Also each doubtful size with its value and what is asked about it: these are the first that begin with "Note".
    fn said(&mut self, said: &Said, params: &Params) {
        self.unused(said);
        if let Some([row, more]) = &said.unit {
            self.add(LOOK, "unit", row, more);
        }
        for [row, more] in &params.checks {
            self.add(LOOK, "check", row, more);
        }
        for [row, more] in &said.about {
            self.add(LOOK, "drawing", row, more);
        }
        self.typed();
        self.aside(|_| true);
    }

    fn left(&mut self, not: &[String]) {
        for text in not {
            if let Some(row) = left(text) {
                self.add(LEFT, "left", &row, &format!("{}.", large(text)));
            }
        }
    }

    /// `all`: what to do when there is no point below; `some`: when there is one. SolidCraft shows all that is left out before the
    /// questions, so the first line has their number.
    fn next(&mut self, how: &str, params: &Params, all: &str, some: &str) {
        let next = if self.points.is_empty() { all } else { some };
        let sizes = params.all.len();
        // A unit from the last drawing can still be chosen, so this stands in the first line. There is no room for the number of
        // doubtful sizes too: each has its row, and to check each size is more.
        let doubt = match (self.chose.take(), params.asked.len()) {
            (Some(line), _) => format!(" {line} Check each size."),
            (None, 0) => String::new(),
            (None, 1) => format!(" 1 of its {sizes} sizes is doubtful: look for \"Check\" below."),
            (None, n) => {
                format!(" {n} of its {sizes} sizes are doubtful: look for \"Check\" below.")
            }
        };
        self.summary = format!("{}{how}{doubt} Next: {next}.", self.page);
    }

    /// The person wants to see the sizes first.
    pub fn review(&mut self, said: &Said, params: &Params, not: &[String]) {
        self.left(not);
        self.said(said, params);
        let how = match params.all.len() {
            1 => "The sheet is open, with 1 size in Parameters and no part.".to_string(),
            n => format!("The sheet is open, with {n} sizes in Parameters and no part."),
        };
        self.next(
            &how,
            params,
            "check each size against the sheet",
            "check the points below against the sheet",
        );
    }

    pub fn part(&mut self, said: &Said, built: &Built) {
        self.left(&built.not);
        self.said(said, &built.params);
        for text in &built.assumed {
            if let Some(row) = assumed(text, &built.params) {
                self.add(LOOK, "assumed", &row, &format!("{}.", large(text)));
            }
        }
        // The finished part comes alone, so the line says where the drawing is.
        let (how, drawing) = match self.from {
            From::Picture => (
                "The part is built, but nobody has checked it yet.",
                "the drawing, which is hidden: press its eye under Canvases",
            ),
            From::Lines => (
                "The part is built, but nobody has checked it yet.",
                "the drawing, which is hidden: press its eye under Sketches",
            ),
            From::File => ("The part is built from the saved sizes.", "your drawing"),
        };
        self.next(
            how,
            &built.params,
            &format!("compare it with {drawing}"),
            &format!("check the points below against {drawing}"),
        );
    }

    /// The sheet is there, and no part: why, and what to do. `said`: when the sizes were read. `kept`: what is there instead.
    pub fn no_part(&mut self, why: &Why, said: Option<&Said>, mut kept: Kept) {
        let (mut reason, next) = plain(&why.rule);
        let unread = unread(&self.asides);
        let material = said.and_then(|s| s.material.as_ref());
        let thick = thick::named(&mut reason, &self.asides, material);
        // In a wrong unit a good sheet can give no part, and the reason alone would send the person to the wrong place.
        let against = self.against.take();
        let can_be_why = against.as_ref().is_some_and(|a| a.can_be_why);
        let if_right = can_be_why.then(|| format!("If the unit is right: {}", next.said()));
        let if_right = if_right.unwrap_or_default();
        let more = [why.about.as_str(), &why.more, &if_right, next.more()].map(str::trim);
        let more: Vec<&str> = more.into_iter().filter(|m| !m.is_empty()).collect();
        self.add(
            LEFT,
            "part",
            &format!("No part: {reason}."),
            &more.join(" "),
        );
        let (mut line, mut next) = (String::new(), next);
        if let Some(against) = against {
            line = format!(" {}", against.line);
            if can_be_why {
                next = Next::Other("open this PDF again and check its Unit");
            }
            let more = format!(
                "{} If you did not mean to choose it, open the drawing again with the Unit \"From the drawing\".",
                against.whole
            );
            self.add(LOOK, "unit", &against.row(), &more);
            kept.unit = None;
            kept.other_unit = !can_be_why;
        }
        // A list of all views is no row, but for a file: its form asks for their numbers.
        let of_a_file = self.from == From::File;
        let about = why.about.split("; on the sheet are ").next();
        let about = about.filter(|_| !of_a_file).unwrap_or(&why.about);
        let about = about.trim_end_matches('.');
        if !about.is_empty() && (of_a_file || !about.contains("on the sheet are ")) {
            self.add(LOOK, "about", &format!("Look here: {about}"), "");
        }
        self.typed();
        for (code, row, more) in kept.rows() {
            self.add(LOOK, code, &row, more);
        }
        if of_a_file {
            self.left(&kept.not);
        }
        // A size that was found and cannot be used can be the very one that the part needs.
        if let Some(said) = said {
            self.unused(said);
        }
        for text in &unread {
            let row = format!("The text \"{text}\": is it a size? It was not read as one");
            self.add(LEFT, "unread", &row, "The part may need it.");
        }
        for text in thick.iter().filter(|t| !unread.contains(t)) {
            let row = format!("The text \"{text}\": does it say how thick the part is?");
            self.add(LEFT, "unread", &row, "If it does, type that number.");
        }
        // These can be the reason. The others are about a part that is there.
        self.aside(|topic| {
            use Topic::{Comments, Hidden, NoNumber, Pictures, Scales, Unseen};
            matches!(
                topic,
                NoNumber | Unseen | Hidden | Comments | Scales | Pictures
            )
        });
        self.summary = if of_a_file {
            kept.line(next)
        } else {
            format!(
                "{}{}{line} Next: {}",
                self.page,
                kept.how(),
                kept.next(next)
            )
        };
    }

    /// So many points that the rest fits, the last ones first.
    fn cut(&mut self) {
        let long = |p: &Point| split(&p.text, ROW).len();
        let mut rows: usize = self.points.iter().map(long).sum();
        let before = self.points.len();
        for turn in [0, 1] {
            for i in (0..self.points.len()).rev() {
                if rows <= MOST {
                    break;
                }
                if self.points[i].cut() == Some(turn) {
                    rows -= long(&self.points.remove(i));
                }
            }
        }
        let row = match before - self.points.len() {
            0 => return,
            1 => "1 more point: this sheet has too many to list".to_string(),
            n => format!("{n} more points: this sheet has too many to list"),
        };
        self.add(LEFT, "more", &row, "Look at the drawing itself.");
    }

    pub fn json(mut self) -> Value {
        self.cut();
        let mut items = Vec::new();
        let mut there = HashSet::new();
        for p in &self.points {
            for (i, title) in fresh(&p.text, ROW, p.severity, &mut there)
                .into_iter()
                .enumerate()
            {
                let message = if i == 0 { &p.behind } else { "It goes on." };
                items.push(json!({
                    "severity": p.severity, "code": p.code, "title": title, "subject": "", "message": message,
                }));
            }
        }
        json!({"summary": short(&self.summary, LINE), "items": items})
    }
}
