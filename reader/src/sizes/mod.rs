//! Finds the plain sizes of a page: lengths, diameters and radii with their lines, the unit and the scale. It is the first part
//! of #167: tolerances, limits, counts, threads, depths, angles and other words are not read yet. A size that has one of them
//! says so as a doubt. All of it is a proposal: only a person confirms.
//! Provenance: port of `readPage` and `atLines` in `web/page/read.js`, of this repository.

mod areas;
mod arrows;
mod assign;
mod beside;
mod boxes;
mod brackets;
mod doubt;
mod finish;
mod geometry;
mod grids;
mod ground;
mod join;
mod leaders;
mod letters;
mod marks;
mod near;
mod none;
mod notes;
mod other;
mod pairs;
mod phrases;
mod places;
mod run;
mod scale;
mod scan;
mod second;
mod sign;
mod stack;
mod twice;
mod unit;
mod value;
mod words;

pub use doubt::{Doubt, Later};
pub use scale::{Scale, State};
pub use unit::{By, Marks};

use crate::shapes::{Point, distance};
use crate::{Page, Refusal};
use areas::{Sheet, Why, sheet_of};
use assign::assign;
use beside::{beside, text_of};
use finish::{count_circles, finish, is_stray};
use geometry::{middle, round};
use ground::Ground;
use join::{Candidates, Drawn, Item, Leader, candidates};
use letters::{strange, tidy, upper};
use places::{Placed, at_lines, in_views, place};
use run::{Run, runs_of};
use scale::{lengths_say, weigh};
use std::fmt;
use words::{Sort, read_run};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Mm,
    Inch,
}

impl fmt::Display for Unit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Mm => "mm",
            Self::Inch => "inch",
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Length,
    Diameter,
    Radius,
}

/// A size with its place on the page. Its value is in the unit of the drawing.
#[derive(Clone, Debug, PartialEq)]
pub struct Size {
    pub kind: Kind,
    /// The number with its sign, as it stands on the drawing.
    pub text: String,
    /// None: nobody can say it for sure. A doubt says why.
    pub value: Option<f64>,
    pub count: u32,
    /// The two ends of a length, three points on a circle, or nothing when no line was found.
    pub points: Vec<Point>,
    /// Does the number fit the length of its line? None: the scale is not known.
    pub fits: Option<bool>,
    /// Only for reference, by brackets or by REF.
    pub reference: bool,
    /// In a box: its tolerance stands in a frame.
    pub basic: bool,
    pub doubts: Vec<Doubt>,
    /// Around its text, and the middle of it.
    pub corners: [Point; 4],
    pub at: Point,
}

impl Size {
    /// Joined to its line, as long as its line and without any doubt. A person confirms it all the same.
    pub fn sure(&self) -> bool {
        self.doubts.is_empty()
            && self.value.is_some()
            && !self.points.is_empty()
            && self.fits == Some(true)
            && !self.reference
    }
}

/// A text that is no size, or not read as one yet, and why.
#[derive(Clone, Debug, PartialEq)]
pub struct Left {
    pub text: String,
    pub why: &'static str,
    pub corners: [Point; 4],
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sizes {
    /// The one unit that the drawing names, and what says so.
    pub unit: Option<Unit>,
    pub by: Option<By>,
    /// All that it names: more than one is a question.
    pub units: Vec<Unit>,
    pub marks: Marks,
    /// A unit that is not read: centimeters, meters or feet.
    pub foreign: Option<&'static str>,
    pub scale: Scale,
    /// First those with a doubt.
    pub sizes: Vec<Size>,
    pub left: Vec<Left>,
    /// How many texts nobody sees, or that stand far outside of the page.
    pub unseen: usize,
}

fn because(why: Why) -> &'static str {
    match why {
        Why::Title => "in the title block",
        Why::Table => "in a table",
        Why::Zone => "at the edge of the sheet",
        Why::Frame => "in a tolerance frame",
        Why::Scale => "a scale",
        Why::Letter => "alone in a circle",
        Why::Flag => "in a hexagon",
        Why::Finish => "at a surface sign",
        Why::Note => "a note",
        Why::Strange => "a letter of it cannot be read",
        Why::Second => "the same size in another unit",
    }
}

fn item(runs: &[Run], id: usize, unit: Option<Unit>) -> Option<Item> {
    let main = read_run(&runs[id], unit)?;
    let run = runs[id].clone();
    Some(Item { id, run, main })
}

/// What the free texts say when the drawing has this unit.
fn take(runs: &[Run], sheet: &Sheet, unit: Option<Unit>) -> Vec<Item> {
    let free = (0..runs.len()).filter(|i| sheet.others[*i].is_none());
    free.filter_map(|i| item(runs, i, unit)).collect()
}

fn drawn_of(ground: &Ground, runs: &[Run], sheet: &mut Sheet) -> Drawn {
    let arrows = arrows::arrows_of(ground);
    let mut found = pairs::pairs_of(ground, &arrows, runs);
    none::no_cells(&found.pairs, sheet);
    none::no_places(&mut found, sheet);
    let circles = leaders::circles_of(ground);
    for d in &mut found.pairs {
        let centre = middle(d.p, d.q);
        d.circle = circles.iter().position(|c| {
            c.sweep > 1.0
                && (c.radius - d.long / 2.0).abs() < 0.4
                && distance(c.centre, centre) < 0.4
        });
    }
    let mut all = Vec::new();
    for arrow in found.left {
        let a = &arrows.all[arrow];
        if let Some(circle) = leaders::circle_at(ground, a, &circles) {
            let paths = leaders::leaders_of(ground, &arrows.ends, a).into_iter();
            all.extend(paths.map(|path| Leader {
                arrow,
                path,
                circle,
            }));
        }
    }
    Drawn {
        arrows,
        pairs: found.pairs,
        leaders: all,
        circles,
    }
}

