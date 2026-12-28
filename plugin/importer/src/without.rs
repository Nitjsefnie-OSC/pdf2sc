//! What the design has when no part can be made from a drawing (#201): the views as sketches in true size and the sizes as
//! parameters, so that a person can go on with them. What a part would stop at, such as an unknown unit, is taken as it is
//! likely here, and each size says "check this:".
//! Provenance: original code; how the views are found and how large they are stands in `plugin/src/sketches.rs`.

use crate::kept::Kept;
use crate::part::review;
use crate::sheet::all_lines;
use crate::sizes::{Read, Source, read_in};
use crate::unit::{self, Choice, Taken, word};
use pdf2sc_plugin::file::Kind;
use pdf2sc_plugin::sketches::Sketches;
use pdf2sc_reader::Page;
use pdf2sc_reader::sizes::{Sizes, State, Unit};
use serde_json::Value;

#[derive(Default)]
pub struct Without {
    pub params: Vec<Value>,
    pub sketches: Option<Sketches>,
    pub kept: Kept,
}

impl Without {
    pub fn new(read: Read) -> Self {
        let sketches = Sketches::new(&read.file);
        let mut out = Without {
            kept: Kept {
                views: sketches.as_ref().map_or(0, Sketches::count),
                unsure: sketches.as_ref().map_or(0, Sketches::unsure),
                ..Kept::default()
            },
            sketches,
            ..Without::default()
        };
        let kinds: Vec<Kind> = read.file.dimensions.iter().map(|d| d.kind).collect();
        if let Ok((params, not)) = review(read) {
            // Those that are not there, each with its reason. A note is no size.
            let gone = params.names.iter().zip(&kinds).filter(|(n, _)| n.is_none());
            let not = gone.zip(not).filter(|((_, kind), _)| **kind != Kind::Note);
            out.kept.there = params.all.len();
            out.kept.doubtful = params.doubtful;
            out.kept.not = not.map(|(_, text)| text).collect();
            out.params = params.all;
        }
        out
    }
}

/// The unit that fits the lines, or else the one with more signs.
fn likely(page: &Page, sizes: &Sizes) -> Unit {
    let fits = |unit: &Unit| {
        let read = page.sizes_in(Some(*unit));
        read.is_ok_and(|s| s.scale.state == State::Agree)
    };
    let signs = page.unit_signs(sizes);
    let more = if signs.of(Unit::Inch).len() > signs.of(Unit::Mm).len() {
        Unit::Inch
    } else {
        Unit::Mm
    };
    let by_lines = [Unit::Mm, Unit::Inch].into_iter().find(fits);
    sizes.scale.unit.or(by_lines).unwrap_or(more)
}

/// `sizes`: as they were read for the part.
pub fn without(page: &Page, sizes: &Sizes, source: &Source, choice: Option<&Choice>) -> Without {
    let mut guessed = None;
    let read = match unit::taken(page, sizes, choice) {
        Ok(taken) => read_in(page, sizes, source, choice, taken),
        Err(why) if sizes.foreign.is_some() => Err(why),
        Err(_) => {
            let unit = likely(page, sizes);
            guessed = Some(word(unit));
            let its = page.sizes_in(Some(unit));
            read_in(
                page,
                its.as_ref().unwrap_or(sizes),
                source,
                None,
                guess(unit),
            )
        }
    };
    // Without its sizes a sheet still has its views.
    let read = read.or_else(|_| {
        guessed = None;
        let mut bare = sizes.clone();
        bare.sizes.clear();
        bare.notes.clear();
        (bare.scale.per_point, bare.scale.per_words) = (None, None);
        read_in(page, &bare, source, None, guess(Unit::Mm))
    });
    let Ok(mut read) = read else {
        return Without::default();
    };
    if read.file.drawing.lines.is_none() {
        read.file.drawing.lines = all_lines(page);
    }
    let mut out = Without::new(read);
    out.kept.guessed = guessed.filter(|_| out.kept.there > 0);
    out
}

fn guess(unit: Unit) -> Taken {
    let its = word(unit);
    let text = format!("The drawing does not say for sure in which unit it is. {its} was taken.");
    Taken {
        unit,
        from: "default",
        doubt: Some(text),
        told: None,
    }
}
