//! Do the sizes of a view agree with its lines? Only then something that looks even or equal there can be taken as such (#201).
//! Each size that the drawing gives is compared with the lines of each view that has both of its ends.
//! Provenance: original code; plane geometry. The limit is explained in docs/decisions/201-assumed.md.

use super::Given;
use super::page::{View, near};
use super::unplaced::{is_round, own};
use crate::file::Kind;

/// Points of the paper: how far a length on the paper may be from what its number says.
const LIMIT: f64 = 0.2;
/// Points: the end of a size stands at a line of the view, as in `Solver::view_of`.
const AT: f64 = 0.4;

/// A size against the lines of a view.
struct Compared<'a> {
    given: &'a Given,
    /// Points from one end to the other; for a radius from the middle to the edge.
    points: f64,
    mm: f64,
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
    })
}

/// What disagrees in this view, in words for behind "because". `sizes`: all that the drawing gives, also those for reference.
pub fn not_in_scale(v: &View, sizes: &[&Given]) -> Option<String> {
    let all: Vec<Compared> = sizes.iter().filter_map(|s| compared(v, s)).collect();
    // A number with a second reading may have been read by the length of its line: the others are not judged by it.
    let witnesses = all.iter().filter(|c| c.given.one_reading);
    let first = witnesses.max_by(|a, b| a.points.total_cmp(&b.points))?;
    let by = first.mm / first.points;
    let differs = |c: &&Compared| {
        let slip = LIMIT * (1.0 + c.points / first.points);
        !near(c.points * by, c.mm, slip * by)
    };
    let other = all.iter().find(differs)?;
    Some(format!(
        "{} and {} are not drawn in one scale in {}",
        first.given.name(),
        other.given.name(),
        v.called()
    ))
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

    fn is_wrong(sizes: &[Given]) -> bool {
        not_in_scale(&view(), &sizes.iter().collect::<Vec<_>>()).is_some()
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
    fn a_size_that_does_not_fit_its_lines_says_that_the_scale_is_wrong() {
        assert!(is_wrong(&[wide(200.0), part(81.0)]));
        // Stretched: 100 points are 200 mm one way, and 50 points are 104 mm the other way.
        assert!(is_wrong(&[wide(200.0), high(104.0)]));
        // 0.2 points of the paper are 0.4 mm of this part, and a little more for the long one.
        assert!(!is_wrong(&[wide(200.0), part(80.4)]));
        assert!(is_wrong(&[wide(200.0), part(80.7)]));
        assert!(!is_wrong(&[]) && !is_wrong(&[wide(200.0)]));
    }

    #[test]
    fn a_number_with_two_readings_is_no_measure_for_the_others() {
        let mut other = wide(150.0);
        other.one_reading = false;
        assert!(!is_wrong(&[other.clone()]));
        // But when it does not fit, that counts.
        assert!(is_wrong(&[other, part(80.0)]));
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
