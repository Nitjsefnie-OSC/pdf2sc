//! What a person would get, in words. Nothing shows them yet (#143). Lines always give sizes, each with its mark: a factor that
//! is not sure is named in the first row, with the offer to type one size.
//! Provenance: original code. The words follow AGENTS.md (one plain sentence that says what to do) and the mark `CHECK: ` of
//! docs/decisions/201-assumed.md.

use crate::both::{Read, Verdict};
use crate::find::{By, Doubt, Found, named};
use crate::neat::{mm, plain, written};
use crate::paper::{Print, print_kind};
use crate::sizes::WITHIN;
use crate::{Sheet, Size, Unit};

/// The name of a design begins with this as long as one size in it is measured.
pub const NAME_BEGINS: &str = "CHECK: ";
pub const QUESTION: &str = "Type one size that you know.";

/// A print this near to 1 is a page as it was drawn.
const AS_DRAWN: f64 = 2.5e-3;

#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    pub name_begins: &'static str,
    /// The rows of the report, the first one about the factor.
    pub rows: Vec<String>,
    /// The note of each size, in the order of `Found::sizes`. Each has the mark, whether the factor is sure or not.
    pub sizes: Vec<String>,
    /// Offered when the factor is not sure and one typed size can help: all sizes change with the answer.
    pub question: Option<&'static str>,
}

pub fn say(found: &Found, sheet: &Sheet) -> Said {
    let sure = found.is_sure();
    let mut rows = vec![if sure {
        first_row(found, sheet)
    } else {
        open_row(found, sheet)
    }];
    if (found.stretch - 1.0).abs() > 1e-9 {
        let percent = plain((found.stretch - 1.0).abs() * 100.0, 1);
        let way = if found.stretch > 1.0 {
            "longer"
        } else {
            "shorter"
        };
        rows.push(format!(
            "The page is {percent} % {way} up than across, as from a scanner: that was taken out."
        ));
    }
    rows.extend(stated_row(found, sheet));
    let unit = *found.unit.value();
    for doubt in named(&found.unit) {
        rows.push(match doubt {
            Doubt::UnitAgainstLines => {
                let (says, round) = (name(unit), name(other(unit)));
                format!("check this: the sheet says {says}, and its lengths are round in {round}.")
            }
            _ => format!(
                "check this: the sheet names no unit, and the sizes are given in {}.",
                name(unit)
            ),
        });
    }
    // Who has typed a size is asked again only when that size is the trouble.
    let offered = !sure
        && (found.by != By::Known
            || named(&found.factor).any(|doubt| doubt != Doubt::StretchNotClear));
    Said {
        name_begins: NAME_BEGINS,
        rows,
        sizes: found.sizes.iter().map(|s| size_note(s, unit)).collect(),
        question: offered.then_some(QUESTION),
    }
}

fn first_row(found: &Found, sheet: &Sheet) -> String {
    let start = "Measured from the lines: the sheet has no sizes.";
    if found.by == By::Known {
        return format!("{start} All of them go by {}.", typed(sheet));
    }
    let scale = sheet.scale.map_or(String::new(), |s| {
        format!(" Scale {} from the title block.", ratio(s))
    });
    let Some(print) = found.print else {
        return format!(
            "{start} Factor {}.{scale}",
            plain(found.factor.value().k, 3)
        );
    };
    let factor = plain(print, 3);
    let what = if (print - 1.0).abs() < AS_DRAWN {
        "the page is as large as it was drawn".to_string()
    } else {
        let size = if print < 1.0 { "smaller" } else { "larger" };
        format!("it was printed {size}")
    };
    let round = if found.round {
        ""
    } else {
        " Its lengths are not round, so only the frame and the title block say this."
    };
    format!("{start} Factor {factor}: {what}.{scale}{round}")
}

fn open_row(found: &Found, sheet: &Sheet) -> String {
    let start =
        "Measured from the lines: the sheet has no sizes, and how large the part is, is not sure:";
    let has = |d: Doubt| named(&found.factor).any(|raised| raised == d);
    let why = if has(Doubt::KnownTooShort) {
        format!(
            "{} lies on a short line, and this sheet is too coarse for that. Take the longest one",
            typed(sheet)
        )
    } else if has(Doubt::KnownAslant) {
        format!(
            "{} lies aslant, and this page is longer one way than the other. Take one that runs straight across or up",
            typed(sheet)
        )
    } else if has(Doubt::StretchNotClear) && found.by == By::Known {
        "nothing shows whether the page is as high as it is wide, and one size cannot say it"
            .to_string()
    } else if has(Doubt::StretchNotClear) && found.by == By::Frame {
        "the sheet is too coarse to show whether the page is as high as it is wide".to_string()
    } else if has(Doubt::ScaleAgainstLines) {
        // A typed size goes before the title block, so it is the one that does not fit.
        let says = match sheet.scale {
            Some(scale) if found.by != By::Known => {
                format!("the scale {} with this frame", ratio(scale))
            }
            _ => typed(sheet),
        };
        format!("{says} does not fit the lengths, which are round at another size")
    } else if has(Doubt::PaperNotClear) {
        "the frame fits two papers".to_string()
    } else if has(Doubt::StretchNotClear) {
        "the page seems longer one way than the other".to_string()
    } else if has(Doubt::NotRound) {
        "its lengths are round at no size".to_string()
    } else if has(Doubt::ScaleNotNamed) {
        "it names no scale, and the double of each length is as round".to_string()
    } else {
        "no frame says how the page was printed, and the double of each length is as round"
            .to_string()
    };
    format!("{start} {why}. {}", taken(found, sheet))
}

