//! In which unit the part is built: the one that the person chose, the one that the drawing names, or the likely one, and then each
//! number says "check this:". When the signs of the sheet disagree or are too few, there is no part.
//! Provenance: original code; the rules are in docs/decisions/187-unit-from-the-sheet.md. What the signs are stands in `reader/`.

use crate::part::Why;
use pdf2sc_reader::Page;
use pdf2sc_reader::sizes::{Says, Sizes, Unit, UnitSigns};

/// How the choice is found: a drop does not ask for it.
const CHOOSE: &str = "Open it from the Plugins menu and choose the Unit there";

pub struct Taken {
    pub unit: Unit,
    /// Who said it, in the words of docs/format.md.
    pub from: &'static str,
    /// Why each number of the part has to be checked.
    pub doubt: Option<String>,
    /// For the report: a title, and the reason.
    pub told: Option<(&'static str, String)>,
    /// For its first line.
    pub against: Option<String>,
}

fn word(unit: Unit) -> &'static str {
    match unit {
        Unit::Mm => "mm",
        Unit::Inch => "inches",
    }
}

fn other(unit: Unit) -> Unit {
    match unit {
        Unit::Mm => Unit::Inch,
        Unit::Inch => Unit::Mm,
    }
}

fn refused(line: &str, signs: Option<&UnitSigns>) -> Why {
    let all = [Unit::Mm, Unit::Inch].into_iter().filter_map(|unit| {
        let list = signs?.of(unit);
        (!list.is_empty()).then(|| format!("For {}: {}.", word(unit), list.join("; ")))
    });
    Why {
        line: format!("{line}. {CHOOSE}"),
        more: all.collect::<Vec<_>>().join(" "),
    }
}

/// The person has the last word. When the drawing says something else, it is told at each number and in the first line: the choice
/// can be left over from the drawing before.
fn chosen(page: &Page, sizes: &Sizes, unit: Unit) -> Taken {
    let (yes, no) = (word(unit), word(other(unit)));
    let signs = page.unit_signs(sizes);
    let signs = signs.of(other(unit));
    // The short one is for the first line.
    let (against, doubt) = match sizes.unit {
        Some(named) if named != unit => {
            let line = format!("You chose {yes}, but the drawing says {no}.");
            (Some(line.clone()), Some(line))
        }
        None if sizes.units.len() > 1 => {
            let line = format!("You chose {yes}, but the drawing names {no} too.");
            (Some(line.clone()), Some(line))
        }
        None if !signs.is_empty() => {
            let line = format!("You chose {yes}, but the sheet speaks for {no}");
            let whole = format!("{line}: {}.", signs.join("; "));
            (Some(format!("{line}.")), Some(whole))
        }
        _ => (None, None),
    };
    let told = match &doubt {
        Some(text) => Some(("The unit that you chose may be wrong", text.clone())),
        None if sizes.unit.is_some() => None,
        None => {
            let text = format!("The drawing does not name its unit. You chose {yes}.");
            Some(("The unit is the one that you chose", text))
        }
    };
    Taken {
        unit,
        from: "person",
        told,
        doubt,
        against,
    }
}

pub fn taken(page: &Page, sizes: &Sizes, choice: Option<Unit>) -> Result<Taken, Why> {
    if let Some(unit) = sizes.foreign {
        return Err(Why::new(format!(
            "it is in {unit}, and only mm and inches are read"
        )));
    }
    if let Some(unit) = choice {
        return Ok(chosen(page, sizes, unit));
    }
    if let Some(unit) = sizes.unit {
        return Ok(Taken {
            unit,
            from: "drawing",
            doubt: None,
            told: None,
            against: None,
        });
    }
    if sizes.units.len() > 1 {
        return Err(refused("it names more than one unit", None));
    }
    let signs = page.unit_signs(sizes);
    let unit = match signs.says() {
        Says::Likely(unit) => unit,
        Says::Differ => {
            let line = "its signs for mm and for inches do not agree";
            return Err(refused(line, Some(&signs)));
        }
        Says::TooFew => {
            let line = "it does not say whether it is in mm or in inches";
            return Err(refused(line, Some(&signs)));
        }
    };
    let text = format!(
        "The drawing does not name its unit. It was taken as {}: {}.",
        word(unit),
        signs.of(unit).join("; ")
    );
    Ok(Taken {
        unit,
        from: "default",
        doubt: Some(text.clone()),
        told: Some(("Taken without the drawing saying it", text)),
        against: None,
    })
}
