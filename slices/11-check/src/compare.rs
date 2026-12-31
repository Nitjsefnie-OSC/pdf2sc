//! Compares a view of the part, drawn again, with the ink of the same view on the sheet. The view is laid where most of
//! its lines fit, at the scale that slice 8 settled. Then four questions, each asked of points along the lines: is each seen
//! line of the part thick ink, each thick line of the sheet a seen line of the part, each hidden line of the part ink, each
//! dashed line of the sheet a hidden line of the part.
//! Provenance: original code. The four questions and the way to ask them of points along a line are those of
//! plugin/src/build/look.rs. Not taken over: the scale that comes from the part itself, and laying a view middle on middle.

use crate::flat::{Path, Piece, dots};
use crate::geo::P2;
use crate::given::{Cut, Look};
use crate::ink::Ink;

/// What a line is that one side has and the other has not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    /// Thick ink of the sheet that the part does not have.
    SheetSeen,
    /// A seen line of the part that the sheet does not have.
    PartSeen,
    SheetHidden,
    PartHidden,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Odd {
    pub which: Which,
    pub round: bool,
    /// Where on the page, about.
    pub at: P2,
    /// How much of it differs, in points.
    pub long: f64,
    /// The body of the part that the line comes from, for a line of the part.
    pub of: Option<usize>,
}

/// How exactly lines are compared, in points of the page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fine {
    /// How far a line may lie from its place: 0.7 for a drawing from a CAD program, as look.rs has it; more for a scan.
    pub near: f64,
    /// By which share a round can be drawn too wide, beside what all lines are off by. 0 where circles are given as circles.
    pub round: f64,
}

impl Default for Fine {
    fn default() -> Self {
        Self {
            near: 0.7,
            round: 0.0,
        }
    }
}

/// Where the corner 0, 0 of a view lies on the page, and how many of its marks found one of the sheet there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Laid {
    pub at: P2,
    pub fit: usize,
    pub of: usize,
}

fn marks(paths: &[Path]) -> Vec<P2> {
    paths
        .iter()
        .flat_map(|p| match *p {
            Path::Line { a, b } => vec![a, b],
            Path::Arc { c, .. } => vec![c],
        })
        .collect()
}

/// The place where most fit: the densest heap of the ways from a mark of the part to a mark of the sheet, along one axis.
fn densest(mut ways: Vec<f64>, near: f64, wanted: f64) -> Option<f64> {
    ways.sort_by(f64::total_cmp);
    let mut best: Option<(usize, f64)> = None;
    let mut j = 0;
    for i in 0..ways.len() {
        while ways[j] < ways[i] - near {
            j += 1;
        }
        let (count, middle) = (
            i - j + 1,
            ways[j..=i].iter().sum::<f64>() / (i - j + 1) as f64,
        );
        // Of two heaps that are as large, the one nearer to where the box of the view says.
        let better = best.is_none_or(|(c, m)| {
            count > c || (count == c && (middle - wanted).abs() < (m - wanted).abs())
        });
        if better {
            best = Some((count, middle));
        }
    }
    best.map(|b| b.1)
}

/// Lays the seen lines of the part on the thick ink of the view. None: the part or the view has no line.
pub fn lay(pieces: &[Piece], ink: &Ink, look: &Look, fine: &Fine) -> Option<Laid> {
    let seen: Vec<Path> = pieces
        .iter()
        .filter(|p| p.seen)
        .flat_map(|p| look.paths([0.0, 0.0], &p.path))
        .collect();
    let (ours, theirs) = (marks(&seen), marks(&ink.thick));
    if ours.is_empty() || theirs.is_empty() {
        return None;
    }
    // Where the box of the part would lie in the box of the view: its left and its lower side.
    let left = seen
        .iter()
        .map(|p| reach(p).0)
        .fold(f64::INFINITY, f64::min);
    let low = seen
        .iter()
        .map(|p| reach(p).3)
        .fold(f64::NEG_INFINITY, f64::max);
    let ways = |k: usize| {
        ours.iter()
            .flat_map(|o| theirs.iter().map(move |t| t[k] - o[k]))
            .collect::<Vec<f64>>()
    };
    let at = [
        densest(ways(0), fine.near, look.area.left - left)?,
        densest(ways(1), fine.near, look.area.bottom - low)?,
    ];
    let fit = ours
        .iter()
        .filter(|o| {
            theirs.iter().any(|t| {
                (t[0] - o[0] - at[0]).abs() <= fine.near && (t[1] - o[1] - at[1]).abs() <= fine.near
            })
        })
        .count();
    Some(Laid {
        at,
        fit,
        of: ours.len(),
    })
}

