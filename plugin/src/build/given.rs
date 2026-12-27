//! What the planner starts from: the lines of the page by their kind, and the sizes that a part may be built from.
//! Provenance: original code; the fields are those of docs/format.md.

use super::counts::counts;
use super::flat::is_thickness;
use super::num::plain;
use super::own::{Own, fit};
use super::page::{Arc, Group, P, dist};
use super::strokes::whole_rounds;
use super::threads::{COUNTS, Thread, thread};
use super::{Depth, Given, Res, stop};
use crate::file::{About, Dash, Dimension, Drawing, File, Kind, Unit};
use crate::general::Role;
use crate::holds::{Whole, its_fit, role, whole};
use crate::measure::tidy;
use std::collections::BTreeSet;

/// What a note about a depth says.
#[derive(Debug, PartialEq)]
pub struct Said {
    /// The number, with its unit when the note names one.
    pub text: String,
    pub value: f64,
    /// It is in another unit than the drawing: nobody but the person can say how deep the hole is.
    pub other_unit: bool,
}

/// `x 9 DEEP`, `↧ 9`, `DEPTH 9 mm`, in a drawing with this unit. None when the note says more than one number or another
/// word, or when its number can mean two: then nobody knows what is meant.
pub fn deep(text: &str, unit: Unit) -> Option<Said> {
    let text = text
        .to_uppercase()
        .replace('↧', " DEEP ")
        .replace(['\u{201d}', '\u{2033}'], "\"");
    let (mut number, mut its) = (None, None);
    for word in text.split_whitespace() {
        let bare = word.trim_end_matches(['.', ',', ';']);
        if matches!(bare, "" | "X" | "×" | "DEEP" | "DP" | "DEPTH") {
            continue;
        }
        let digits = bare.trim_end_matches(|c: char| c.is_alphabetic() || c == '"');
        if !digits.is_empty() && number.replace(digits.to_string()).is_some() {
            return None;
        }
        let named = &bare[digits.len()..];
        if !named.is_empty() && its.replace(crate::number::unit_of(named)?.ok()?).is_some() {
            return None;
        }
    }
    let number = number?;
    let value = crate::number::decimal_of(&number).filter(|v| *v >= crate::number::LEAST)?;
    Some(Said {
        text: its.map_or(number.clone(), |u| format!("{number} {}", u.sign())),
        value,
        other_unit: its.is_some_and(|u| u != unit),
    })
}

/// The depth that a note gives a hole.
pub fn depth_of(d: &Dimension, unit: Unit) -> Option<Said> {
    d.belongs_to.as_ref()?;
    deep(d.text.as_deref()?, unit)
}

/// What the page writes beside a size that the drawing has only for reference.
const REFERENCE: &str = "for reference";

/// Whether the words beside a size say that it is only for reference.
pub fn is_reference(words: &str) -> bool {
    let short = |w: &str| w.trim_matches(['(', ')', '.']).eq_ignore_ascii_case("ref");
    words.contains(REFERENCE) || pieces(words).any(short)
}

/// The tolerance of the size, and whether it is the general one of the drawing. Its own numbers go before a fit: they
/// are the ones that somebody measures by.
fn own(d: &Dimension, drawing: &Drawing, factor: f64) -> (Option<Own>, bool) {
    let own = match (role(d), d.tolerance) {
        (Some(Role::Reference), _) => Some(Own::Reference),
        (Some(Role::Basic), _) => Some(Own::Basic),
        (None, Some(t)) => Own::new(t, factor),
        (None, None) => its_fit(d.kind, d.words.as_deref().unwrap_or("")).map(Own::Fit),
    };
    match whole(d, drawing) {
        Some(Whole::Gives { tolerance, .. }) if own.is_none() => {
            (Own::new(tolerance, factor), true)
        }
        _ => (own, false),
    }
}

/// The one fit among the words beside a hole.
pub fn fit_beside(words: &str) -> Option<String> {
    let mut all = pieces(words).filter_map(fit);
    all.next().filter(|_| all.next().is_none())
}

pub fn pieces(words: &str) -> impl Iterator<Item = &str> {
    words.split(|c: char| c.is_whitespace() || ",;".contains(c))
}

/// What stands beside a number.
#[derive(Default)]
struct Beside {
    through: bool,
    typical: bool,
    wider: bool,
    centered: Option<String>,
    /// What the builder does not know.
    other: Option<String>,
}

