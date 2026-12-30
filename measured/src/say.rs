//! What a person would get: a proposal in words, connected to nothing. The owner decides after the numbers (#143).
//! Provenance: original code. The words follow AGENTS.md (one plain sentence that says what to do) and the mark `CHECK: ` of
//! docs/decisions/201-assumed.md.

use crate::find::{By, Doubt, Found};
use crate::neat::{mm, plain, written};
use crate::{Sheet, Size, Unit};

/// The name of a design begins with this as long as one size in it is measured.
pub const NAME_BEGINS: &str = "CHECK: ";
pub const QUESTION: &str = "Type one size that you know.";

#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    pub name_begins: &'static str,
    /// The rows of the report, the first one about the factor.
    pub rows: Vec<String>,
    /// The note of each size, in the order of `Found::sizes`. None while the factor is a question.
    pub sizes: Vec<String>,
    /// Asked when the factor is not sure: the sizes change with the answer.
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
    let unit = *found.unit.value();
    for raised in found.unit.doubts() {
        rows.push(match raised.what {
            Doubt::UnitAgainstLines => {
                let (says, round) = (name(unit), name(other(unit)));
                format!("check this: the sheet says {says}, and its lengths are round in {round}.")
            }
            _ => format!(
                "check this: the sheet names no unit, and {} was taken.",
                name(unit)
            ),
        });
    }
    let sizes = if sure {
        found.sizes.iter().map(|s| size_note(s, unit)).collect()
    } else {
        Vec::new()
    };
    Said {
        name_begins: NAME_BEGINS,
        rows,
        sizes,
        question: (!sure).then_some(QUESTION),
    }
}

fn first_row(found: &Found, sheet: &Sheet) -> String {
    let start = "Measured from the lines: the sheet has no sizes.";
    if found.by == By::Known {
        return format!("{start} All of them go by the one size that you typed.");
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
    let what = if (print - 1.0).abs() < 2.5e-3 {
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
    let has = |d: Doubt| found.factor.doubts().iter().any(|r| r.what == d);
    let why = if has(Doubt::KnownTooShort) {
        "the size that you typed lies on a short line, and this sheet is too coarse for that. Take the longest one"
            .to_string()
    } else if has(Doubt::StretchNotClear) && found.by == By::Known {
        "nothing shows whether the page is as high as it is wide, and one size cannot say it"
            .to_string()
    } else if has(Doubt::StretchNotClear) && found.by == By::Frame {
        "the sheet is too coarse to show whether the page is as high as it is wide".to_string()
    } else if has(Doubt::ScaleAgainstLines) {
        let says = sheet
            .scale
            .map_or("the size that you typed".to_string(), |s| {
                format!("the scale {} with this frame", ratio(s))
            });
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
    format!("{start} {why}.")
}

fn size_note(size: &Size, unit: Unit) -> String {
    let to = mm(size.unit) / mm(unit);
    let measured = format!(
        "{} ± {} {}",
        plain(size.measured * to, 2),
        plain((size.error * to).max(0.01), 2),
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
