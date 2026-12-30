//! When a factor is sure, and when it is a question.
//! Provenance: original code. Round numbers alone never make it sure: the double of each round length is round too. A witness
//! has to name the factor (the scale of the title block with a frame that says how the page was printed, or one size that the
//! person typed), and the lengths confirm it or speak against it.

use crate::alone::alone;
use crate::find::{By, Doubt};
use crate::neat::{GRIDS, Grid, mm};
use crate::paper::{Print, frame_stretches, from_frame, print_kind};
use crate::peaks::{Peak, same, tolerance};
use crate::score::{Term, evidence, plainness, refine};
use crate::{Known, Sheet, Unit, Way};

#[derive(Clone, Debug)]
pub struct Decided {
    pub taken: Peak,
    /// What else it can be, the likeliest first.
    pub others: Vec<Peak>,
    pub doubts: Vec<Doubt>,
    pub by: By,
    pub print: Option<f64>,
    pub paper: Option<&'static str>,
    pub round: bool,
    /// How much longer the page shows a length that runs up than one across: the frame can say another one than the lines.
    pub stretch: f64,
}

/// The lengths at a factor are compared with those at this many factors beside it, up to half as large again and down to
/// two thirds. So the test fits the sheet: on a coarse scan whole mm are hardly told apart, and the lengths at the true
/// factor are still far likelier than beside it.
const DECOYS: usize = 64;
/// Round: this many standard deviations above the mean of those beside it.
const LIFTED: f64 = 2.0;
/// Found by its lengths alone, or confirmed where the print is an odd one: this many, and above each of them by this much.
const WELL_LIFTED: f64 = 4.0;
const ABOVE_ALL: f64 = 2.0;
/// Among all factors, one is found by its lengths alone only when they are this much likelier than by chance, in logarithm.
const FOUND: f64 = 10.0;
/// A factor whose numbers are this many times less plain than those of another is no rival of it: `ln 20`.
pub const LESS_PLAIN: f64 = 2.996;
/// A factor that a frame names is no rival of another one when it is this much less likely, in logarithm, with what is
/// known about prints.
const LESS_LIKELY: f64 = 4.0;
/// Another print that fills the page is a rival when its lengths are not this much less likely, in logarithm.
const VETO: f64 = 1.0;
/// A typed size says the factor when three errors of its line are no more than this part of it.
const KNOWN_WITHIN: f64 = 0.01;
/// Two factors in one of these ratios show numbers that are about as round: the double, the fivefold and what follows.
const RATIOS: [f64; 11] = [2.0, 2.5, 4.0, 5.0, 8.0, 10.0, 20.0, 25.0, 40.0, 50.0, 100.0];

struct Pin {
    k: f64,
    tol: f64,
    print: Option<f64>,
    paper: Option<&'static str>,
    by: By,
    kind: Print,
    stretch: f64,
    /// Only the frame says that the page is stretched: it is higher than the usual frame of its paper.
    stretched: bool,
}

impl Pin {
    /// How much less usual its print is than one as drawn, in logarithm. Chosen, not measured.
    fn prior(&self) -> f64 {
        let kind = match self.kind {
            Print::One => 0.0,
            Print::Fit => -1.0,
            Print::Step => -2.0,
            Print::Odd => -9.0,
        };
        if self.stretched { kind - 6.0 } else { kind }
    }

    /// What the lengths have to do for it. `alone`: the lengths alone find the same factor among all factors.
    fn confirmed(&self, seen: &Seen, alone: bool) -> bool {
        match self.kind {
            // A stretch that only the frame says is never sure: a frame with other margins looks the same.
            _ if self.stretched => false,
            // What a person typed needs no round lengths.
            _ if self.by == By::Known => true,
            // Also a page as it was drawn: the frame of a page that was printed otherwise can look like a usual one.
            Print::One | Print::Fit | Print::Step => seen.lift >= LIFTED,
            Print::Odd => alone,
        }
    }
}

fn pins(sheet: &Sheet, error: f64, base: f64) -> Vec<Pin> {
    match &sheet.known {
        Some(known) => vec![typed(known, error, base)],
        None => framed(sheet, error, base),
    }
}

/// The factor by a typed size. Its line is levelled like each other length: one that runs up is as long as the page shows it,
/// less the stretch. How much of that is in a line aslant is not known: `Doubt::KnownAslant`.
fn typed(known: &Known, error: f64, base: f64) -> Pin {
    let long = if known.way == Way::Up {
        known.long / base
    } else {
        known.long
    };
    Pin {
        k: long / (known.is * mm(known.unit)),
        tol: 1e-3 + 3.0 * error * std::f64::consts::SQRT_2 / known.long,
        print: None,
        paper: None,
        by: By::Known,
        kind: Print::One,
        stretch: base,
        stretched: false,
    }
}

