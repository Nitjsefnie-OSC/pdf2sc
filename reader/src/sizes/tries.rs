//! Reads the sizes of a page, and where no word says the unit but some sizes do, the whole page once in mm and once in inches: the
//! lines of the sizes that name a unit say the scale, and the others have to fit it.
//! Provenance: original code; the rule is in docs/decisions/301-unit-kinds.md (#301).

use super::read::read_as;
use super::{Sizes, Unit};
use crate::{Page, Refusal};
use std::collections::HashSet;

/// `chosen`: the unit that a person chose. `known`: the texts of the page that something else has read.
pub fn read_page(
    page: &Page,
    chosen: Option<Unit>,
    known: &HashSet<usize>,
) -> Result<Sizes, Refusal> {
    let first = read_as(page, chosen, None, known)?;
    let is_open = chosen.is_none() && first.unit.is_none() && first.foreign.is_none();
    if !is_open || !first.kinds.can_say() {
        return Ok(first);
    }
    let [mm, inch] = [Unit::Mm, Unit::Inch].map(|unit| read_as(page, None, Some(unit), known));
    let (mm, inch) = (mm?, inch?);
    // Both or neither: the person has to say it.
    Ok(match (mm.kinds.fits(), inch.kinds.fits()) {
        (true, false) => mm,
        (false, true) => inch,
        _ => first,
    })
}
