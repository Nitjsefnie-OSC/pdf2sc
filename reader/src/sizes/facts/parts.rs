//! Whether the sheet shows one part or several, as a fact: the signs of assembly.rs and whether they are enough.
//! Provenance: original code (#311); the rule is in docs/decisions/293-several-parts.md.

use super::{Fact, PartsSaid, Sure};
use crate::sizes::{Sign, Sizes, are_several};

pub fn parts(sizes: &Sizes) -> Fact<PartsSaid> {
    let signs = &sizes.assembly;
    let by: Vec<String> = signs.iter().map(ToString::to_string).collect();
    let counts = signs.iter().filter_map(|s| match s {
        Sign::List(n) => Some(*n),
        Sign::Named { names, .. } => Some(names.len()),
        Sign::Circles(all) => Some(all.len()),
        Sign::Mirrored(_) => Some(2),
        Sign::Listed(_) | Sign::Title(_) => None,
    });
    let count = counts.max();
    let several = Some(PartsSaid {
        several: true,
        count,
    });
    match (signs.is_empty(), are_several(signs)) {
        (true, _) => Fact::new(
            Some(PartsSaid {
                several: false,
                count: Some(1),
            }),
            Sure::Sure,
            by,
            "nothing on the sheet speaks of a second part",
        ),
        (false, true) => Fact::new(several, Sure::Sure, by, "its signs say several parts"),
        (false, false) => Fact::new(
            several,
            Sure::Marked,
            by,
            "one sign of several parts, which can mean something else",
        ),
    }
}
