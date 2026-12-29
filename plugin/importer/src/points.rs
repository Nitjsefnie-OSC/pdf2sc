//! The rows of the report (report.rs): how long each one is, which come first, and which are cut off when a sheet has too many.
//! Provenance: original code; the fields are those of SolidCraft's report for importers (docs/plugins.md, v0.75.0).

use crate::rows::{fresh, split};
use pdf2sc_plugin::short;
use serde_json::{Value, json};
use std::collections::HashSet;

/// Letters that a row shows for sure. SolidCraft 0.75.0 cuts a longer one off with "...": its own test
/// `import_report_shows_whole_type_labels_and_notes` holds a row of 68 in a window of 1280 x 720. A smaller one can cut it off.
pub const ROW: usize = 68;
/// Rows. A sheet with more is no simple part, or it is meant to do harm. A question about a size is never cut off.
const MOST: usize = 200;
/// Letters of the text behind a row.
const LONG: usize = 900;
/// Letters of what the reason is about, over all its rows: a list of 200 sizes, each with its number.
const LIST: usize = 5000;

/// Something that is not in the part: SolidCraft puts "Left out" before it, and shows these first.
pub const LEFT: &str = "dropped";
/// Something to look at: "Note".
pub const LOOK: &str = "info";
/// What the reason is about.
pub const ABOUT: &str = "about";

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
            "check" | "part" | "odd" | ABOUT | "unit" | "drawing" => None,
            _ => Some(1),
        }
    }
}

#[derive(Default)]
pub struct Points(Vec<Point>);

impl Points {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn add(&mut self, severity: &'static str, code: &'static str, text: &str, behind: &str) {
        // SolidCraft opens no design whose report has an empty message.
        let behind = if behind.is_empty() { text } else { behind };
        self.0.push(Point {
            severity,
            code,
            text: short(text, if code == ABOUT { LIST } else { LONG }),
            behind: short(behind, LONG),
        });
    }

    /// Before all others.
    pub fn first(&mut self, severity: &'static str, code: &'static str, text: &str, behind: &str) {
        self.add(severity, code, text, behind);
        self.0.rotate_right(1);
    }

    /// So many points that the rest fits, the last ones first.
    fn cut(&mut self) {
        let long = |p: &Point| split(&p.text, ROW).len();
        let mut rows: usize = self.0.iter().map(long).sum();
        let before = self.0.len();
        for turn in [0, 1] {
            for i in (0..self.0.len()).rev() {
                if rows <= MOST {
                    break;
                }
                if self.0[i].cut() == Some(turn) {
                    rows -= long(&self.0.remove(i));
                }
            }
        }
        let row = match before - self.0.len() {
            0 => return,
            1 => "1 more point: this sheet has too many to list".to_string(),
            n => format!("{n} more points: this sheet has too many to list"),
        };
        self.add(LEFT, "more", &row, "Look at the drawing itself.");
    }

    pub fn items(mut self) -> Vec<Value> {
        self.cut();
        let mut items = Vec::new();
        let mut there = HashSet::new();
        for p in &self.0 {
            let rows = fresh(&p.text, ROW, p.severity, &mut there);
            for (i, title) in rows.into_iter().enumerate() {
                let message = if i == 0 { &p.behind } else { "It goes on." };
                items.push(json!({
                    "severity": p.severity, "code": p.code, "title": title, "subject": "", "message": message,
                }));
            }
        }
        items
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The person sees all of them before the tick.
    #[test]
    fn a_long_list_of_sizes_is_whole() {
        let all: Vec<String> = (0..200).map(|i| format!("{}.25 mm", 1000 + i)).collect();
        let mut points = Points::default();
        points.add(LOOK, ABOUT, &format!("Look here: {}", all.join(", ")), "");
        let items = points.items();
        let rows: Vec<&str> = items.iter().filter_map(|i| i["title"].as_str()).collect();
        let text = rows.join(" ");
        for size in &all {
            assert!(
                text.contains(size.split(' ').next().unwrap_or_default()),
                "{size}"
            );
        }
    }
}