/// THRU, TYP and counterbore, in any way of writing them, and what else. Only at a round the last two say something.
fn beside(words: &str, kind: Kind) -> Beside {
    let round = matches!(kind, Kind::Diameter | Kind::Radius);
    let (mut out, mut other) = (Beside::default(), Vec::new());
    let mut before = String::new();
    // Whether a size is for reference only is asked in its own place.
    let words = words.replace(REFERENCE, " ");
    let its = its_fit(kind, &words);
    for word in pieces(&words) {
        let upper = word.trim_end_matches('.').to_uppercase();
        match upper.as_str() {
            "" | "REF" => continue,
            "THRU" | "THROUGH" => out.through = true,
            "TYP" | "TYPICAL" if round => out.typical = true,
            "COUNTERBORE" | "CBORE" | "C'BORE" | "C-BORE" if round => out.wider = true,
            "ALL" | "HOLE" | "HOLES" if matches!(before.as_str(), "THRU" | "THROUGH" | "ALL") => {}
            // What the role of the size says already.
            "BSC" | "BASIC" => {}
            // A fit says how far the hole may be off, and changes nothing about its shape.
            _ if its.as_deref() == Some(word) => {}
            _ => other.push(word),
        }
        before = upper;
    }
    let words = plain(&other.join(" "));
    let said = words.to_uppercase();
    let centered = matches!(
        said.as_str(),
        "CENTERED" | "CENTRED" | "CENTERED AS SHOWN" | "CENTRED AS SHOWN"
    );
    if kind == Kind::Length && centered {
        out.centered = Some(words);
    } else {
        out.other = (!other.is_empty()).then_some(words);
    }
    out
}

/// Turns places of the page as the person turned the drawing.
pub struct Turn {
    pub cos: f64,
    pub sin: f64,
    pub by: f64,
}

impl Turn {
    pub fn new(degrees: f64) -> Res<Self> {
        let quarter = (degrees / 90.0).round() * 90.0;
        if (degrees - quarter).abs() > 0.05 {
            let about = format!("it is turned by {} degrees", tidy(degrees, 2));
            return Err(stop("a drawing that does not lie straight", &about));
        }
        let by = quarter.to_radians();
        let (sin, cos) = (by.sin().round(), by.cos().round());
        Ok(Turn { cos, sin, by })
    }

    pub fn at(&self, p: P) -> P {
        [
            p[0] * self.cos - p[1] * self.sin,
            p[0] * self.sin + p[1] * self.cos,
        ]
    }
}

/// The lines of the page as it is turned. Lines of one kind are one group, however the file has them: what the
/// outlines are is found by their kind, and nothing of that kind may get lost. A round in pieces is put together.
pub fn groups(drawing: &Drawing, turn: &Turn) -> Vec<Group> {
    let mut out: Vec<Group> = Vec::new();
    for l in drawing.lines.iter().flatten() {
        let (dash, chain) = (l.dash != Dash::None, l.dash == Dash::Chain);
        let same = |g: &Group| (g.width, g.dash, g.chain) == (l.width, dash, chain);
        let i = out.iter().position(same).unwrap_or_else(|| {
            out.push(Group {
                width: l.width,
                dash,
                chain,
                lines: Vec::new(),
                arcs: Vec::new(),
            });
            out.len() - 1
        });
        let group = &mut out[i];
        let line = |&[x, y, u, v]: &[f64; 4]| (turn.at([x, y]), turn.at([u, v]));
        group.lines.extend(l.lines.iter().map(line));
        for &[x, y, radius, from, sweep] in &l.arcs {
            group.arcs.push(Arc {
                centre: turn.at([x, y]),
                radius,
                from: from + turn.by,
                sweep,
                id: group.arcs.len(),
            });
        }
    }
    out.iter_mut().for_each(whole_rounds);
    out
}

/// A note about a thread, before it is known whether it is one of a hole that the builder needs.
#[derive(Clone)]
pub struct Note {
    pub size: usize,
    pub count: u32,
    /// The text of the note says how many, and the file only one.
    pub counted: bool,
    pub confirmed: bool,
    pub thread: Thread,
}

/// `4X` in the text counts where the file has the note once, as when the text was typed. Other numbers are a question.
fn note(size: usize, d: &Dimension, text: &str, unit: Unit) -> Note {
    let field = d.count as u32;
    let said = counts(text);
    let count = match said.as_slice() {
        [] => Some(field),
        &[n] if n > 0 && (field == 1 || field == n) => Some(n),
        _ => None,
    };
    let thread = if count.is_some() {
        thread(text, unit)
    } else {
        let said: Vec<String> = said.iter().map(u32::to_string).collect();
        let about = format!("{} in its text, {field} beside it", said.join(" and "));
        Thread::Open(COUNTS, about)
    };
    Note {
        size,
        count: count.unwrap_or(field),
        counted: count.is_some_and(|n| n != field),
        confirmed: d.confirmed,
        thread,
    }
}

#[derive(Clone, Default)]
pub struct Sizes {
    /// What the builder may use: all of them are confirmed and have a number. Only a round may have no place.
    pub used: Vec<Given>,
    /// Those that the drawing has for reference only: they follow from the others. And whether they could be used.
    pub aside: Vec<(Given, bool)>,
    pub threads: Vec<Note>,
}

