//! A number across a round part without a sign for a diameter. The builder can take such a length as a diameter (#188), and the reader
//! can read it as one from what is drawn around it (#301). Whoever did it: it is one guess, with one question.
//! Provenance: original code; the rules are docs/decisions/188-turned-readings.md and docs/decisions/301-round-or-flat.md.

use crate::part::Why;
use crate::sizes::Read;
use pdf2sc_plugin::build::turned_reading::Round;
use pdf2sc_plugin::file::Kind;
use pdf2sc_plugin::short;

/// What the reader asks, as long as nobody has taken it for one of the two.
pub const EITHER: &str = "is it a length or a diameter?";
/// The question when it was taken as a diameter.
pub const DIAMETER: &str = "is it a diameter?";
/// The reason of the importer when nobody has (reasons.txt).
const OPEN: &str = "numbers without a sign that can be lengths or diameters";
/// Letters of a size in that reason.
const TEXT: usize = 24;

/// The sizes of this kind with this question.
fn asked(read: &Read, kind: Kind, short: &str) -> Vec<usize> {
    let all = read.doubts.iter();
    let its = all.filter(|(i, asks)| {
        let size = read.file.dimensions.get(**i);
        size.is_some_and(|d| d.kind == kind) && asks.iter().any(|a| a.short == short)
    });
    its.map(|(i, _)| *i).collect()
}

/// What was taken for a round part: by the builder, which says so in `assumed`, and by the reader.
pub fn taken(read: &Read, assumed: &[String]) -> Option<Round> {
    Round::and_read(Round::taken(assumed), asked(read, Kind::Diameter, DIAMETER))
}

/// The builder took this length as a diameter, or as the size of a round (over_round.rs): that answers what the reader asked, and has
/// a question of its own.
pub fn answered(read: &mut Read, size: usize) {
    if let Some(asks) = read.doubts.get_mut(&size) {
        asks.retain(|a| a.short != EITHER);
    }
}

/// Why there is no part when a length can also be a diameter, and nobody may guess.
pub fn undecided(read: &Read) -> Option<Why> {
    let open = asked(read, Kind::Length, EITHER);
    let text = |i: &usize| Some(short(read.file.dimensions.get(*i)?.text.as_deref()?, TEXT));
    let all: Vec<String> = open.iter().filter_map(text).collect();
    (!open.is_empty()).then(|| Why {
        about: format!("No sign for a diameter at {}.", all.join(", ")),
        ..Why::new(OPEN)
    })
}
