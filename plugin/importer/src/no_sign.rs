//! A number across a round part without a sign for a diameter. The builder can take such a length as a diameter (#188), and the reader
//! can read it as one from what is drawn around it (#301). Whoever did it: it is one guess, with one question.
//! Provenance: original code; the rules are docs/decisions/188-turned-readings.md and docs/decisions/301-round-or-flat.md.

use crate::ask::Question;
use crate::sizes::Read;
use pdf2sc_plugin::build::turned_reading::Round;
use pdf2sc_plugin::file::Kind;

/// What the reader asks, as long as nobody has taken it for one of the two.
pub const EITHER: &str = "is it a length or a diameter?";
/// The question when it was taken as a diameter.
pub const DIAMETER: &str = "is it a diameter?";

fn is_open(ask: &Question) -> bool {
    ask.short == EITHER
}

/// What was taken for a round part: by the builder, which says so in `assumed`, and by the reader.
pub fn taken(read: &mut Read, assumed: &[String]) -> Option<Round> {
    let mut signs = Vec::new();
    for (i, asks) in &mut read.doubts {
        let size = read.file.dimensions.get(*i);
        if size.is_some_and(|d| d.kind == Kind::Diameter) {
            for ask in asks.iter_mut().filter(|a| is_open(a)) {
                ask.short = DIAMETER.into();
                signs.push(*i);
            }
        }
    }
    let round = Round::taken(assumed);
    if signs.is_empty() {
        return round;
    }
    let (own, end) = round.map_or((Vec::new(), false), |r| (r.signs, r.end));
    signs.extend(own);
    signs.sort_unstable();
    signs.dedup();
    Some(Round { signs, end })
}

/// The builder took this length as a diameter, or as the size of a round (over_round.rs): that answers what the reader asked, and has
/// a question of its own.
pub fn answered(asks: &mut Vec<Question>) {
    asks.retain(|a| !is_open(a));
}