/// (left, top, right, bottom) of a path.
fn reach(p: &Path) -> (f64, f64, f64, f64) {
    match *p {
        Path::Line { a, b } => (
            a[0].min(b[0]),
            a[1].min(b[1]),
            a[0].max(b[0]),
            a[1].max(b[1]),
        ),
        Path::Arc { c, r, .. } => (c[0] - r, c[1] - r, c[0] + r, c[1] + r),
    }
}

fn near_any(p: P2, paths: &[Path], near: f64) -> bool {
    paths.iter().any(|q| q.off(p) <= near)
}

/// What of `paths` is not in `others`: one finding for each path with a point that is not.
fn missing(
    paths: &[(Path, Option<usize>)],
    others: &[&[Path]],
    near: f64,
    which: Which,
    keep: impl Fn(P2) -> bool,
    out: &mut Vec<Odd>,
) {
    for (path, of) in paths {
        let all = dots(path, 1.5, near + 0.5);
        let off: Vec<P2> = all
            .iter()
            .copied()
            .filter(|p| keep(*p) && !others.iter().any(|o| near_any(*p, o, near)))
            .collect();
        if let Some(first) = off.first() {
            let long = path.long() * off.len() as f64 / all.len() as f64;
            out.push(Odd {
                which,
                round: path.is_round(),
                at: *first,
                long,
                of: *of,
            });
        }
    }
}

/// What a comparison could not ask, and why.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Unasked {
    /// The view draws no dashes, or it is a section: hidden lines were not compared.
    pub hidden: bool,
    /// The sheet has one width of line: "each thick line of the sheet is an edge" was not asked.
    pub sheet_seen: bool,
    /// How many of the lines that differ are dashes of a section that the part does not have, the last ones of the list: a
    /// mark and no question, because a section can also show with dashes what stands before its cut.
    pub dashes: usize,
}

