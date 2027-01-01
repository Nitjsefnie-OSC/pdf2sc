//! What the sizes say about a ring that is drawn a little flatter than round (#598, flat_rounds.rs). A Ø or R at it that fits both its
//! ways by the scale says that it is a circle, and nothing is marked. Two different sizes at it say that it is none. Else it is a circle
//! with a mark: at its size, or for the whole sheet when it has none.
//! Provenance: original code.

use super::ground::{Ground, Round};
use super::scale::is_off;
use super::{Doubt, Kind, Size, Sizes, Unit};
use crate::shapes::{Flat, Point, distance};
use crate::{Page, Refusal};
use std::fmt;

/// Points: so near to a ring is what stands at it.
const AT: f64 = 0.5;
/// Two sizes of one ring differ by less than this share. What differs by more is a size of something else.
const NEAR: f64 = 0.06;

/// A ring that is taken as a circle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlatRound {
    pub centre: Point,
    /// As wide as it is drawn, in points.
    pub long: f64,
    pub percent: u32,
    pub is_narrow: bool,
}

impl FlatRound {
    fn of(round: &Round, flat: &Flat) -> Self {
        Self {
            centre: round.centre,
            long: flat.long,
            percent: flat.percent(),
            is_narrow: flat.is_narrow(),
        }
    }
}

/// `2 % flatter than round`.
impl fmt::Display for FlatRound {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let how = if self.is_narrow {
            "narrower"
        } else {
            "flatter"
        };
        write!(f, "{} % {how} than round", self.percent)
    }
}

/// What came out for the rings of a page.
#[derive(Default)]
pub struct Judged {
    /// The circles that no size stands at.
    pub unsaid: Vec<FlatRound>,
    /// The middles of those that are no circles.
    pub ovals: Vec<Point>,
}

impl Judged {
    /// The circles without a size but for those in a sign of the sheet, such as that of the projection.
    pub fn seen_on(&self, signs: &[[Point; 4]], projections: &[Point]) -> Vec<FlatRound> {
        let is_in = |c: Point, sign: &[Point; 4]| {
            let ends = |k: usize| {
                let all = sign.iter().map(move |p| p[k]);
                all.clone().fold(f64::MAX, f64::min)..=all.fold(f64::MIN, f64::max)
            };
            [0, 1].iter().all(|k| ends(*k).contains(&c[*k]))
        };
        let is_sign = |f: &&FlatRound| {
            !signs.iter().any(|s| is_in(f.centre, s))
                && !projections
                    .iter()
                    .any(|p| distance(*p, f.centre) < 2.0 * f.long)
        };
        self.unsaid.iter().filter(is_sign).copied().collect()
    }
}

/// Does this size stand at the ring: on its circle, among those that it counts, or across it from side to side?
fn is_at(s: &Size, round: &Round, flat: &Flat) -> bool {
    let on = |p: &Point| (distance(*p, round.centre) - round.radius).abs() < AT;
    match (s.kind, s.points.as_slice()) {
        (Kind::Diameter | Kind::Radius, points) => {
            !points.is_empty() && points.iter().all(on)
                || s.alike.iter().any(|p| distance(*p, round.centre) < AT)
        }
        (Kind::Length, &[a, b]) => {
            // Its line lies beside the ring, in line with the middle one way.
            let middle = [0, 1].map(|k| (a[k] + b[k]) / 2.0 - round.centre[k]);
            let [dx, dy] = [0, 1].map(|k| (b[k] - a[k]).abs());
            let along = usize::from(dy > dx);
            let long = distance(a, b);
            dx.min(dy) < AT
                && middle[along].abs() < AT
                && middle[1 - along].abs() < 3.0 * flat.long
                && (flat.short - AT..flat.long + AT).contains(&long)
        }
        _ => false,
    }
}

/// How far across the ring is by this size.
fn across(s: &Size) -> Option<f64> {
    let by = if s.kind == Kind::Radius { 2.0 } else { 1.0 };
    s.value.map(|v| by * v)
}

/// Does it say by its sign and its number that the ring is round?
fn confirms(s: &Size, flat: &Flat, per_point: Option<f64>) -> bool {
    let is_round = matches!(s.kind, Kind::Diameter | Kind::Radius);
    let by = if s.kind == Kind::Radius { 2.0 } else { 1.0 };
    let fits = |value: f64, per_point: f64| {
        let both = [flat.long, flat.short];
        both.iter().all(|long| !is_off(value, long / by, per_point))
    };
    let own = s.value.zip(per_point).is_some_and(|(v, p)| fits(v, p));
    is_round && own && !s.doubts.contains(&Doubt::NoSign)
}

fn differ(all: &[f64]) -> bool {
    all.iter().enumerate().any(|(i, a)| {
        all[..i].iter().any(|b| {
            let apart = (a - b).abs() / a.max(*b);
            apart > 1e-6 && apart < NEAR
        })
    })
}

/// Looks at each such ring, and marks the sizes at it that do not confirm it. It comes before the sizes are put in order.
pub fn judge(sizes: &mut [Size], ground: &Ground, per_point: Option<f64>) -> Judged {
    let mut out = Judged::default();
    for round in &ground.arcs {
        let Some(flat) = &round.flat else { continue };
        let its = |s: &&mut Size| is_at(s, round, flat);
        let at: Vec<&Size> = sizes.iter().filter(|s| is_at(s, round, flat)).collect();
        let values: Vec<f64> = at.iter().filter_map(|s| across(s)).collect();
        let is_oval = differ(&values);
        if is_oval {
            out.ovals.push(round.centre);
        } else if at.iter().any(|s| confirms(s, flat, per_point)) {
            continue;
        }
        let drawn = FlatRound::of(round, flat);
        if at.is_empty() {
            out.unsaid.push(drawn);
        }
        for s in sizes.iter_mut().filter(its) {
            // Of several holes with one size the flattest one is named.
            let before = s.doubts.iter_mut().find_map(|d| match d {
                Doubt::DrawnFlat(of) => Some(of),
                _ => None,
            });
            match before {
                Some(of) if of.percent >= drawn.percent => {}
                Some(of) => *of = drawn,
                None => s.doubts.push(Doubt::DrawnFlat(drawn)),
            }
        }
    }
    out
}

impl Sizes {
    /// What a person is told of the rings without a size that were taken as circles.
    pub fn flat_said(&self) -> Option<String> {
        let most = self.flat.iter().max_by_key(|f| f.percent)?;
        Some(match self.flat.len() {
            1 => format!("1 round is drawn {most}, and no size says that it is a circle"),
            n => format!(
                "{n} rounds are not drawn quite round, one of them {most}, and no size says that they are circles"
            ),
        })
    }
}

impl Page {
    /// The sizes of the page as `sizes_in` gives them. A ring at which two different sizes stand is no circle: it becomes its strokes
    /// again, and then the page is read once more.
    pub fn sizes_settled(&mut self, unit: Option<Unit>) -> Result<Sizes, Refusal> {
        let all = self.sizes_in(unit)?;
        if all.ovals.is_empty() {
            return Ok(all);
        }
        let is_one = |c: Point| all.ovals.iter().any(|o| distance(*o, c) < 1e-6);
        let which: Vec<bool> = self.arcs.iter().map(|(a, _)| is_one(a.centre)).collect();
        self.as_strokes(&which);
        self.sizes_in(unit)
    }
}
