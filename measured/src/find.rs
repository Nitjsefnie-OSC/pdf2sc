//! The finder: from the lines and the witnesses of a sheet to the factor, the unit and the sizes.
//! Provenance: original code. Decision: docs/decisions/143-measured.md.

use std::fmt;

use crate::decide::{decide, stated_otherwise};
use crate::neat::{GRIDS, Grid};
use crate::peaks::search;
use crate::score::evidence;
use crate::sizes::{Size, sizes};
use crate::terms::{check, terms};
use crate::{Claim, Lines, Margin, Sheet, Slice, Unit, What, stretch};

/// A sheet that is not measured at all, with the sentence for the person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    TooMuch,
    NoNumber,
    NoError,
    BadTitle,
    BadKnown,
    Nothing,
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::TooMuch => "The sheet has more lines than one part can have, so nothing was measured.",
            Self::NoNumber => "A place of a line is no number, or it lies outside of any paper, so nothing was measured.",
            Self::NoError => "Nobody said how exactly the lines are placed, so nothing was measured.",
            Self::BadTitle => "The scale, the page or the frame has a size that no drawing has, so nothing was measured.",
            Self::BadKnown => "The size that you typed cannot be the size of its line, so nothing was measured. Type it again.",
            Self::Nothing => "The sheet has no two edges that could be measured.",
        })
    }
}

/// The factor between the paper and the part: so many mm of the paper are one mm of the part. It is the scale of the
/// drawing times what the print or the scan made of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Factor {
    pub k: f64,
    /// The unit in which the lengths are round at it.
    pub unit: Unit,
    /// How unlikely it is by chance that the lengths are this round: the logarithm of a likelihood ratio.
    pub evidence: f64,
}

/// The witness that made the factor sure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    /// The scale of the title block, and a frame that is the usual one of a paper at one print.
    Frame,
    /// A size that the person typed.
    Known,
    /// The scale of the title block and a print of 0.90 to 1.10 that nothing else fits. Off unless `Sheet::trust_fit`.
    Fit,
    /// Nothing did: a factor is taken all the same, and each size by it is marked.
    Nothing,
}

/// Why the factor or the unit is not sure. A fact, not a sentence: `say` has the words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Doubt {
    /// No scale stands in the title block: 1:1 and 1:2 draw the same lines.
    ScaleNotNamed,
    /// No frame says how the page was printed, or it is the usual frame of no paper.
    NoFrame,
    /// The lengths are as round, or nearly, at another factor, such as the double or the half.
    DoubleOrHalf,
    /// The lengths are not round at the factor of the title block and the frame, and clearly rounder at another one.
    ScaleAgainstLines,
    /// The frame is the usual one of two papers, at two prints.
    PaperNotClear,
    /// The lengths are round at no factor: nothing confirms what the title block says.
    NotRound,
    /// The lengths that run up are longer or shorter than those across, and it is not clear by how much. Also: one size was
    /// typed or the sheet is coarse, and neither a circle nor a usual frame says that the page is as high as it is wide.
    StretchNotClear,
    /// The size that a person typed lies on a line too short to say the factor within 1 in 100 on this sheet.
    KnownTooShort,
    /// The size that a person typed lies on a line that runs aslant, or nobody said which way, on a page that is stretched.
    KnownAslant,
    /// The sheet names no unit, and the lengths are about as round in mm as in inches.
    UnitNotNamed,
    /// The sheet names a unit, and the lengths are round in the other one.
    UnitAgainstLines,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    /// The factor, with the second best first among its others.
    pub factor: Claim<Factor, Doubt>,
    pub unit: Claim<Unit, Doubt>,
    /// The unit in which a text of the sheet is likely written. Without a named unit and scale `unit` is the mm of the paper as
    /// it is, and the lengths can still be rounder in inches.
    pub texts_in: Unit,
    /// How far the factor is ahead of the second best, in evidence. Infinite when nothing else fits.
    pub lead: f64,
    /// How much longer the page shows a length that runs up than one that runs across. 1: not at all.
    pub stretch: f64,
    /// The print or scan alone, when a witness tells it from the scale of the drawing.
    pub print: Option<f64>,
    /// The paper whose frame it is.
    pub paper: Option<&'static str>,
    pub by: By,
    /// With a typed size, which wins: the factor that the stated scale and the frame give, when it is another one.
    pub stated: Option<f64>,
    /// The lengths are round at the factor. False: the witnesses alone say it.
    pub round: bool,
    pub sizes: Vec<Size>,
}

impl Found {
    /// No question about the factor.
    pub fn is_sure(&self) -> bool {
        self.factor.is_sure()
    }
}

