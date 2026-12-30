//! The numbers of a part as unknowns, and the places along each axis of the room where it has something: a face, the
//! middle of a round, the two sides of a round. A place is a sum of unknowns (the side of a round is its middle and half of
//! its diameter), so that a size between two places is one equation of the first degree.
//! Provenance: original code, after the idea of issue #323 of this repository.

use crate::geo::across;
use crate::part::{Num, Part, Shape};

/// What a number of a body is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Where the middle of a round is, along this axis of the room.
    Middle(usize),
    /// Where a corner of an outline is, along this axis of the room.
    Corner(usize),
    /// Where the body begins and where it ends along its own axis.
    Begin,
    End,
    /// The diameter of a round.
    Wide,
    /// The radius of a round corner.
    Round,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Unknown {
    pub body: usize,
    pub role: Role,
    /// The axis of the room that it lies along; none for a diameter or a radius.
    pub axis: Option<usize>,
    pub num: Num,
}

/// A sum of unknowns: (which, how many times).
pub type Form = Vec<(usize, f64)>;

pub fn value(form: &Form, x: &[f64]) -> f64 {
    form.iter()
        .map(|&(i, k)| k * x.get(i).copied().unwrap_or(0.0))
        .sum()
}

/// `a` minus `b`, without what cancels.
pub fn minus(a: &Form, b: &Form) -> Form {
    let mut out = a.clone();
    for &(i, k) in b {
        match out.iter_mut().find(|o| o.0 == i) {
            Some(found) => found.1 -= k,
            None => out.push((i, -k)),
        }
    }
    out.retain(|o| o.1.abs() > 1e-12);
    out
}

/// A place along an axis of the room where a body has something.
#[derive(Clone, Debug, PartialEq)]
pub struct Station {
    pub axis: usize,
    pub form: Form,
    pub body: usize,
    /// The side of a round: its middle and half of its diameter. Two such at one place are there by chance, and a face
    /// or a middle at the place of another is meant.
    pub side: bool,
}

/// A round as a view along its axis shows it: a circle. Of a round body, or of a round corner.
#[derive(Clone, Debug, PartialEq)]
pub struct Circle {
    pub body: usize,
    /// The axis that it is round about.
    pub axis: usize,
    /// Its middle along the two other axes, the lower one first.
    pub middle: [Form; 2],
    /// Its radius.
    pub radius: Form,
    /// Where it begins and ends along its axis; none for a corner, which has no depth of its own.
    pub ends: Option<[Form; 2]>,
    /// It is a hole, a pin or a cone, not the corner of an outline.
    pub whole: bool,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Model {
    pub unknowns: Vec<Unknown>,
    pub stations: Vec<Station>,
    pub circles: Vec<Circle>,
}

impl Model {
    /// The values of the unknowns with these values of the sizes.
    pub fn values(&self, sizes: &[f64]) -> Vec<f64> {
        self.unknowns.iter().map(|u| u.num.at(sizes)).collect()
    }

