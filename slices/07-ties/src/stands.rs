//! The first witness of a tie: the number stands at the place, as a person would write it there. On, over or under the
//! dimension line between its tips; behind an arrow that comes from outside; or at the free end of a line that leads to the
//! place.
//! Provenance: original code. The positions are those that every drawing shows.

use crate::drawn::Number;
use crate::geometry::{cross, distance, dot, from_area, middle_of, minus, unit};
use crate::places::{Place, Way};

/// How far behind an arrow from outside the words may begin, in points.
const TAIL: f64 = 32.0;

/// One place where a number can stand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stand {
    pub place: usize,
    /// From just above 0, where it only is near, to 1.
    pub stands: f64,
    /// The words run along the line, or are level.
    pub lies: bool,
    /// Of words at a line that leads to the place: the line ends at the height of a row of the note, or under it. False:
    /// the words that stood at its end may be lost.
    pub level: bool,
}

pub fn is_level(n: &Number) -> bool {
    n.turn.to_radians().sin().abs() < 0.05
}

/// How well the number stands at a place between two tips. None: not at all.
fn at_line(n: &Number, place: &Place) -> Option<Stand> {
    let [a, b] = place.tips;
    let (u, far) = (unit(minus(b, a))?, distance(a, b));
    let (em, long) = n.high_and_long();
    let (w, c) = (n.along(), middle_of(&n.area));
    let (t, h) = (dot(minus(c, a), u), cross(minus(c, a), u).abs());
    // How far the words reach across the line and along it.
    let across = long * cross(w, u).abs() + em * dot(w, u).abs();
    let along = long * dot(w, u).abs() + em * cross(w, u).abs();
    let room = across / 2.0 + 1.1 * em;
    if h > room {
        return None;
    }
    let near = 1.0 - 0.4 * h / room;
    let tail = along / 2.0 + TAIL.max(3.5 * em);
    let stands = if (-0.5..=far + 0.5).contains(&t) {
        near
    } else if t > -tail && t < far + tail {
        near * if place.way == Way::Outside { 0.75 } else { 0.5 }
    } else {
        return None;
    };
    Some(Stand {
        place: 0,
        stands,
        lies: is_level(n) || cross(w, u).abs() < 0.26,
        level: true,
    })
}

/// How well the number stands at the free end of a line that leads to the place.
fn at_arm(n: &Number, place: &Place) -> Option<Stand> {
    let (em, _) = n.high_and_long();
    let near = |arm: &&[f64; 2]| from_area(**arm, &n.area);
    let arm = place
        .arms
        .iter()
        .min_by(|a, b| near(a).total_cmp(&near(b)))?;
    let far = from_area(*arm, &n.area);
    (far <= 1.5 * em).then(|| Stand {
        place: 0,
        stands: (1.0 - 0.3 * far / (1.5 * em)) * if place.way == Way::Leader { 1.0 } else { 0.85 },
        lies: is_level(n),
        level: !is_level(n)
            || (n.area.top - 0.25 * em..=n.area.bottom + 0.6 * em).contains(&arm[1]),
    })
}

/// Where this number stands by itself, the best place first.
fn alone(n: &Number, places: &[Place]) -> Vec<Stand> {
    let mut out = Vec::new();
    for (i, place) in places.iter().enumerate() {
        let by_line = (place.way != Way::Leader)
            .then(|| at_line(n, place))
            .flatten();
        let best = match (by_line, at_arm(n, place)) {
            (Some(x), Some(y)) => Some(if x.stands >= y.stands { x } else { y }),
            (x, y) => x.or(y),
        };
        out.extend(best.map(|s| Stand { place: i, ..s }));
    }
    out.sort_by(|a, b| b.stands.total_cmp(&a.stands).then(a.place.cmp(&b.place)));
    out
}

/// For each number the places where it stands by itself, the best first.
pub fn own(numbers: &[&Number], places: &[Place]) -> Vec<Vec<Stand>> {
    numbers.iter().map(|n| alone(n, places)).collect()
}

/// For each number the places where it can stand, the best first: by itself, and at the leader of its note.
pub fn stands(own: &[Vec<Stand>], places: &[Place], notes: &[usize]) -> Vec<Vec<Stand>> {
    let mut out = own.to_vec();
    for (n, mine) in out.iter_mut().enumerate() {
        for (m, theirs) in own.iter().enumerate() {
            if m == n || notes[m] != notes[n] {
                continue;
            }
            for s in theirs.iter().filter(|s| places[s.place].way == Way::Leader) {
                match mine.iter_mut().find(|o| o.place == s.place) {
                    Some(o) => {
                        o.stands = o.stands.max(0.9 * s.stands);
                        o.level |= s.level;
                    }
                    None => mine.push(Stand {
                        stands: 0.9 * s.stands,
                        ..*s
                    }),
                }
            }
        }
        mine.sort_by(|a, b| b.stands.total_cmp(&a.stands).then(a.place.cmp(&b.place)));
        mine.truncate(24);
    }
    out
}
