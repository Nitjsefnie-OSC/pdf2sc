//! Is a view drawn to scale? Only then a length can be measured from its lines (#201). Each size that the drawing gives is
//! compared with the lines of each view that has both of its ends, along the way that it runs; a round counts for both ways.
//! Provenance: original code; plane geometry. The limit is explained in docs/decisions/201-assumed.md.

use super::Given;
use super::page::{View, near};
use super::unplaced::{is_round, own};
use crate::file::Kind;

/// Points of the paper: how far a length on the paper may be from what its number says. A length that is measured can be off by
/// as much, because its ends are drawn no better.
pub const LIMIT: f64 = 0.2;
/// Points: the end of a size stands at a line of the view, as in `Solver::view_of`.
const AT: f64 = 0.4;

/// What the sizes of a view say about its scale.
#[derive(Clone, Debug, PartialEq)]
pub enum Scale {
    Sure(Sure),
    /// The sizes say so, or there is something else against it, in words for behind "But".
    Wrong(String),
    /// Too little to compare with, in the same way.
    Unknown(String),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sure {
    /// How many mm of the part a point of the page is.
    by: f64,
    /// Points: the longest size that says so.
    longest: f64,
    /// Whether a size runs along the paper's x, and its y.
    along: [bool; 2],
}

impl Sure {
    /// So many points in mm, and by how much that can be off.
    pub fn measure(&self, points: f64) -> [f64; 2] {
        [
            points * self.by,
            LIMIT * self.by * (1.0 + points / self.longest),
        ]
    }

    /// Whether a size of this view runs the same way. `None`: a round, which needs both.
    pub fn runs(&self, k: Option<usize>) -> bool {
        k.map_or(self.along == [true; 2], |k| self.along[k])
    }
}

/// A size against the lines of a view.
struct Compared<'a> {
    given: &'a Given,
    /// Points from one end to the other; for a radius from the middle to the edge.
    points: f64,
    mm: f64,
    along: [bool; 2],
    /// From where to where, so that one length that stands there twice counts once.
    ends: [f64; 2],
}

/// Where a line, a middle or the edge of a round of this view stands, nearest to this place along the paper's k.
fn line_at(v: &View, k: usize, at: f64) -> Option<f64> {
    let straight = v.lines.iter().chain(&v.dashed);
    let ends = straight.flat_map(|(a, b)| [a[k], b[k]]);
    let middles = v.middles.iter().filter(|(a, b)| near(a[k], b[k], 0.05));
    let rounds = v.arcs.iter().flat_map(|c| {
        let outermost = c.extremes();
        std::iter::once(c.centre[k]).chain(outermost.into_iter().map(move |p| p[k]))
    });
    let all = ends.chain(middles.map(|l| l.0[k])).chain(rounds);
    let far = |p: &f64| (p - at).abs();
    all.min_by(|a, b| far(a).total_cmp(&far(b)))
        .filter(|p| far(p) < AT)
}

fn compared<'a>(v: &View, given: &'a Given) -> Option<Compared<'a>> {
    if given.value <= 0.0 {
        return None;
    }
    if is_round(given) {
        let arc = own(v, given)?;
        let by = if given.kind == Kind::Diameter {
            2.0
        } else {
            1.0
        };
        return Some(Compared {
            given,
            points: by * arc.radius,
            mm: given.value,
            along: [true; 2],
            ends: arc.centre,
        });
    }
    let (Kind::Length, &[p, q]) = (given.kind, given.points.as_slice()) else {
        return None;
    };
    let k = usize::from(!near(p[1], q[1], 0.3));
    let ends = [line_at(v, k, p[k])?, line_at(v, k, q[k])?];
    let points = (ends[1] - ends[0]).abs();
    (points > LIMIT).then_some(Compared {
        given,
        points,
        mm: given.value,
        along: [k == 0, k == 1],
        ends: [ends[0].min(ends[1]), ends[0].max(ends[1])],
    })
}

/// `sizes`: all that the drawing gives, also those for reference. What was measured before is no witness.
pub fn scale_of(v: &View, sizes: &[&Given]) -> Scale {
    let all: Vec<Compared> = sizes
        .iter()
        .filter(|s| !s.measured)
        .filter_map(|s| compared(v, s))
        .collect();
    // A number with a second reading may have been read by the length of its line: it cannot prove that line.
    let witnesses = || all.iter().filter(|c| c.given.one_reading);
    let no_size = || Scale::Unknown(format!("no size at {} says its scale", v.called()));
    let longer = |a: &&Compared, b: &&Compared| a.points.total_cmp(&b.points);
    let Some(first) = witnesses().max_by(longer).or(all.iter().max_by(longer)) else {
        return no_size();
    };
    let by = first.mm / first.points;
    for c in &all {
        let slip = LIMIT * (1.0 + c.points / first.points);
        if !near(c.points * by, c.mm, slip * by) {
            let why = format!(
                "{} and {} are not drawn in one scale in {}",
                first.given.name(),
                c.given.name(),
                v.called()
            );
            return Scale::Wrong(why);
        }
    }
    if witnesses().next().is_none() {
        return no_size();
    }
    let same = |c: &Compared| {
        let ends = (0..2).all(|i| near(c.ends[i], first.ends[i], 1.0));
        ends && c.along == first.along && near(c.points, first.points, 1.0)
    };
    if witnesses().all(same) {
        let why = format!(
            "only {} says the scale of {}",
            first.given.name(),
            v.called()
        );
        return Scale::Unknown(why);
    }
    Scale::Sure(Sure {
        by,
        longest: first.points,
        along: [0, 1].map(|k| witnesses().any(|c| c.along[k])),
    })
}

