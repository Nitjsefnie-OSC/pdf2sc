//! What stands on the sheet and is in no size, in sentences for the person: an open general tolerance, loose tolerances, notes,
//! dimension lines without a number, texts that nobody sees. Who shows sizes or a part has to show these too.
//! Provenance: after `told` in `web/page/read.js` and `showOthers` in `web/page/proposals.js`, of this repository.

use super::areas::Why;
use super::letters::tidy;
use super::pattern::patterns;
use super::said::scale_of;
use super::unsaid::shown;
use super::{Left, Sizes, Unit};
use crate::Page;
use crate::shapes::distance;

/// So many texts are named in one sentence.
const MOST: usize = 6;

patterns! {
    /// The head of a list says nothing itself.
    HEAD = any_case(r"^NOTES? ?:?$");
    /// 2026-12-24 and SHEET 1 OF 2 say nothing about the shape. 1-1/16 and 2-10-32 can, so a date needs its whole year.
    OF_SHEET = any_case(r"^\d{{4}}[-./]\d{{1,2}}[-./]\d{{1,2}}$|^\d{{1,2}}[-./]\d{{1,2}}[-./]\d{{4}}$|^(?:(?:SHEET|PAGE|BLATT):? ?)?\d{{1,3}} (?:OF|VON) \d{{1,3}}$");
    SCALE = any_case(r"\d+(?:\.\d+)? ?[:/] ?\d+(?:\.\d+)?|\b(?:FULL|HALF) (?:SIZE|SCALE)\b");
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Topic {
    /// The general tolerance is a question.
    General,
    /// Tolerances that belong to no size for sure.
    Tolerances,
    /// Dimension lines without a number.
    NoNumber,
    Unseen,
    /// Texts that the file may hide.
    Hidden,
    Comments,
    Scales,
    Notes,
    /// Tolerance frames, surface signs, tables and numbers in a circle or a hexagon.
    Marks,
    /// Texts of the title block that are in none of its fields.
    TitleBlock,
    Pictures,
    /// Numbers in circles that were taken as those of an inspection plan.
    Plan,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Aside {
    pub topic: Topic,
    pub text: String,
}

/// Each text once, in quotes. `why`: with the reason.
fn list<'a>(all: impl Iterator<Item = &'a Left>, why: bool) -> Option<String> {
    let mut out: Vec<String> = Vec::new();
    for l in all {
        let text = format!("\"{}\"", shown(&l.text));
        let text = if why {
            format!("{text} ({})", l.why.said())
        } else {
            text
        };
        if !out.contains(&text) {
            out.push(text);
        }
    }
    named(&out)
}

fn named(all: &[String]) -> Option<String> {
    let more = match all.len() {
        0 => return None,
        n if n > MOST => format!("; and {} more", n - MOST),
        _ => String::new(),
    };
    Some(all[..all.len().min(MOST)].join("; ") + &more)
}

fn general(sizes: &Sizes) -> Option<String> {
    let g = &sizes.general;
    let asked = g.questions.iter();
    let asked: Vec<String> = asked
        .map(|q| format!("\"{}\" ({})", shown(&q.text), q.why))
        .collect();
    if let Some(asked) = named(&asked) {
        return Some(format!(
            "The general tolerance of the drawing is not clear, so it was given to no size: {asked}."
        ));
    }
    let angles: Vec<String> = g
        .angles
        .iter()
        .map(|a| format!("\"{}\"", shown(a)))
        .collect();
    let angles = named(&angles)?;
    Some(format!(
        "The general tolerance for angles is not clear, and was given to none: {angles}."
    ))
}

/// How long the lines are by the scale, so that a person finds them.
fn no_number(sizes: &Sizes) -> Option<String> {
    let lines = &sizes.bare;
    let begin = match lines.len() {
        0 => return None,
        1 => "1 dimension line has no number that could be read".to_string(),
        n => format!("{n} dimension lines have no number that could be read"),
    };
    let scale = &sizes.scale;
    let long = scale.per_point.or(scale.per_words).zip(scale.unit);
    let long = long.and_then(|(by, unit)| {
        let one = |l: &[[f64; 2]; 2]| match unit {
            Unit::Mm => format!("{:.1} mm", distance(l[0], l[1]) * by),
            Unit::Inch => format!("{:.2} inch", distance(l[0], l[1]) * by),
        };
        named(&lines.iter().map(one).collect::<Vec<_>>())
    });
    let long = long.map_or(String::new(), |l| format!(". By the scale: about {l}"));
    Some(format!("{begin}{long}. Look which size is missing."))
}

/// A caption or a name says nothing about the shape. What has a number, or is a whole sentence, can. That the letters of a field
/// or of the scale are somewhere in it does not make it one of them.
fn is_loose_in_title(sizes: &Sizes, text: &str) -> bool {
    let mut text = tidy(text);
    if OF_SHEET.is(&text) {
        return false;
    }
    let scale = &sizes.scale;
    let said = scale_of(&text).map(|s| s.text);
    let is_said = |s: String| scale.said.iter().chain(&scale.unsure).any(|o| *o == s);
    if said.is_some_and(is_said)
        && let Some(m) = SCALE.find(&text)
    {
        // What stands beside the scale is looked at alone.
        text = format!("{} {}", m.before(), m.after());
    }
    text.contains(|c: char| c.is_ascii_digit()) || text.split_whitespace().count() > 2
}

fn left(sizes: &Sizes) -> [Option<Aside>; 4] {
    let of = |is: &dyn Fn(&Left) -> bool| -> Vec<&Left> {
        let free = |l: &&Left| is(l) && !l.used;
        sizes.left.iter().filter(free).collect()
    };
    let letters = |t: &str| t.chars().count();
    let tolerances = of(&|l| l.why == Why::Tolerance);
    let notes = of(&|l| match l.why {
        Why::Note | Why::Strange => !HEAD.is(l.text.trim()),
        // 4 and B name a zone of the sheet. A longer text there is something else.
        Why::Zone => letters(l.text.trim()) > 2,
        _ => false,
    });
    let marks = of(&|l| match l.why {
        Why::Frame | Why::Finish | Why::Flag | Why::Table => true,
        // A letter names a view or a section.
        Why::Letter => {
            let number: Option<usize> = l.text.trim().parse().ok();
            number.is_some_and(|n| sizes.plan.is_none_or(|most| n > most))
        }
        _ => false,
    });
    let block = of(&|l| l.why == Why::Title && is_loose_in_title(sizes, &l.text));
    let one = |topic, all: Vec<&Left>, why, before: &str| {
        let text = list(all.into_iter(), why)?;
        Some(Aside {
            topic,
            text: format!("{before}: {text}."),
        })
    };
    [
        one(
            Topic::Tolerances,
            tolerances,
            false,
            "These tolerances stand at no size for sure. No size has them, and one may need them",
        ),
        one(
            Topic::Notes,
            notes,
            false,
            "They stand on the drawing, and nothing was made from them",
        ),
        one(
            Topic::Marks,
            marks,
            true,
            "They stand on the drawing, and are not read",
        ),
        one(
            Topic::TitleBlock,
            block,
            false,
            "They stand in the title block, and are not used",
        ),
    ]
}

/// What the file has besides its drawing.
fn file(page: &Page, sizes: &Sizes) -> [Option<(Topic, String)>; 4] {
    let some = |n: usize, text: String| (n > 0).then_some(text);
    let comments = page.comments.len() + page.comments_left;
    let hidden = page.texts.iter().filter(|t| t.unsure);
    let hidden: Vec<String> = hidden.map(|t| format!("\"{}\"", shown(&t.text))).collect();
    [
        some(
            sizes.unseen,
            format!(
                "Texts that are invisible, very small, very large, cut away or far outside of the page are not read ({}). Compare the drawing with the sizes.",
                sizes.unseen
            ),
        )
        .map(|t| (Topic::Unseen, t)),
        named(&hidden).map(|t| {
            let text = format!(
                "The file also has hidden texts, and it is not sure whether the drawing shows these: {t}."
            );
            (Topic::Hidden, text)
        }),
        some(
            comments,
            format!("Comments, stamps and form fields are not read as sizes ({comments})."),
        )
        .map(|t| (Topic::Comments, t)),
        some(
            page.images,
            format!("What stands in a picture on the page is not read ({}).", page.images),
        )
        .map(|t| (Topic::Pictures, t)),
    ]
}

/// The most important ones first.
pub fn asides(page: &Page, sizes: &Sizes) -> Vec<Aside> {
    let aside = |(topic, text)| Aside { topic, text };
    let [tolerances, notes, marks, block] = left(sizes);
    let [unseen, hidden, comments, pictures] = file(page, sizes).map(|a| a.map(aside));
    let scales = &sizes.scale.unsure;
    let scales = (scales.len() > 1).then(|| named(scales)).flatten();
    let scales = scales.map(|t| {
        let text = format!("The sheet names more than one scale, and none was taken: {t}.");
        aside((Topic::Scales, text))
    });
    let plan = sizes.plan.map(|n| {
        let text = format!(
            "The numbers 1 to {n} stand in circles, each once, and were taken as those of an inspection plan."
        );
        aside((Topic::Plan, text))
    });
    let general = general(sizes).map(|t| aside((Topic::General, t)));
    let bare = no_number(sizes).map(|t| aside((Topic::NoNumber, t)));
    let all = [
        general, tolerances, bare, unseen, hidden, comments, scales, notes, marks, block, pictures,
        plan,
    ];
    all.into_iter().flatten().collect()
}
