//! Sizes from the lines alone (#143): a designer uses round numbers, so the true factor between the paper and the part is the
//! one at which most lengths are round at once. In: the places of the edges, the rounds and what the title block and the paper
//! say. Out: the factor and the unit, each a `Claim` with its second best, and each length as a neat number with its error.
//! Nothing here reads a text or a page, and nothing uses this crate yet.
//! Provenance: original code, after the trial in issue #143 of this repository. Decision: docs/decisions/143-measured.md.

mod alone;
mod both;
mod decide;
mod find;
mod neat;
mod paper;
mod peaks;
mod say;
mod score;
mod sizes;
mod stretch;
mod terms;

pub use both::{Read, Verdict, number, with_text};
pub use find::{By, Doubt, Factor, Found, Refused, find, named};
pub use neat::{plain, written};
pub use paper::{FromFrame, PAPERS, Print, from_frame, print_kind, steps};
pub use pdf2sc_sheet::{Claim, Margin, Slice, Unit, What};
pub use say::{Said, say, text_note};
pub use sizes::Size;

/// Which way a length runs on the page. A scanner can stretch one way more than the other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Across,
    Up,
    /// Aslant, or not known.
    Free,
}

/// The places of the parallel edges of one view, and of the middles of its rounds, along one way: in mm of the paper.
#[derive(Clone, Debug, PartialEq)]
pub struct Edges {
    pub way: Way,
    pub at: Vec<f64>,
}

/// A round as the page shows it, in mm of the paper. Of an arc the radius is what a designer gives, of a circle the diameter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Round {
    pub wide: f64,
    pub high: f64,
    pub arc: bool,
}

/// A length by itself, such as a diameter in the side view of a turned part.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lone {
    pub way: Way,
    pub long: f64,
}

/// What the lines of a sheet measure. Slices 5 and 6 would hand this on; the trial makes it from the true part.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lines {
    pub edges: Vec<Edges>,
    pub rounds: Vec<Round>,
    pub lone: Vec<Lone>,
    /// One length that two views show, across in one and up in the other.
    pub same: Vec<[f64; 2]>,
    /// One standard deviation of the place of an edge, in mm of the paper.
    pub error: f64,
}

/// One size that the person typed: this long on the paper, in mm, as the page shows it, is this much.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Known {
    /// Which way its line runs: a page can be longer up than across.
    pub way: Way,
    pub long: f64,
    pub is: f64,
    pub unit: Unit,
}

/// The witnesses that are no line of the part.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sheet {
    /// The unit that the sheet names.
    pub unit: Option<Unit>,
    /// The scale of the title block: 0.5 for 1:2.
    pub scale: Option<f64>,
    /// The page, wide and high, in mm.
    pub paper: Option<[f64; 2]>,
    /// The frame, wide and high, in mm of the page.
    pub frame: Option<[f64; 2]>,
    pub known: Option<Known>,
    /// For the trial, and off: call a stated scale with a print of 0.90 to 1.10 sure also without a frame. Off, it is taken
    /// too, as one witness of the two that a sure scale needs.
    pub trust_fit: bool,
}

/// What a size is of: the way from one edge of a group to another, a round or a lone length, by their numbers in `Lines`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Of {
    Edge {
        group: usize,
        from: usize,
        to: usize,
    },
    Round(usize),
    Lone(usize),
}