/// What a sheet says when nobody may measure on it, in capital letters and in the languages of the sheets that were seen.
const NOT_TO_SCALE: [&str; 19] = [
    "NOT TO SCALE",
    "NOT SCALE",
    "NOT BE SCALED",
    "N'T SCALE",
    "NOT DRAWN TO SCALE",
    "OUT OF SCALE",
    "NOT MEASURE",
    "NO SCALE",
    "SCALE NONE",
    "SCALE: NONE",
    "NICHT MASSST",
    "UNMASSST",
    "OHNE MASSSTAB",
    "PAS \u{c0} L'\u{c9}CHELLE",
    "SANS \u{c9}CHELLE",
    "SIN ESCALA",
    "FUORI SCALA",
    "\u{4e0d}\u{53ef}\u{6309}",         // may not be ... by
    "\u{4e0d}\u{6309}\u{6bd4}\u{4f8b}", // not by the scale
];

/// Whether this text says that the drawing is not to scale, or that nobody shall measure on it.
pub fn is_against(text: &str) -> bool {
    let text = text.replace('\u{2019}', "'").to_uppercase();
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let short = |w: &str| w.replace('.', "") == "NTS";
    NOT_TO_SCALE.iter().any(|t| text.contains(t))
        || text
            .split(|c: char| c.is_whitespace() || "(),;:".contains(c))
            .any(short)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn length(size: usize, value: f64, points: [[f64; 2]; 2]) -> Given {
        Given {
            value,
            points: points.to_vec(),
            ..Given::new(size, Kind::Length)
        }
    }

    /// 100 by 50 points, with a line at 40 from the left.
    fn view() -> View {
        let corners = [[0.0, 0.0], [100.0, 0.0], [100.0, 50.0], [0.0, 50.0]];
        let mut lines: Vec<_> = (0..4).map(|i| (corners[i], corners[(i + 1) % 4])).collect();
        lines.push(([40.0, 0.0], [40.0, 50.0]));
        View::new(lines, &[])
    }

    fn scale(sizes: &[Given]) -> Scale {
        scale_of(&view(), &sizes.iter().collect::<Vec<_>>())
    }

    fn wide(value: f64) -> Given {
        length(0, value, [[0.0, -9.0], [100.0, -9.0]])
    }

    fn part(value: f64) -> Given {
        length(1, value, [[0.0, -5.0], [40.0, -5.0]])
    }

    fn high(value: f64) -> Given {
        length(2, value, [[-9.0, 0.0], [-9.0, 50.0]])
    }

    #[test]
    fn sizes_that_agree_say_the_scale_along_the_ways_that_they_run() {
        let Scale::Sure(s) = scale(&[wide(200.0), part(80.0)]) else {
            panic!("two agree");
        };
        assert!(s.runs(Some(0)) && !s.runs(Some(1)) && !s.runs(None));
        assert_eq!(s.measure(25.0)[0], 50.0);
        let Scale::Sure(s) = scale(&[wide(200.0), high(100.0)]) else {
            panic!("two agree");
        };
        assert!(s.runs(None));
    }

    #[test]
    fn one_size_alone_proves_nothing_also_when_it_stands_there_twice() {
        let is_unknown = |sizes: &[Given]| matches!(scale(sizes), Scale::Unknown(_));
        assert!(is_unknown(&[]));
        assert!(is_unknown(&[wide(200.0)]));
        assert!(is_unknown(&[wide(200.0), wide(200.0)]));
    }

    #[test]
    fn a_size_that_does_not_fit_its_lines_says_that_the_scale_is_wrong() {
        let is_wrong = |sizes: &[Given]| matches!(scale(sizes), Scale::Wrong(_));
        assert!(is_wrong(&[wide(200.0), part(81.0)]));
        // Stretched: 100 points are 200 mm one way, and 50 points are 104 mm the other way.
        assert!(is_wrong(&[wide(200.0), high(104.0)]));
        // 0.2 points of the paper are 0.4 mm of this part, and a little more for the long one.
        assert!(!is_wrong(&[wide(200.0), part(80.4)]));
        assert!(is_wrong(&[wide(200.0), part(80.7)]));
    }

    #[test]
    fn what_was_measured_or_can_be_read_in_two_ways_is_no_witness() {
        let is_unknown = |sizes: &[Given]| matches!(scale(sizes), Scale::Unknown(_));
        let mut other = part(80.0);
        other.one_reading = false;
        assert!(is_unknown(&[wide(200.0), other.clone()]));
        // But when it does not fit, that counts.
        other.value = 90.0;
        assert!(matches!(
            scale(&[wide(200.0), other.clone()]),
            Scale::Wrong(_)
        ));
        let mut both = wide(200.0);
        both.one_reading = false;
        assert!(matches!(scale(&[both, other]), Scale::Wrong(_)));
        let mut own = part(80.0);
        own.measured = true;
        assert!(is_unknown(&[wide(200.0), own]));
    }

    #[test]
    fn a_text_can_forbid_to_measure() {
        for text in [
            "DO NOT SCALE DRAWING",
            "Do not scale",
            "DON\u{2019}T SCALE",
            "NOT TO SCALE",
            "DETAIL B (N.T.S.)",
            "SCALE: NTS",
            "Scale:  none",
            "nicht ma\u{df}st\u{e4}blich",
        ] {
            assert!(is_against(text), "{text}");
        }
        for text in ["SCALE 1:2", "1:1", "VENTS", "FULL SCALE", "PARTS", "THRU"] {
            assert!(!is_against(text), "{text}");
        }
    }
}