/// The doubts of a claim by their names. That its second best is as good is a doubt of `sheet` and has no name here: one of
/// these always stands beside it.
pub fn named<T>(claim: &Claim<T, Doubt>) -> impl Iterator<Item = Doubt> + '_ {
    claim
        .doubts()
        .iter()
        .filter_map(|raised| match raised.what {
            What::Doubt(doubt) => Some(doubt),
            What::Narrow => None,
        })
}

/// The unit is clear when the other one is this much less likely, in logarithm.
const UNIT_GAP: f64 = 4.6;

pub fn find(lines: &Lines, sheet: &Sheet) -> Result<Found, Refused> {
    check(lines, sheet)?;
    let plain = search(&terms(lines, 1.0, None));
    let (base, clear, peaks) = stretch::find(lines, sheet, plain);
    let at_stretch = |stretch: f64| terms(lines, stretch, None);
    if at_stretch(base).is_empty() {
        return Err(Refused::Nothing);
    }
    let mut decided = decide(&at_stretch, base, &peaks, sheet, lines.error);
    let by_frame = decided.by == By::Frame;
    let by_witness = sheet.known.is_some() || by_frame;
    if !clear || (by_witness && !stretch::witnessed(lines, sheet, by_frame)) {
        decided.doubts.push(Doubt::StretchNotClear);
    }
    let stretch = decided.stretch;
    let terms = at_stretch(stretch);
    let k = decided.taken.k;
    // The unit: mm against the better of the two ways to write inches, at a factor.
    let rounder_at = |k: f64| {
        let [in_mm, fraction, decimal] = GRIDS.map(|grid| (evidence(&terms, k, grid), grid));
        let in_inch = if fraction.0 >= decimal.0 {
            fraction
        } else {
            decimal
        };
        if in_mm.0 >= in_inch.0 {
            (in_mm.1, in_mm.0 - in_inch.0, in_inch.1)
        } else {
            (in_inch.1, in_inch.0 - in_mm.0, in_inch.1)
        }
    };
    let (rounder, ahead, in_inch) = rounder_at(k);
    // The paper was taken as it is because several factors fit: the likeliest of them says in which unit the numbers are.
    let likeliest = match decided.others.first() {
        Some(p) if !decided.round && decided.doubts.contains(&Doubt::DoubleOrHalf) => p.k,
        _ => k,
    };
    let texts_in = sheet
        .unit
        .or(sheet.known.map(|known| known.unit))
        .unwrap_or(rounder_at(likeliest).0.unit());
    // Lengths that are not round say no unit: the one that goes with the factor that was taken, mm where nothing names one.
    let rounder = if decided.round {
        rounder
    } else {
        decided.taken.grid
    };
    let other = |u: Unit| if u == Unit::Mm { Unit::Inch } else { Unit::Mm };
    let unit = match sheet.unit.or(sheet.known.map(|k| k.unit)) {
        Some(named) if named != rounder.unit() && ahead >= UNIT_GAP && decided.round => {
            Claim::only(named).with_doubt(Slice::Settle, Doubt::UnitAgainstLines)
        }
        Some(named) => Claim::only(named),
        None if ahead >= UNIT_GAP && decided.round => Claim::among(
            Slice::Settle,
            rounder.unit(),
            vec![other(rounder.unit())],
            Margin::Clear,
        ),
        None => Claim::among(
            Slice::Settle,
            rounder.unit(),
            vec![other(rounder.unit())],
            Margin::Narrow,
        )
        .with_doubt(Slice::Settle, Doubt::UnitNotNamed),
    };
    // A unit that the sheet names wins: the sizes are written in it, also when the lines look rounder in the other one.
    let written_in = match *unit.value() {
        named if named == rounder.unit() => rounder,
        Unit::Mm => Grid::Mm,
        _ => in_inch,
    };
    let factor = |p: &crate::peaks::Peak| Factor {
        k: p.k,
        unit: p.grid.unit(),
        evidence: p.e,
    };
    let others: Vec<Factor> = decided.others.iter().map(factor).collect();
    let lead = decided
        .others
        .first()
        .map_or(f64::INFINITY, |o| decided.taken.e - o.e);
    let margin = if decided.doubts.is_empty() {
        Margin::Clear
    } else {
        Margin::Narrow
    };
    let mut claim = Claim::among(Slice::Settle, factor(&decided.taken), others, margin);
    for doubt in &decided.doubts {
        claim.doubt(Slice::Settle, *doubt);
    }
    Ok(Found {
        sizes: sizes(&terms, k, written_in, decided.round),
        factor: claim,
        unit,
        texts_in,
        lead,
        stretch,
        print: decided.print,
        paper: decided.paper,
        by: decided.by,
        stated: stated_otherwise(sheet, lines.error, base),
        round: decided.round,
    })
}