impl Sizes {
    /// How many mm of the part a point of the page is, by the longest size, for a sheet that does not say its scale.
    pub fn scale(&self) -> Option<f64> {
        let long = |s: &Given| match (s.kind, s.points.as_slice()) {
            (Kind::Length, &[p, q]) => Some((dist(p, q), s.value)),
            _ => None,
        };
        let longest = self.used.iter().filter_map(long);
        let longest = longest.max_by(|a, b| a.0.total_cmp(&b.0));
        longest
            .filter(|l| l.0 > 0.0)
            .map(|(points, mm)| mm / points)
    }
}

/// `skip`: the sizes of what is not built (views.rs). `flat`: a part from one outline (flat.rs), which goes by angles too,
/// and whose thickness has no place.
pub fn sizes_of(file: &File, turn: &Turn, skip: &BTreeSet<usize>, flat: bool) -> Res<Sizes> {
    let Some(unit) = file.drawing.unit else {
        return Err(stop("a drawing without a unit", ""));
    };
    let factor = unit.factor();
    let mut out = Sizes::default();
    let whose = |d: &Dimension| {
        let id = d.belongs_to.as_deref();
        file.dimensions
            .iter()
            .position(|h| Some(h.id.as_str()) == id)
    };
    for (size, d) in file.dimensions.iter().enumerate() {
        if skip.contains(&size) {
            continue;
        }
        let name = format!("{{{size}}}");
        let refuse = |rule: &str| Err(stop(rule, &name));
        if d.kind == Kind::Note {
            // A depth that can be read is a size; what cannot be read is one that nobody knows.
            if d.about == Some(About::Depth) {
                let hole = whose(d).map(|i| (i, file.dimensions[i].count));
                match (d.confirmed, depth_of(d, unit)) {
                    (false, _) => return refuse("a size that nobody has confirmed"),
                    (_, None) if d.belongs_to.is_some() => {
                        return refuse("a depth that is no plain number");
                    }
                    (_, None) => return refuse("a depth that belongs to no hole"),
                    (_, Some(said)) if said.other_unit => {
                        return refuse("a depth in another unit than the drawing");
                    }
                    (_, Some(_)) if d.count > 1.0 && hole.is_some_and(|h| h.1 != d.count) => {
                        let (i, n) = hole.unwrap_or_default();
                        let about = format!("{name} {} times, {{{i}}} {n} times", d.count);
                        return Err(stop(
                            "a depth and a hole that differ in how many times",
                            &about,
                        ));
                    }
                    _ => {}
                }
            }
            if let (Some(About::Thread), Some(text)) = (d.about, d.text.as_deref()) {
                out.threads.push(note(size, d, text, unit));
            }
            continue;
        }
        let round = matches!(d.kind, Kind::Diameter | Kind::Radius);
        let Beside {
            through,
            typical,
            wider,
            centered,
            other,
        } = beside(d.words.as_deref().unwrap_or(""), d.kind);
        let (own, general) = own(d, &file.drawing, factor);
        let mut one = Given {
            value: d.value.unwrap_or(0.0) * if d.kind == Kind::Angle { 1.0 } else { factor },
            through,
            other,
            count: d.count as u32,
            points: d.points.iter().map(|p| turn.at(*p)).collect(),
            typical,
            centered,
            wider,
            own,
            general,
            ..Given::new(size, d.kind)
        };
        let mut depths = (0..file.dimensions.len())
            .filter(|i| whose(&file.dimensions[*i]) == Some(size))
            .filter_map(|i| Some((i, depth_of(&file.dimensions[i], unit)?.value * factor)));
        one.depth = depths.next().map(|(size, value)| Depth { size, value });
        let two = depths.next().is_some();
        if matches!(role(d), Some(Role::Reference)) {
            out.aside.push((one, d.confirmed && d.value.is_some()));
            continue;
        }
        if d.value.is_none() {
            return refuse("a size without a number");
        }
        if !d.confirmed {
            return refuse("a size that nobody has confirmed");
        }
        if d.points.is_empty() && !round && !(flat && is_thickness(d)) {
            return refuse("a size without a place on the drawing");
        }
        if d.kind == Kind::Angle && !flat {
            return refuse("an angle");
        }
        if two {
            return refuse("two depths for one hole");
        }
        out.used.push(one);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_depth_is_one_plain_number_and_nothing_else() {
        for (text, number) in [
            ("x 9 DEEP", Some("9")),
            ("↧ 12.5", Some("12.5")),
            ("DEPTH 9 mm", Some("9 mm")),
            ("X .50 DP.", Some(".50")),
            ("9 MIN DEEP", None),
            ("9 DEEP 12 DRILL", None),
            ("DEEP", None),
            ("1/2 DEEP", None),
        ] {
            let said = deep(text, Unit::Mm).map(|s| s.text);
            assert_eq!(said.as_deref(), number, "{text}");
        }
    }
}
