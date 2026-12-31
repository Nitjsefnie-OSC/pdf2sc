//! Inspection helpers for the one-part-or-several test (#360): runs `pdf2sc_importer::open` without
//! SolidCraft and classifies what the importer built or reported.
//! Provenance: original code.

use pdf2sc_importer::compare::Host;
use pdf2sc_importer::{Want, open};
use serde_json::Value;
use std::path::Path;

const PICTURE_MARK: &str = "Check this: it was read from a picture.";

/// What a guess says when it is about which shapes belong together.
const ABOUT_VIEWS: [&str; 2] = ["it could be a flat plate", "do not line up"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Truth {
    OnePart,
    SeveralParts(usize),
    NotSure,
}

impl Truth {
    pub fn label(self) -> String {
        match self {
            Self::OnePart => "one part".into(),
            Self::SeveralParts(n) => format!("several parts ({n})"),
            Self::NotSure => "not sure".into(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Right,
    Wrong,
    WrongAndSilent,
}

impl Outcome {
    pub fn name(self) -> &'static str {
        match self {
            Self::Right => "right",
            Self::Wrong => "wrong",
            Self::WrongAndSilent => "wrong and silent",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "wrong" => Some(Self::Wrong),
            "wrong and silent" => Some(Self::WrongAndSilent),
            _ => None,
        }
    }
}

pub enum Seen {
    BuiltSilent,
    BuiltMarked { asks_several: bool, detail: String },
    Several(String),
    NotSure(String),
    Other(String),
    Refused(String),
}

impl Seen {
    pub fn describe(&self) -> String {
        match self {
            Self::BuiltSilent => "built one part (silent)".into(),
            Self::BuiltMarked { detail, .. } => format!("built one part (marked: {detail})"),
            Self::Several(why) => format!("several parts ({why})"),
            Self::NotSure(why) => format!("not sure ({why})"),
            Self::Other(why) => format!("no part ({why})"),
            Self::Refused(why) => format!("refused ({why})"),
        }
    }
}

#[derive(Default)]
struct Capture {
    staged: Option<Value>,
}

impl Host for Capture {
    fn stage(&mut self, design: &str) -> Result<(), String> {
        if self.staged.is_none() {
            self.staged = serde_json::from_str(design).ok();
        }
        Err("capture only".into())
    }

    fn run(&mut self, _: &str, _: &Value) -> Result<Value, String> {
        Err("capture only".into())
    }
}

fn param_doubts(design: &Value, ignore_picture: bool) -> Vec<String> {
    let mut out = Vec::new();
    let Some(params) = design["params"].as_array() else {
        return out;
    };
    for p in params {
        let Some(comment) = p["comment"].as_str() else {
            continue;
        };
        let Some(rest) = comment.strip_prefix("?? check this: ") else {
            continue;
        };
        let body = rest.split(" [pdf2sc").next().unwrap_or(rest).trim();
        let cleaned = if ignore_picture {
            body.replace(PICTURE_MARK, "").trim().to_string()
        } else {
            body.to_string()
        };
        if !cleaned.is_empty() && !out.contains(&cleaned) {
            out.push(cleaned);
        }
    }
    out
}

fn first_item(report: &Value) -> (String, String) {
    let items = report["items"].as_array();
    let first = items.and_then(|all| {
        all.iter()
            .find(|i| {
                i["title"]
                    .as_str()
                    .is_some_and(|t| t.starts_with("No part:"))
            })
            .or_else(|| all.first())
    });
    let title = first
        .and_then(|i| i["title"].as_str())
        .unwrap_or("unknown")
        .to_string();
    let msg = first
        .and_then(|i| i["message"].as_str())
        .unwrap_or_default()
        .to_string();
    (title, msg)
}

pub fn inspect(folder: &Path, file: &str, is_png: bool) -> Seen {
    let bytes = std::fs::read(folder.join(file)).expect("sheet bytes");
    let mut cap = Capture::default();
    let opened = open(bytes.clone(), file, Want::default(), &mut cap);
    if let Some(design) = cap.staged {
        let mut stop_cap = Capture::default();
        let stop_want = Want::new(r#"{"if_missing":"Stop and tell me"}"#);
        let stop_res = open(bytes, file, stop_want, &mut stop_cap);
        let checked_name = design["name"]
            .as_str()
            .is_some_and(|n| n.starts_with("CHECK: "));
        let doubts = param_doubts(&design, is_png);
        let asks_several = doubts
            .iter()
            .any(|d| d.contains("Does the sheet show one part?"));
        let stop_built = stop_cap.staged.is_some();
        let marked = if is_png {
            !stop_built || !doubts.is_empty()
        } else {
            checked_name || !doubts.is_empty()
        };
        if !marked {
            return Seen::BuiltSilent;
        }
        let detail = if asks_several {
            "asks if one part".into()
        } else if !stop_built {
            let why = stop_res
                .ok()
                .map(|o| first_item(&o.report).0)
                .unwrap_or_default();
            let short = why.trim_start_matches("No part: ").trim_end_matches('.');
            format!("guess: {short}")
        } else if let Some(first) = doubts.first() {
            first.chars().take(48).collect()
        } else {
            "CHECK".into()
        };
        return Seen::BuiltMarked {
            asks_several,
            detail,
        };
    }
    let opened = match opened {
        Ok(opened) => opened,
        Err(why) => return Seen::Refused(why.to_string()),
    };
    let (title, msg) = first_item(&opened.report);
    let short_title = title.trim_start_matches("No part: ").trim_end_matches('.');
    let says_several = (title.contains("several parts") && !title.contains("not clear"))
        || title == "No part: two different parts fit this drawing."
        || (title == "No part: its views do not line up with each other."
            && (msg.contains("has sizes of its own") || msg.contains("are not those of one part")));
    let says_not_sure = title == "No part: it is not clear if the sheet shows one part."
        || title == "No part: its views do not line up with each other."
        || title == "No part: it is not clear if a small shape is a view of the part."
        || msg.contains("stands out of line with it")
        || title.contains("it could be a flat plate");
    if says_several {
        Seen::Several(short_title.into())
    } else if says_not_sure {
        Seen::NotSure(short_title.into())
    } else {
        Seen::Other(short_title.into())
    }
}

pub fn judge(truth: Truth, seen: &Seen) -> Outcome {
    match (truth, seen) {
        (Truth::OnePart, Seen::BuiltSilent) => Outcome::Right,
        (Truth::OnePart, Seen::BuiltMarked { asks_several, .. }) => {
            if *asks_several {
                Outcome::Wrong
            } else {
                Outcome::Right
            }
        }
        (Truth::OnePart, _) => Outcome::Wrong,
        (Truth::SeveralParts(_), Seen::Several(_)) => Outcome::Right,
        (Truth::SeveralParts(_), Seen::BuiltSilent) => Outcome::WrongAndSilent,
        (Truth::SeveralParts(_), _) => Outcome::Wrong,
        (Truth::NotSure, Seen::NotSure(_)) => Outcome::Right,
        // A mark counts only when it is about this question, not about a number somewhere.
        (
            Truth::NotSure,
            Seen::BuiltMarked {
                asks_several,
                detail,
            },
        ) if *asks_several || ABOUT_VIEWS.iter().any(|w| detail.contains(w)) => Outcome::Right,
        (Truth::NotSure, Seen::BuiltSilent) => Outcome::WrongAndSilent,
        (Truth::NotSure, _) => Outcome::Wrong,
    }
}
