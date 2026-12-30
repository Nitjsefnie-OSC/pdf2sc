//! The paper as a witness: which print factors a frame allows, and what kind of print a factor is.
//! Provenance: original code. The sizes of the sheets are the published ones of the A, ANSI and ARCH rows, in mm. The margins
//! of a frame are proposed here and come from no standard: they are the ones that the made-up sheets of this trial draw.

/// A sheet as it stands upright: wide, high.
#[derive(Clone, Copy, Debug)]
pub struct Paper {
    pub name: &'static str,
    pub wide: f64,
    pub high: f64,
    inch: bool,
}

const fn paper(name: &'static str, wide: f64, high: f64, inch: bool) -> Paper {
    Paper {
        name,
        wide,
        high,
        inch,
    }
}

pub const PAPERS: [Paper; 14] = [
    paper("A4", 210.0, 297.0, false),
    paper("A3", 297.0, 420.0, false),
    paper("A2", 420.0, 594.0, false),
    paper("A1", 594.0, 841.0, false),
    paper("A0", 841.0, 1189.0, false),
    paper("Letter", 215.9, 279.4, true),
    paper("Tabloid", 279.4, 431.8, true),
    paper("ANSI C", 431.8, 558.8, true),
    paper("ANSI D", 558.8, 863.6, true),
    paper("ANSI E", 863.6, 1117.6, true),
    paper("ARCH A", 228.6, 304.8, true),
    paper("ARCH B", 304.8, 457.2, true),
    paper("ARCH C", 457.2, 609.6, true),
    paper("ARCH D", 609.6, 914.4, true),
];

/// What a frame leaves free at the left, top, right and bottom of its paper, in mm.
const MARGINS_MM: [[f64; 4]; 3] = [[10.0; 4], [20.0, 10.0, 10.0, 10.0], [5.0; 4]];
const MARGINS_INCH: [[f64; 4]; 2] = [[12.7; 4], [6.35; 4]];

/// A print that fits the page fills this much of it, one way or the other.
const FILLS: f64 = 0.88;

/// A print factor that a frame allows: the frame is that of this paper, printed so.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FromFrame {
    pub print: f64,
    pub paper: &'static str,
    /// The paper, printed so, is about as wide or as high as the page: a print as drawn, or one made to fit the page. A
    /// small copy in the middle of a large page is neither.
    pub fills: bool,
}

/// Each paper whose usual frame is as wide and as high as this one at one factor, and fits the page at it. `stretch`: how
/// much longer the page shows a length that runs up than one that runs across.
pub fn from_frame(
    frame: [f64; 2],
    page: Option<[f64; 2]>,
    stretch: f64,
    tol: f64,
) -> Vec<FromFrame> {
    let mut all: Vec<FromFrame> = Vec::new();
    for p in PAPERS {
        let margins: &[[f64; 4]] = if p.inch { &MARGINS_INCH } else { &MARGINS_MM };
        for [wide, high] in [[p.wide, p.high], [p.high, p.wide]] {
            for m in margins {
                let across = frame[0] / (wide - m[0] - m[2]);
                let up = frame[1] / (high - m[1] - m[3]) / stretch;
                if (up / across - 1.0).abs() > tol {
                    continue;
                }
                let print = (across + up) / 2.0;
                let fits = page.is_none_or(|[w, h]| {
                    wide * print <= w * 1.01 && high * print * stretch <= h * 1.01
                });
                let fills = page.is_none_or(|[w, h]| {
                    wide * print >= w * FILLS || high * print * stretch >= h * FILLS
                });
                if fits && !all.iter().any(|f| (f.print / print - 1.0).abs() <= tol) {
                    all.push(FromFrame {
                        print,
                        paper: p.name,
                        fills,
                    });
                }
            }
        }
    }
    all
}

/// How much longer than wide the frame is, against the usual frame of each paper: each can be the stretch of a scanner.
/// From `least` to `most` away from none.
pub fn frame_stretches(frame: [f64; 2], least: f64, most: f64) -> Vec<f64> {
    let mut all: Vec<f64> = Vec::new();
    for p in PAPERS {
        let margins: &[[f64; 4]] = if p.inch { &MARGINS_INCH } else { &MARGINS_MM };
        for [wide, high] in [[p.wide, p.high], [p.high, p.wide]] {
            for m in margins {
                let ratio = (frame[1] / (high - m[1] - m[3])) / (frame[0] / (wide - m[0] - m[2]));
                let off = (ratio - 1.0).abs();
                if least < off
                    && off <= most
                    && !all.iter().any(|r| (r / ratio - 1.0).abs() <= least)
                {
                    all.push(ratio);
                }
            }
        }
    }
    all
}

/// What kind of print a factor is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Print {
    /// As it was drawn.
    One,
    /// From one usual paper to another, such as A3 on A4.
    Step,
    /// Made a little smaller or larger to fit the page: 0.90 to 1.10.
    Fit,
    /// None of these.
    Odd,
}

pub const FIT: [f64; 2] = [0.90, 1.10];

pub fn print_kind(print: f64, tol: f64) -> Print {
    let near = |x: f64| (print / x - 1.0).abs() <= tol;
    if near(1.0) {
        Print::One
    } else if steps().iter().any(|&s| near(s)) {
        Print::Step
    } else if (FIT[0]..=FIT[1]).contains(&print) {
        Print::Fit
    } else {
        Print::Odd
    }
}

/// The factors from one usual paper to its partner, so that all of it is on the page or so that it fills the page: the next
/// A size and the one after it, Tabloid and Letter, A4 and Letter, each both ways.
pub fn steps() -> Vec<f64> {
    const PAIRS: [(usize, usize); 6] = [(1, 0), (2, 1), (2, 0), (3, 1), (6, 5), (0, 5)];
    let mut all = Vec::new();
    for (from, to) in PAIRS {
        let (a, b) = (PAPERS[from], PAPERS[to]);
        let (wide, high) = (b.wide / a.wide, b.high / a.high);
        for s in [
            wide.min(high),
            wide.max(high),
            1.0 / wide.min(high),
            1.0 / wide.max(high),
        ] {
            if (s - 1.0).abs() > 0.035 && !all.iter().any(|x: &f64| (x / s - 1.0).abs() < 1e-3) {
                all.push(s);
            }
        }
    }
    all
}
