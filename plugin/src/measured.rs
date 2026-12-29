//! All sizes that no text gives in one list (#201): also more than assume.rs takes by itself, and the rounds. The person answers once
//! for all of them. Nothing of it is taken without that yes, and each one says "?? check this:" in the part.
//! Provenance: original code. What can be measured, and what forbids it, only build/lack.rs says.

use crate::assume::{Taken, take_everything, undo};
use crate::build::Stop;
use crate::file::File;

/// Puts what the lines say into the file behind the other sizes, until there is a part, and says it of each of them. What can be
/// taken beside that, `assume` takes. When there is no part all the same, the file is as it was. `middle`: as in `assume`.
pub fn measure(file: &mut File, middle: bool) -> Result<Vec<Taken>, Stop> {
    let (taken, stop) = take_everything(file, middle);
    if let Some(stop) = stop {
        undo(file, taken);
        return Err(stop);
    }
    let (new, other) = taken.into_iter().partition(Taken::is_new);
    undo(file, other);
    Ok(new)
}