/// The four questions for one view that is laid at `at`. `slight`: edges that the sheet may show or leave out.
pub fn compare(
    pieces: &[Piece],
    slight: &[Piece],
    ink: &Ink,
    look: &Look,
    at: P2,
    fine: &Fine,
    one_width: bool,
) -> (Vec<Odd>, Unasked) {
    let on_page = |seen: bool| -> Vec<(Path, Option<usize>)> {
        pieces
            .iter()
            .filter(|p| p.seen == seen)
            .flat_map(|p| {
                look.paths(at, &p.path)
                    .into_iter()
                    .map(|path| (path, Some(p.of)))
            })
            .collect()
    };
    let (seen, hidden) = (on_page(true), on_page(false));
    let may = |seen: bool| -> Vec<Path> {
        let some = slight.iter().filter(|p| p.seen || !seen);
        some.flat_map(|p| look.paths(at, &p.path)).collect()
    };
    let (may_seen, may_hidden) = (may(true), may(false));
    let just = |some: &[(Path, Option<usize>)]| some.iter().map(|s| s.0).collect::<Vec<Path>>();
    let (seen_paths, hidden_paths) = (just(&seen), just(&hidden));
    let of_sheet = |paths: &[Path]| paths.iter().map(|p| (*p, None)).collect::<Vec<_>>();
    let a = look.area;
    let in_box = |p: P2| {
        p[0] >= a.left - fine.near
            && p[0] <= a.right + fine.near
            && p[1] >= a.top - fine.near
            && p[1] <= a.bottom + fine.near
    };
    let mut out = Vec::new();
    let mut unasked = Unasked::default();
    missing(
        &seen,
        &[&ink.thick],
        fine.near,
        Which::PartSeen,
        |_| true,
        &mut out,
    );
    if one_width {
        unasked.sheet_seen = true;
    } else {
        missing(
            &of_sheet(&ink.thick),
            &[&seen_paths, &may_seen],
            fine.near,
            Which::SheetSeen,
            in_box,
            &mut out,
        );
    }
    if matches!(look.cut, Cut::Section { .. }) || ink.dashed.is_empty() {
        unasked.hidden = !hidden.is_empty() || !ink.dashed.is_empty();
        // A section may leave out what is hidden. What it draws with dashes, the part has to have.
        let before = out.len();
        missing(
            &of_sheet(&ink.dashed),
            &[&hidden_paths, &seen_paths, &may_hidden],
            fine.near,
            Which::SheetHidden,
            in_box,
            &mut out,
        );
        unasked.dashes = out.len() - before;
    } else {
        // A dot of the part may fall into the gap between two dashes.
        let reach = fine.near.max(ink.gap / 2.0 + 0.2);
        missing(
            &hidden,
            &[&ink.dashed, &ink.thick, &ink.thin],
            reach,
            Which::PartHidden,
            |_| true,
            &mut out,
        );
        missing(
            &of_sheet(&ink.dashed),
            &[&hidden_paths, &may_hidden],
            fine.near,
            Which::SheetHidden,
            in_box,
            &mut out,
        );
    }
    (out, unasked)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draw::Frame;
    use pdf2sc_sheet::Area;

    fn line(a: P2, b: P2, seen: bool) -> Piece {
        Piece {
            path: Path::Line { a, b },
            seen,
            of: 0,
        }
    }

    #[test]
    fn a_view_is_laid_where_most_lines_fit_and_the_line_that_differs_is_named() {
        // A box of 30 by 10 units at 2 points for one, its lower left corner at (100, 200) on the page.
        let look = Look {
            area: Area::of([100.0, 180.0, 160.0, 200.0]),
            frame: Frame::FRONT,
            scale: 2.0,
            cut: Cut::Plain,
        };
        let mut pieces = vec![
            line([0.0, 0.0], [30.0, 0.0], true),
            line([30.0, 0.0], [30.0, 10.0], true),
            line([30.0, 10.0], [0.0, 10.0], true),
            line([0.0, 10.0], [0.0, 0.0], true),
        ];
        let on = |p: &Piece| look.paths([100.0, 200.0], &p.path)[0];
        let mut ink = Ink {
            thick: pieces.iter().map(on).collect(),
            ..Ink::default()
        };
        let laid = lay(&pieces, &ink, &look, &Fine::default()).unwrap();
        assert!(
            (laid.at[0] - 100.0).abs() < 1e-9
                && (laid.at[1] - 200.0).abs() < 1e-9
                && laid.fit == laid.of
        );
        assert!(
            compare(&pieces, &[], &ink, &look, laid.at, &Fine::default(), false)
                .0
                .is_empty()
        );
        // The sheet gets a line that the part does not have: the view stays where it was, and that line is named.
        ink.thick.push(Path::Line {
            a: [120.0, 180.0],
            b: [120.0, 200.0],
        });
        let laid = lay(&pieces, &ink, &look, &Fine::default()).unwrap();
        let (odd, _) = compare(&pieces, &[], &ink, &look, laid.at, &Fine::default(), false);
        assert_eq!(odd.len(), 1);
        assert_eq!((odd[0].which, odd[0].round), (Which::SheetSeen, false));
        // And the part gets a hidden line that the sheet, which draws dashes, does not have.
        ink.thick.pop();
        ink.dashed.push(Path::Line {
            a: [100.0, 190.0],
            b: [130.0, 190.0],
        });
        pieces.push(line([0.0, 5.0], [15.0, 5.0], false));
        pieces.push(line([20.0, 0.0], [20.0, 10.0], false));
        let (odd, unasked) = compare(&pieces, &[], &ink, &look, laid.at, &Fine::default(), false);
        assert_eq!(
            odd.iter().map(|o| o.which).collect::<Vec<_>>(),
            [Which::PartHidden]
        );
        assert!(!unasked.hidden);
    }
}
