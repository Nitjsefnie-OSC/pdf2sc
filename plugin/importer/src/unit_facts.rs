//! The unit as the statements of the sheet give it (`sheet_facts` of the reader), beside the way this program decided it before:
//! where the two say the same, the statement is the answer; where they differ, the old way stays, and the difference has a name
//! that can be counted (examples/unit_ways.rs). Provenance: original code; the plan is in docs/decisions/311-sheet-facts.md.

use crate::mixed;
use crate::part::Why;
use crate::tried::Doubt;
use crate::unit::{Taken, old_way, word};
use pdf2sc_reader::sizes::{Fact, Sizes, Sure, Unit, UnitSaid, sheet_facts};
use pdf2sc_reader::{Page, Refusal};

/// What a way of deciding comes to, as far as the part can tell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// A part in this unit, and nothing about the unit in the report.
    Quiet(Unit),
    /// A part in this unit, and the report says why it has to be checked.
    Marked(Unit),
    /// No part before the person has said the unit.
    Asked,
}

impl Way {
    fn name(self) -> String {
        match self {
            Way::Quiet(unit) => format!("{} without a mark", word(unit)),
            Way::Marked(unit) => format!("{} with a mark", word(unit)),
            Way::Asked => "no part".into(),
        }
    }
}

/// The way of the statements.
pub fn of_fact(fact: &Fact<UnitSaid>) -> Way {
    match (fact.value.as_ref(), fact.sure) {
        (Some(said), Sure::Sure) => Way::Quiet(said.unit),
        (Some(said), Sure::Marked) => Way::Marked(said.unit),
        _ => Way::Asked,
    }
}

/// The way of the program until now. The row that lists the sizes in the other unit is no doubt about the unit of the sheet:
/// each of those sizes has its own proof.
pub fn of_old(old: &Result<Taken, Why>, sizes: &Sizes) -> Way {
    let lists =
        |taken: &Taken| !sizes.kinds.is_open && taken.told == mixed::row(&sizes.kinds, taken.unit);
    match old {
        Ok(taken) if taken.told.is_none() || lists(taken) => Way::Quiet(taken.unit),
        Ok(taken) => Way::Marked(taken.unit),
        Err(_) => Way::Asked,
    }
}

/// The statement about the unit, when it comes to the same as the old way.
pub fn agreed(page: &Page, sizes: &Sizes, old: &Result<Taken, Why>) -> Option<Fact<UnitSaid>> {
    let fact = sheet_facts(page, sizes).unit;
    (of_fact(&fact) == of_old(old, sizes)).then_some(fact)
}

/// In which way the two differ on this page when nobody chose a unit, as one line without a word of the drawing. None: they
/// agree. `stops`: the person wants no part with a guess.
pub fn differs(page: &Page, stops: bool) -> Result<Option<String>, Refusal> {
    let sizes = page.sizes()?;
    let on_doubt = if stops { Doubt::Stop } else { Doubt::Build };
    let old = of_old(&old_way(page, &sizes, on_doubt), &sizes);
    let new = of_fact(&sheet_facts(page, &sizes).unit);
    let line = format!("before: {}; by the statements: {}", old.name(), new.name());
    Ok((old != new).then_some(line))
}
