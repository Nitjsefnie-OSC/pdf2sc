//! Reads the sizes of a page, and where no word says the unit but some sizes do, the whole page once in mm and once in inches: the
//! lines of the sizes that name a unit say the scale, and the others have to fit it.
//! Provenance: original code; the rule is in docs/decisions/301-unit-kinds.md (#301).

use super::read::read_as;
use super::{Sizes, Unit};
use crate::{Page, Refusal};

/// `chosen`: the unit that a person chose.
pub fn read(page: &Page, chosen: Option<Unit>) -> Result<Sizes, Refusal> {
    let first = read_as(page, chosen, None)?;
    let is_open = chosen.is_none() && first.unit.is_none() && first.foreign.is_none();
    if !is_open || !first.kinds.can_say() {
        return Ok(first);
    }
    let [mm, inch] = [Unit::Mm, Unit::Inch].map(|unit| read_as(page, None, Some(unit)));
    let (mm, inch) = (mm?, inch?);
    // Both or neither: the person has to say it.
    Ok(match (mm.kinds.fits(), inch.kinds.fits()) {
        (true, false) => mm,
        (false, true) => inch,
        _ => first,
    })
}
