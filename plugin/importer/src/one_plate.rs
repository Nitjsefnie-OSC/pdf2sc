//! "One flat plate" in the form that SolidCraft shows before it opens the drawing (#201): what a tick changes, and when a report asks
//! for it. Without the tick no plate is made of a drawing whose views say something else.
//! Provenance: original code; which view it is about, `plugin/src/plate.rs` says.

use crate::answers::Answers;
use crate::ask::Question;
use crate::measured::with_any_thickness;
use crate::part::{Why, refusal};
use crate::sizes::Read;
use crate::words::plain;
use pdf2sc_plugin::answers::{has_thickness, missing, thick};
use pdf2sc_plugin::build::Stop;
use pdf2sc_plugin::build::places::NO_SIZE;
use pdf2sc_plugin::plate::{is_plate, plate_of};

/// The reason of the importer itself (reasons.txt).
const PLATE: &str = "views that make no part, and one of them could be a flat plate";

/// The question instead of this reason, when a yes would make a part. The reason itself stands below it.
fn asks(read: Read, stop: &Stop) -> Why {
    let why = refusal(read.file, stop);
    let about = [plain(&why.rule).0, why.about].map(|t| t.trim_end_matches('.').to_string());
    let about: Vec<String> = about.into_iter().filter(|t| !t.is_empty()).collect();
    Why {
        about: format!("{}.", about.join(": ")),
        ..Why::new(PLATE)
    }
}

fn can_be_measured(read: &mut Read) -> bool {
    let n = read.file.dimensions.len();
    let can = with_any_thickness(&mut read.file, None).is_ok();
    read.file.dimensions.truncate(n);
    can
}

/// Puts the tick to the sizes, or asks for it. The row is for a tick that changes nothing.
pub fn one_plate(mut read: Read, typed: Answers) -> Result<(Read, Option<[String; 2]>), Why> {
    let lacks = missing(&mut read.file);
    // One view and no thickness: that is a plate for the builder too, and only the tick says that all goes through.
    let is_open = match &lacks {
        Ok(lacks) => lacks.thickness,
        Err(_) => true,
    };
    let plate = if is_open {
        plate_of(&mut read.file, true)
    } else {
        None
    };
    match (typed.plate, plate, lacks) {
        (true, Some(plate), _) => {
            is_plate(&mut read.file, &plate);
            let beside = plate.thick.filter(|_| typed.thickness.is_none());
            if let Some(mm) = beside.filter(|_| !has_thickness(&read.file)) {
                thick(&mut read.file, mm);
                let ask = Question::new(
                    "is it how thick the plate is?",
                    "It stands at the view of its edge, and the plate was made so thick.",
                );
                let last = read.file.dimensions.len() - 1;
                read.doubts.entry(last).or_default().push(ask);
            }
            Ok((read, None))
        }
        (true, None, _) => {
            let why = if is_open {
                "No view makes a flat plate: another view shows that it is none, or a size is missing."
            } else {
                "The part does not need it: the views show its shape. Compare the two."
            };
            let row = "\"One flat plate\" is ticked, and was not used";
            Ok((read, Some([row.into(), why.into()])))
        }
        // A size is missing, and one stands on the sheet that nobody could read: that is what to look at first.
        (false, _, Err(stop)) if stop.rule == NO_SIZE && !read.file.unusable.is_empty() => {
            Ok((read, None))
        }
        // When all views together lack only what the lines show, that is the question (measured.rs).
        (false, Some(plate), Err(stop)) if plate.whole || !can_be_measured(&mut read) => {
            Err(asks(read, &stop))
        }
        _ => Ok((read, None)),
    }
}