pub(crate) fn read(page: &Page) -> Result<Sizes, Refusal> {
    let mut ground = Ground::new(page);
    let runs = runs_of(&mut ground);
    let ground = ground;
    let mut sheet = sheet_of(&ground, &runs);
    let drawn = drawn_of(&ground, &runs, &mut sheet);
    let sayings: Vec<String> = runs
        .iter()
        .filter(|r| !r.text.starts_with('['))
        .map(|r| upper(&tidy(&r.text)))
        .collect();
    // The sizes say their unit too. They are read again when it is known, because a size of the other one has no value.
    let in_words = unit::units_of(&sayings);
    let before = match in_words[..] {
        [one] => Some(one),
        _ => None,
    };
    let mut asked = take(&runs, &sheet, before);
    second::second_units(&mut asked, before);
    let marks = unit::marks_of(&asked);
    let (named, units) = unit::named(&in_words, marks);
    let foreign = if units.is_empty() {
        unit::foreign_of(&sayings, &asked)
    } else {
        None
    };
    let unit = named.map(|n| n.0);
    let mut items = take(&runs, &sheet, unit);
    let taken: Vec<usize> = items.iter().map(|i| i.id).collect();
    for (i, r) in runs.iter().enumerate() {
        if sheet.others[i].is_none() && !taken.contains(&i) {
            let odd = strange(&r.text);
            sheet.others[i] = Some(if odd { Why::Strange } else { Why::Note });
        }
    }
    for i in second::second_units(&mut items, unit) {
        sheet.others[i] = Some(Why::Second);
    }
    // The numbers of a list of notes, and those in it, are no sizes; what has a line of its own stays one.
    let listed = notes::in_lists(&items, &runs, &ground, &drawn);
    items.retain(|i| !listed.contains(&i.id));
    for i in listed {
        sheet.others[i] = Some(Why::Note);
    }
    let notes: Vec<&Run> = (0..runs.len())
        .filter(|i| sheet.others[*i] == Some(Why::Note))
        .map(|i| &runs[i])
        .collect();
    let Candidates { list, head } = candidates(&items, Some(&notes), &drawn, &ground);
    let mut done = assign(&items, &list, &drawn, None, &[]);
    let mut lines = lengths_say(&items, &done, &drawn);
    if let Some(first) = lines {
        done = assign(&items, &list, &drawn, Some(first.per_point), &[]);
        lines = lengths_say(&items, &done, &drawn).or(lines);
    }
    let per_point = lines.map(|l| l.per_point);
    for (item, got) in at_lines(&runs, &sheet, unit, &drawn, &ground, &done, per_point) {
        sheet.others[item.id] = None;
        done.insert(items.len(), got);
        items.push(item);
    }
    for item in in_views(&runs, &sheet, unit, &drawn) {
        sheet.others[item.id] = None;
        items.push(item);
    }
    let Placed { mut items, got } = place(items, &done, &head, &mut sheet);
    // Only now, with each size at its line, it is known which texts are left: none of them near a size is passed over.
    let stray: Vec<bool> = items
        .iter()
        .zip(&got)
        .map(|(i, got)| match i.main.sort {
            // It is not known yet at which lines an angle stands.
            Sort::Other(later) => later == Later::Angle,
            _ => is_stray(&i.main, got.as_ref().map(|g| &g.place), &drawn, per_point),
        })
        .collect();
    beside(
        &mut items,
        &stray,
        &runs,
        &sheet.others,
        &page.comments,
        &ground,
    );
    let (mut sizes, mut at, mut left) = (Vec::new(), Vec::new(), Vec::new());
    for (item, got) in items.iter().zip(&got) {
        if let Sort::Other(later) = item.main.sort {
            left.push(Left {
                text: text_of(&item.run),
                why: match later {
                    Later::Angle => "an angle, not read yet",
                    Later::Thread => "a thread, not read yet",
                    Later::Chamfer => "a chamfer, not read yet",
                    _ => "a depth, not read yet",
                },
                corners: item.run.corners(0.0).map(round),
            });
            continue;
        }
        let (mut size, round_at) = finish(item, got.as_ref(), &drawn, &ground, per_point);
        if page.unsure > 0 && !size.points.is_empty() {
            size.doubts.push(Doubt::UnsureLines);
        }
        sizes.push(size);
        at.push(round_at);
    }
    count_circles(&mut sizes, &at, &drawn.circles);
    // What does not fit or has no line stands first, then what needs a look; each from top to bottom.
    let worry = |s: &Size| match s.fits {
        _ if s.points.is_empty() || s.value.is_none() => 0,
        Some(false) => 0,
        _ if s.doubts.is_empty() && !s.reference => 2,
        _ => 1,
    };
    sizes.sort_by(|a, b| {
        let by_place = a.at[1]
            .total_cmp(&b.at[1])
            .then(a.at[0].total_cmp(&b.at[0]));
        worry(a).cmp(&worry(b)).then(by_place)
    });
    for (r, why) in runs.iter().zip(&sheet.others) {
        left.extend(why.map(|why| Left {
            text: text_of(r),
            why: because(why),
            corners: r.corners(0.0).map(round),
        }));
    }
    if ground.work.is_too_much() {
        return Err(Refusal::Crowded);
    }
    let scale = weigh(sheet.scale.as_ref(), sheet.unsure, unit, lines);
    Ok(Sizes {
        unit,
        by: named.map(|n| n.1),
        units,
        marks,
        foreign,
        scale,
        sizes,
        left,
        unseen: page.unseen + ground.far,
    })
}