    pub fn of(part: &Part, sizes: &[f64]) -> Self {
        let mut m = Self::default();
        for (body, b) in part.bodies.iter().enumerate() {
            let add = |m: &mut Self, role: Role, axis: Option<usize>, num: &Num| {
                m.unknowns.push(Unknown {
                    body,
                    role,
                    axis,
                    num: num.clone(),
                });
                m.unknowns.len() - 1
            };
            match &b.shape {
                Shape::Pushed {
                    axis,
                    corners,
                    from,
                    to,
                } => {
                    let axis = (*axis).min(2);
                    let (i, j) = across(axis);
                    let (begin, end) = (
                        add(&mut m, Role::Begin, Some(axis), from),
                        add(&mut m, Role::End, Some(axis), to),
                    );
                    m.stations.push(Station {
                        axis,
                        form: vec![(begin, 1.0)],
                        body,
                        side: false,
                    });
                    m.stations.push(Station {
                        axis,
                        form: vec![(end, 1.0)],
                        body,
                        side: false,
                    });
                    let n = corners.len();
                    let at: Vec<[f64; 2]> = corners
                        .iter()
                        .map(|c| [c.at[0].at(sizes), c.at[1].at(sizes)])
                        .collect();
                    for (c, corner) in corners.iter().enumerate() {
                        let (ui, uj) = (
                            add(&mut m, Role::Corner(i), Some(i), &corner.at[0]),
                            add(&mut m, Role::Corner(j), Some(j), &corner.at[1]),
                        );
                        m.stations.push(Station {
                            axis: i,
                            form: vec![(ui, 1.0)],
                            body,
                            side: false,
                        });
                        m.stations.push(Station {
                            axis: j,
                            form: vec![(uj, 1.0)],
                            body,
                            side: false,
                        });
                        let r = corner.round.at(sizes);
                        if r <= 1e-12 || n < 3 {
                            continue;
                        }
                        // The middle of the round: from the corner along the half of its angle, as far as the radius asks.
                        let (p, a, b) = (at[c], at[(c + n - 1) % n], at[(c + 1) % n]);
                        let unit = |q: [f64; 2]| {
                            let l = (q[0] - p[0]).hypot(q[1] - p[1]).max(1e-12);
                            [(q[0] - p[0]) / l, (q[1] - p[1]) / l]
                        };
                        let (u, v) = (unit(a), unit(b));
                        let half = (u[0] * v[0] + u[1] * v[1]).clamp(-1.0, 1.0).acos() / 2.0;
                        let l = (u[0] + v[0]).hypot(u[1] + v[1]);
                        if l < 1e-9 || half.sin() < 1e-9 {
                            continue;
                        }
                        let k = [
                            (u[0] + v[0]) / l / half.sin(),
                            (u[1] + v[1]) / l / half.sin(),
                        ];
                        let ur = add(&mut m, Role::Round, None, &corner.round);
                        let middle = [vec![(ui, 1.0), (ur, k[0])], vec![(uj, 1.0), (ur, k[1])]];
                        m.stations.push(Station {
                            axis: i,
                            form: middle[0].clone(),
                            body,
                            side: false,
                        });
                        m.stations.push(Station {
                            axis: j,
                            form: middle[1].clone(),
                            body,
                            side: false,
                        });
                        m.circles.push(Circle {
                            body,
                            axis,
                            middle,
                            radius: vec![(ur, 1.0)],
                            ends: None,
                            whole: false,
                        });
                    }
                }
                Shape::Round {
                    axis,
                    at,
                    wide,
                    from,
                    to,
                } => {
                    let axis = (*axis).min(2);
                    let (i, j) = across(axis);
                    let (ci, cj) = (
                        add(&mut m, Role::Middle(i), Some(i), &at[0]),
                        add(&mut m, Role::Middle(j), Some(j), &at[1]),
                    );
                    let (begin, end) = (
                        add(&mut m, Role::Begin, Some(axis), from),
                        add(&mut m, Role::End, Some(axis), to),
                    );
                    let first = add(&mut m, Role::Wide, None, &wide[0]);
                    let ends = if wide[0] == wide[1] {
                        vec![first]
                    } else {
                        vec![first, add(&mut m, Role::Wide, None, &wide[1])]
                    };
                    for (ax, c) in [(i, ci), (j, cj)] {
                        m.stations.push(Station {
                            axis: ax,
                            form: vec![(c, 1.0)],
                            body,
                            side: false,
                        });
                        for &d in &ends {
                            m.stations.push(Station {
                                axis: ax,
                                form: vec![(c, 1.0), (d, 0.5)],
                                body,
                                side: true,
                            });
                            m.stations.push(Station {
                                axis: ax,
                                form: vec![(c, 1.0), (d, -0.5)],
                                body,
                                side: true,
                            });
                        }
                    }
                    m.stations.push(Station {
                        axis,
                        form: vec![(begin, 1.0)],
                        body,
                        side: false,
                    });
                    m.stations.push(Station {
                        axis,
                        form: vec![(end, 1.0)],
                        body,
                        side: false,
                    });
                    for &d in &ends {
                        let ends = Some([vec![(begin, 1.0)], vec![(end, 1.0)]]);
                        m.circles.push(Circle {
                            body,
                            axis,
                            middle: [vec![(ci, 1.0)], vec![(cj, 1.0)]],
                            radius: vec![(d, 0.5)],
                            ends,
                            whole: true,
                        });
                    }
                }
            }
        }
        m
    }

    /// In plain words what an unknown is, for a sentence: "where the hole of 7 is from left to right".
    pub fn named(&self, which: usize, part: &Part, sizes: &[f64]) -> String {
        let Some(u) = self.unknowns.get(which) else {
            return "a number of the part".to_string();
        };
        let body = part.named(u.body, sizes);
        let along = |axis: usize| {
            [
                "from left to right",
                "from front to back",
                "from bottom to top",
            ][axis.min(2)]
        };
        match u.role {
            Role::Middle(axis) => format!("where {body} is {}", along(axis)),
            Role::Corner(axis) => format!("where a corner of {body} is {}", along(axis)),
            Role::Begin | Role::End => {
                format!("how far {body} goes {}", along(u.axis.unwrap_or(0)))
            }
            Role::Wide => format!("how wide {body} is"),
            Role::Round => format!("how round a corner of {body} is"),
        }
    }
}
