//! Puts what can be taken for a missing size into the file of dimensions, one after the other, until there is a part (#201). The
//! importer and the page both do it here. Each thing that was taken comes back with the sentence that marks it "check this:".
//! When there is no part all the same, nothing stays in the file, and the person reads the question.
//! Provenance: original code. What can be taken, and what speaks against it, only build/lack.rs says.

use crate::build::Stop;
use crate::build::lack::Lack;
use crate::build::plan::{Which, plan_with};
use crate::file::File;

/// What stands for the word CENTERED at a hole that was put into the middle without one. No word of a drawing becomes this: those
/// that the builder takes for CENTERED are in capital letters (given.rs).
pub const AS_DRAWN: &str = "drawn in the middle";

/// So many things are taken for one part, and no more: nobody would check them all.
const MOST: usize = 40;

/// What was in the file before.
enum Before {
    Count(f64),
    Elsewhere,
}

/// One thing that the drawing does not say.
pub struct Taken {
    /// The number of its size in the file.
    pub size: usize,
    /// The question about it, and all that is to say.
    pub ask: String,
    pub whole: String,
    before: Before,
}

fn take(file: &mut File, lack: Lack) -> Option<Taken> {
    Some(match lack {
        Lack::Not(_) => return None,
        Lack::Middle(size) => {
            file.dimensions[size].in_the_middle = true;
            Taken {
                size,
                ask: "is it in the middle?".into(),
                whole: "No text says where this hole is. It is drawn in the middle of its view, and was put there.".into(),
                before: Before::Elsewhere,
            }
        }
        Lack::Equal(size, many) => Taken {
            size,
            ask: format!("is it for all {many} equal rounds?"),
            whole: format!(
                "It stands at one of {many} equal rounds, and no text gives the size of the others. It was taken for all of them."
            ),
            before: Before::Count(std::mem::replace(
                &mut file.dimensions[size].count,
                many as f64,
            )),
        },
    })
}

/// The reason, and why nothing was taken there.
fn told(mut stop: Stop) -> Stop {
    if let Some(Lack::Not(why)) = stop.lack.as_deref() {
        stop.about += &format!("; it was not taken from the lines, because {why}");
    }
    stop
}

/// Takes all that can be taken, and leaves it in the file also when there is still no part. `middle`: what is drawn in the
/// middle may be put there; not when the person has said that it is not meant so.
pub fn take_all(file: &mut File, middle: bool) -> (Vec<Taken>, Option<Stop>) {
    let mut taken = Vec::new();
    loop {
        let Err(stop) = plan_with(file, Which::None) else {
            return (taken, None);
        };
        let may = |lack: &Lack| taken.len() < MOST && (middle || !matches!(lack, Lack::Middle(_)));
        let lack = stop.lack.as_deref().cloned().filter(may);
        match lack.and_then(|lack| take(file, lack)) {
            Some(one) => taken.push(one),
            None => return (taken, Some(told(stop))),
        }
    }
}

pub fn undo(file: &mut File, taken: Vec<Taken>) {
    for t in taken.into_iter().rev() {
        match t.before {
            Before::Count(count) => file.dimensions[t.size].count = count,
            Before::Elsewhere => file.dimensions[t.size].in_the_middle = false,
        }
    }
}

/// What was taken for the part, or why there is none; then the file is as it was.
pub fn assume(file: &mut File, middle: bool) -> Result<Vec<Taken>, Stop> {
    let (taken, stop) = take_all(file, middle);
    let Some(stop) = stop else {
        return Ok(taken);
    };
    undo(file, taken);
    Err(stop)
}
