//! In which unit the part is built: the one that the person chose, the one that the drawing names, or the likely one, and then each
//! number says "check this:". When the signs of the sheet disagree or are too few, there is no part.
//! Provenance: original code; the rules are in docs/decisions/187-unit-from-the-sheet.md. What the signs are stands in `reader/`.

use crate::part::Why;
use pdf2sc_reader::sizes::{Says, Sizes, Unit, UnitSigns};
use pdf2sc_reader::{Page, Refusal};

/// How the choice is found: a drop does not ask for it.
const CHOOSE: &str = "Open it from the Plugins menu and choose the Unit there";
/// The title of a point in the report.
pub const WRONG: &str = "The unit that you chose may be wrong";

pub struct Taken {
    pub unit: Unit,
    /// Who said it, in the words of docs/format.md.
    pub from: &'static str,
    /// Why each number of the part has to be checked.
    pub doubt: Option<String>,
    /// For the report: a title, and the reason.
    pub told: Option<(&'static str, String)>,
}

/// The unit that the person chose. It can be left over from the drawing before.
pub struct Choice {
    pub unit: Unit,
    /// The sheet as it is read without the choice, which would hide what is against it.
    pub plain: Sizes,
    pub against: Option<Against>,
}

/// What the drawing says against the choice.
#[derive(Clone)]
pub struct Against {
    /// For the first line of the report.
    pub line: String,
    /// The same with the signs.
    pub whole: String,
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

fn against(page: &Page, plain: &Sizes, unit: Unit) -> Option<Against> {
    // Centimeters are refused in any case.
    if plain.unit == Some(unit) || plain.foreign.is_some() {
        return None;
    }
    let (yes, no) = (word(unit), word(other(unit)));
    let signs = page.unit_signs(plain);
    let signs = signs.strong(other(unit));
    let says = if plain.unit.is_some() {
        format!("the drawing says {no}")
    } else if plain.units.len() > 1 {
        format!("the drawing names {no} too")
    } else if signs.is_empty() {
        return None;
    } else {
        format!("the sheet speaks for {no}")
    };
    let line = format!("You chose {yes}, but {says}");
    let whole = if plain.unit.is_some() || signs.is_empty() {
        format!("{line}.")
    } else {
        format!("{line}: {}.", signs.join("; "))
    };
    Some(Against {
        line: format!("{line}."),
        whole,
    })
}

impl Choice {
    pub fn new(page: &Page, unit: Unit) -> Result<Self, Refusal> {
        let plain = page.sizes()?;
        Ok(Choice {
            unit,
            against: against(page, &plain, unit),
            plain,
        })
    }

    /// The person has the last word. When the drawing says something else, each number tells it.
    fn taken(&self) -> Taken {
        let doubt = self.against.as_ref().map(|a| a.whole.clone());
        let told = match &doubt {
            Some(text) => Some((WRONG, text.clone())),
            None if self.plain.unit.is_some() => None,
            None => {
                let yes = word(self.unit);
                let text = format!("The drawing does not name its unit. You chose {yes}.");
                Some(("The unit is the one that you chose", text))
            }
        };
        Taken {
            unit: self.unit,
            from: "person",
            told,
            doubt,
        }
    }
}

pub fn taken(page: &Page, sizes: &Sizes, choice: Option<&Choice>) -> Result<Taken, Why> {
    if let Some(unit) = sizes.foreign {
        return Err(Why::new(format!(
            "it is in {unit}, and only mm and inches are read"
        )));
    }
    if let Some(choice) = choice {
        return Ok(choice.taken());
    }
    if let Some(unit) = sizes.unit {
        return Ok(Taken {
            unit,
            from: "drawing",
            doubt: None,
            told: None,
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
    })
}
