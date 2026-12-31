//! A sheet that does not name its projection (#375). Where the views alone do not tell it (`plugin/src/build/which_end.rs`), both parts are
//! made and each is compared with all lines of the sheet. When only one has them, seen and hidden, it is the one, and the report says
//! so. The same part either way is no question, two parts are one. When neither can be, the reason is what does not fit. A part whose
//! hidden lines the sheet leaves out is not told by its lines: then it stays the question that it was. So does a sheet with a section,
//! which cuts away what would hide an edge, and often does not show what lies behind it (docs/decisions/201-always-a-file.md).
//! Provenance: original code; the meaning of full and dashed lines, as every book of drawing has it.

use crate::compare::are_one;
use crate::part::{UNLIKE, Why};
use crate::sizes::Read;
use crate::tried::{Tried, Way, Went};
use pdf2sc_plugin::build::explain::UNEXPLAINED;
use pdf2sc_plugin::build::views::NO_PROJECTION;
use pdf2sc_plugin::file::Projection;

/// Whether this says that the lines of the part and those of the sheet differ. Any other reason says nothing about the projection.
fn is_of_lines(why: &Why) -> bool {
    why.rule == UNEXPLAINED || why.rule == UNLIKE && why.about.contains(" line")
}

/// A part with one line that does not fit does not have all lines of the sheet.
fn fits((rows, made): Went) -> Went {
    let made = made.and_then(|made| match &made.built.odd {
        Some(odd) => Err(Why {
            about: format!("One line does not fit the others: {odd}."),
            cut: made.built.cut,
            ..Why::new(UNLIKE)
        }),
        None => Ok(made),
    });
    (rows, made)
}

/// The part in the only projection that fits, with the row that says so. `against`: what does not fit in the other one.
fn only(mut made: Tried, name: &str, against: &Why) -> Tried {
    let why = if against.rule == UNEXPLAINED {
        "dashed lines would show nothing"
    } else {
        "its full and dashed lines would be others"
    };
    made.built.assumed.push(format!(
        "the views are in {name}-angle projection, which the sheet does not say: in the other one {why}"
    ));
    made
}

/// Why neither makes a part: what stops it anyway goes before what the lines say.
fn neither(third: Why, first: Why) -> Why {
    let other = is_of_lines(&third) && !is_of_lines(&first);
    if other { first } else { third }
}

/// `go`: from the sizes to a part. The flat plate has no projection.
pub fn either_way(read: Read, way: Way, go: &dyn Fn(Read) -> Went) -> Went {
    if way == Way::Plate || read.file.drawing.projection.is_some() {
        return go(read);
    }
    let as_it_is = go(read.clone());
    let is_open = |why: &Why| why.rule == NO_PROJECTION || is_of_lines(why);
    if !as_it_is.1.as_ref().is_err_and(is_open) {
        return as_it_is;
    }
    let is_asked = as_it_is
        .1
        .as_ref()
        .is_err_and(|why| why.rule == NO_PROJECTION);
    let with = |projection: Projection| {
        let mut read = read.clone();
        *read.file.drawing.projection = Some(projection);
        fits(go(read))
    };
    // It fits all lines, and none that it needs is missing.
    let is_shown = |made: &Tried| !made.built.left_out;
    let ((rows, third), (other_rows, first)) = (with(Projection::Third), with(Projection::First));
    let is_cut = |made: &Result<Tried, Why>| match made {
        Ok(made) => made.built.cut,
        Err(why) => why.cut,
    };
    if is_cut(&third) || is_cut(&first) {
        return as_it_is;
    }
    match (third, first) {
        (Ok(third), Ok(first)) if are_one(&third.built.solid, &first.built.solid) => {
            if first.guesses.steps < third.guesses.steps {
                (other_rows, Ok(first))
            } else {
                (rows, Ok(third))
            }
        }
        (Ok(made), Err(why)) if is_of_lines(&why) && is_shown(&made) => {
            (rows, Ok(only(made, "third", &why)))
        }
        (Err(why), Ok(made)) if is_of_lines(&why) && is_shown(&made) => {
            (other_rows, Ok(only(made, "first", &why)))
        }
        // Which lines differ is said for the projection that the views show, when they show one.
        (Err(third), Err(first)) if is_asked || !(is_of_lines(&third) && is_of_lines(&first)) => {
            (rows, Err(neither(third, first)))
        }
        _ => as_it_is,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn why(rule: &str, about: &str) -> Why {
        Why {
            about: about.into(),
            ..Why::new(rule)
        }
    }

    #[test]
    fn only_a_line_speaks_against_a_projection() {
        assert!(is_of_lines(&why(
            UNLIKE,
            "the view from the right lacks a hidden line of the part."
        )));
        assert!(is_of_lines(&why(UNEXPLAINED, "the front view.")));
        assert!(!is_of_lines(&why(
            UNLIKE,
            "the size 12 mm does not fit the place where it is marked."
        )));
        assert!(!is_of_lines(&why(
            "a circle without a size",
            "the front view."
        )));
    }

    #[test]
    fn what_stops_the_part_anyway_comes_first() {
        let line = || why(UNLIKE, "the view from the left lacks a line of the part.");
        let size = || why("a circle without a size", "the front view.");
        assert_eq!(neither(line(), size()).rule, "a circle without a size");
        assert_eq!(neither(size(), line()).rule, "a circle without a size");
        assert_eq!(neither(line(), line()).rule, UNLIKE);
    }
}