/// `the size of 40 mm that you typed`.
fn typed(sheet: &Sheet) -> String {
    let size = sheet
        .known
        .map(|k| format!(" of {}", written(k.is, k.unit)));
    format!("the size{} that you typed", size.unwrap_or_default())
}

/// The typed size wins, and a title block that says otherwise is shown.
fn stated_row(found: &Found, sheet: &Sheet) -> Option<String> {
    let (known, scale, stated) = (sheet.known?, sheet.scale?, found.stated?);
    let places = if known.unit == Unit::Mm { 1 } else { 2 };
    Some(format!(
        "check this: by the scale {} from the title block and the frame, the size that you typed would be about {} {}, and not {}. The size that you typed was taken.",
        ratio(scale),
        plain(known.is * found.factor.value().k / stated, places),
        short(known.unit),
        written(known.is, known.unit)
    ))
}

/// The row of a size whose text was read too. None: the text and its line agree, or no line could check it. The name of a
/// design with such a row begins with `NAME_BEGINS`.
pub fn text_note(read: &Read, verdict: &Verdict, unit: Unit) -> Option<String> {
    let text: String = read.text.chars().take(40).collect();
    let long = |line: f64| {
        let places = if unit == Unit::Mm { 2 } else { 3 };
        format!("{} {}", plain(line, places), short(unit))
    };
    match *verdict {
        Verdict::Agrees(_) | Verdict::Unchecked(_) => None,
        Verdict::Slip { taken, line } => Some(format!(
            "check this: \"{text}\" was read, and its line measures {}. {} was taken.",
            long(line),
            written(taken, unit)
        )),
        Verdict::Against { read: value, line } => Some(format!(
            "check this: {} was taken as {}, and its line measures {}.",
            written(value, unit),
            if read.exact {
                "the drawing gives it"
            } else {
                "it was read"
            },
            long(line)
        )),
        Verdict::Measured(value) => Some(format!(
            "measured, check this: {}, from its line. No number could be read.",
            written(value, unit)
        )),
        Verdict::Ask => Some(format!(
            "\"{text}\" was read, which is no size, and its line does not say which one it is. Type this size."
        )),
    }
}

/// By what the sizes go, when the factor is not sure.
fn taken(found: &Found, sheet: &Sheet) -> String {
    if found.by == By::Known {
        return format!("All sizes go by {}.", typed(sheet));
    }
    let k = found.factor.value().k;
    let is_one = |print: f64| (print - 1.0).abs() < AS_DRAWN;
    let has = |d: Doubt| named(&found.factor).any(|raised| raised == d);
    let round = format!(
        "Factor {} was taken, at which the lengths are round.",
        plain(k, 3)
    );
    let Some(scale) = sheet.scale else {
        return if is_one(k) {
            "The scale 1:1 was taken.".to_string()
        } else {
            round
        };
    };
    let print = k / scale;
    if has(Doubt::ScaleAgainstLines) {
        // The sentence before this one names the scale.
        round
    } else if is_one(print) {
        format!("The scale {} from the title block was taken.", ratio(scale))
    } else if has(Doubt::NoFrame) && print_kind(print, AS_DRAWN) == Print::Odd {
        // No frame says such a print: the factor comes from the lengths, and not from the scale.
        format!(
            "The lengths are not round at the scale {} from the title block, so factor {} was taken.",
            ratio(scale),
            plain(k, 3)
        )
    } else {
        format!(
            "The scale {} from the title block was taken, on a page that was printed at {}.",
            ratio(scale),
            plain(print, 3)
        )
    }
}

fn size_note(size: &Size, unit: Unit) -> String {
    let to = mm(size.unit) / mm(unit);
    // Rounded up, so that a round number that was taken never looks farther off than the lines can be.
    let off = ((size.error * WITHIN * to * 100.0).ceil() / 100.0).max(0.01);
    let measured = format!(
        "{} ± {} {}",
        plain(size.measured * to, 2),
        plain(off, 2),
        short(unit)
    );
    match size.neat {
        Some(neat) if size.unit == unit => {
            format!(
                "measured, check this: {} (the lines measure {measured})",
                written(neat, unit)
            )
        }
        Some(neat) => {
            let (same, round) = (written(neat * to, unit), written(neat, size.unit));
            format!("measured, check this: {same}, which is {round} (the lines measure {measured})")
        }
        None => format!("measured, check this: {measured}, and no round number is near"),
    }
}

/// `1:2` for 0.5.
pub fn ratio(scale: f64) -> String {
    if scale < 1.0 {
        format!("1:{}", plain(1.0 / scale, 2))
    } else {
        format!("{}:1", plain(scale, 2))
    }
}

fn name(unit: Unit) -> &'static str {
    match unit {
        Unit::Mm => "mm",
        Unit::Inch => "inches",
    }
}

fn short(unit: Unit) -> &'static str {
    match unit {
        Unit::Mm => "mm",
        Unit::Inch => "in",
    }
}

fn other(unit: Unit) -> Unit {
    match unit {
        Unit::Mm => Unit::Inch,
        Unit::Inch => Unit::Mm,
    }
}