/// The factor that the stated scale and the frame give, when a typed size gives another one: the most usual of its prints.
pub fn stated_otherwise(sheet: &Sheet, error: f64, base: f64) -> Option<f64> {
    let typed = typed(sheet.known.as_ref()?, error, base);
    let framed = framed(sheet, error, base);
    if framed
        .iter()
        .any(|pin| same(pin.k, typed.k, typed.tol + pin.tol))
    {
        return None;
    }
    let most_usual = framed
        .iter()
        .reduce(|a, b| if b.prior() > a.prior() { b } else { a });
    most_usual.map(|pin| pin.k)
}

fn framed(sheet: &Sheet, error: f64, base: f64) -> Vec<Pin> {
    let (Some(scale), Some(frame)) = (sheet.scale, sheet.frame) else {
        return Vec::new();
    };
    let tol = 2e-3 + 3.0 * error * std::f64::consts::SQRT_2 / frame[0].min(frame[1]);
    // The stretch that the lines say, and each one that makes the frame the usual one of a paper.
    let mut stretches = vec![base];
    if base == 1.0 {
        stretches.extend(frame_stretches(frame, tol, crate::stretch::LIMIT));
    }
    let mut all = Vec::new();
    for stretch in stretches {
        for f in from_frame(frame, sheet.paper, stretch, tol) {
            all.push(Pin {
                k: scale * f.print,
                tol,
                print: Some(f.print),
                paper: Some(f.paper),
                by: By::Frame,
                kind: if f.fills {
                    print_kind(f.print, tol)
                } else {
                    Print::Odd
                },
                stretch,
                stretched: stretch != base,
            });
        }
    }
    all
}

/// A factor with how plain its numbers are, and how far its lengths stand out from those at the factors beside it.
#[derive(Clone, Copy)]
pub struct Seen {
    pub peak: Peak,
    pub plain: f64,
    /// In standard deviations above their mean.
    lift: f64,
    /// Above the best of them, in logarithm.
    above: f64,
}

/// `tol`: how far the factor was free to move to where the lengths fit best. Those beside it get the same freedom.
fn seen(terms: &[Term], peak: Peak, tol: f64) -> Seen {
    let beside: Vec<f64> = (0..DECOYS)
        .map(|j| {
            let off = 0.03 + 0.4 * (j / 2) as f64 / (DECOYS / 2) as f64;
            let k = peak.k * if j % 2 == 0 { off.exp() } else { (-off).exp() };
            near(terms, k, tol, peak.grid, false).1
        })
        .collect();
    let mean = beside.iter().sum::<f64>() / beside.len() as f64;
    let spread =
        (beside.iter().map(|e| (e - mean).powi(2)).sum::<f64>() / beside.len() as f64).sqrt();
    let most = beside.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    Seen {
        peak,
        plain: plainness(terms, peak.k, peak.grid),
        lift: (peak.e - mean) / spread.max(0.5),
        above: peak.e - most,
    }
}

/// The lengths at a factor that a witness names: in the way of writing in which they are rounder, at the best factor
/// within its error.
fn at(terms: &[Term], pin: &Pin, named: Option<Unit>) -> Peak {
    let mut best = Peak {
        k: pin.k,
        grid: Grid::Mm,
        e: f64::NEG_INFINITY,
    };
    // A unit that the sheet names is the one in which the lengths have to be round: even mm are sixteenths of an inch
    // at another factor.
    for grid in GRIDS
        .into_iter()
        .filter(|g| named.is_none_or(|u| g.unit() == u))
    {
        let (k, e) = near(terms, pin.k, pin.tol, grid, pin.by == By::Known);
        if e > best.e {
            best = Peak { k, grid, e };
        }
    }
    best
}

/// The factor within `tol` of `k` at which the lengths fit best, and how well. `stiff`: `k` was measured on one line with
/// three errors of `tol`, and to leave it costs what that error says.
fn near(terms: &[Term], k: f64, tol: f64, grid: Grid, stiff: bool) -> (f64, f64) {
    let here = evidence(terms, k, grid);
    let moved = refine(terms, k, grid);
    let there = evidence(terms, moved, grid);
    let away = 3.0 * (moved / k - 1.0) / tol;
    let cost = if stiff { 0.5 * away * away } else { 0.0 };
    if same(moved, k, tol) && there - cost > here {
        (moved, there)
    } else {
        (k, here)
    }
}

fn related(a: f64, b: f64, tol: f64) -> bool {
    let ratio = if a > b { a / b } else { b / a };
    RATIOS.iter().any(|&r| same(ratio, r, tol))
}

/// `terms_at`: the lengths with a stretch taken out. `base`: the stretch that the lines say; `peaks` are found with it.
pub fn decide(
    terms_at: &dyn Fn(f64) -> Vec<Term>,
    base: f64,
    peaks: &[Peak],
    sheet: &Sheet,
    error: f64,
) -> Decided {
    let level = terms_at(base);
    let terms = &level[..];
    let tol = tolerance(terms);
    let stands = |s: &Seen| s.lift >= WELL_LIFTED && s.above >= ABOVE_ALL;
    let found: Vec<Seen> = peaks
        .iter()
        .filter(|p| p.e >= FOUND)
        .take(12)
        .map(|p| seen(terms, *p, tol))
        .filter(stands)
        .collect();
    let mut named: Vec<(Pin, Seen)> = Vec::new();
    for pin in pins(sheet, error, base) {
        let own = if pin.stretched {
            terms_at(pin.stretch)
        } else {
            level.clone()
        };
        let peak = at(&own, &pin, sheet.unit.or(sheet.known.map(|k| k.unit)));
        let free = pin.tol;
        named.push((pin, seen(&own, peak, free)));
    }
    let likely = |n: &(Pin, Seen)| n.1.peak.e + n.0.prior();
    named.sort_by(|a, b| likely(b).total_cmp(&likely(a)));
    let Some(first) = named.first() else {
        return alone(terms, &found, peaks, sheet, tol, base);
    };
    let (pin, top) = (&first.0, &first.1);
    let wide = tol.max(pin.tol);
    let rest = |but: f64| -> Vec<Peak> {
        let pinned = named.iter().map(|n| n.1.peak);
        pinned
            .chain(found.iter().map(|f| f.peak))
            .filter(|p| !same(p.k, but, wide))
            .collect()
    };
    let mut decided = Decided {
        taken: top.peak,
        others: rest(top.peak.k),
        doubts: Vec::new(),
        by: pin.by,
        print: pin.print,
        paper: pin.paper,
        round: top.lift >= LIFTED,
        stretch: pin.stretch,
    };
    if pin.by == By::Known && pin.tol > KNOWN_WITHIN {
        decided.doubts.push(Doubt::KnownTooShort);
    }
    if base != 1.0 && sheet.known.is_some_and(|known| known.way == Way::Free) {
        decided.doubts.push(Doubt::KnownAslant);
    }
    if !decided.round {
        // Lengths that are not round say nothing about where in its error the factor lies: it stays where the witness says.
        decided.taken.k = pin.k;
        decided.taken.e = evidence(terms, pin.k, top.peak.grid);
    }
    // Another paper whose frame it can be. At the double or the like its numbers only have to be about as plain, because
    // the likelihood cannot tell a double. Against a page as it was drawn, another usual print (to fit the page, from paper
    // to paper) is a rival unless its lengths are less likely, and an unusual one has to be about as likely with what is
    // known about prints. Any other page has less for it, so each paper whose lengths are about as likely is a rival.
    let as_drawn = pin.kind == Print::One && !pin.stretched;
    let rival = |other: &(Pin, Seen)| {
        if !other.0.stretched && related(other.1.peak.k, top.peak.k, wide) {
            other.1.plain > top.plain - LESS_PLAIN
        } else if !as_drawn {
            other.1.peak.e > top.peak.e - LESS_LIKELY
        } else if other.0.kind != Print::Odd && !other.0.stretched {
            other.1.peak.e > top.peak.e - VETO
        } else {
            // An unusual page is a rival only where the lengths stand out: lengths that are round nowhere say nothing.
            other.1.lift >= LIFTED && likely(other) > likely(first) - LESS_LIKELY
        }
    };
    if named[1..].iter().any(rival) {
        decided.doubts.push(Doubt::PaperNotClear);
    }
    // Lengths that are round in the other unit at another factor say nothing against the scale: an even number of mm is a
    // half tenth of an inch at 1.57 times the factor. That is the question of the unit.
    let unit = sheet.unit.unwrap_or(top.peak.grid.unit());
    let elsewhere = found.iter().filter(|f| {
        f.peak.grid.unit() == unit && (pin.stretched || !same(f.peak.k, top.peak.k, wide))
    });
    let against = if decided.round {
        // The lengths are round where the witness says, and at another factor much likelier, or at the double or the like
        // much plainer and as likely.
        let better = elsewhere.filter(|f| {
            if !pin.stretched && related(f.peak.k, top.peak.k, wide) {
                f.plain >= top.plain + LESS_PLAIN && f.peak.e >= top.peak.e
            } else {
                f.peak.e >= top.peak.e + LESS_LIKELY
            }
        });
        better.max_by(|a, b| a.peak.e.total_cmp(&b.peak.e))
    } else {
        elsewhere.max_by(|a, b| a.peak.e.total_cmp(&b.peak.e))
    };
    if let Some(better) = against {
        decided.doubts.push(Doubt::ScaleAgainstLines);
        if pin.by == By::Frame {
            decided.taken = better.peak;
            decided.others = rest(better.peak.k);
            decided.stretch = base;
        }
    } else if !pin.confirmed(top, found.iter().any(|f| same(f.peak.k, top.peak.k, wide))) {
        decided.doubts.push(Doubt::NotRound);
    }
    if !decided.doubts.is_empty() && pin.by == By::Frame {
        decided.by = By::Nothing;
    }
    decided
}
