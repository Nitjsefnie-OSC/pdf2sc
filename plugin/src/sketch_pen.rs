//! Draws the lines of a view into a sketch of SolidCraft's design format, so that nothing in it contradicts itself (#360). All its points are
//! fixed, and lines that nearly meet get one corner. An arc whose end moved to such a corner was no longer on its own circle, and no
//! sketch can hold that: so the middle of the arc goes along, or the arc keeps its own ends.
//! Provenance: original code; the fields of a sketch are those of SolidCraft's design format (crates/doc, v0.75.0).

use crate::build::page::{Arc, Line, P, dist};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::f64::consts::PI;

/// Points of the page: ends that are one corner. Files round their places, and an outline with gaps encloses nothing.
const CORNER: f64 = 0.1;
/// Points: the middle of an arc goes no farther. A short arc of a large round would become another one.
const MIDDLE: f64 = 0.2;
/// Points: two places that are the same number.
const EXACT: f64 = 1e-9;
/// mm: so exactly both ends of an arc are as far from its middle, and nothing is shorter.
const SOUND: f64 = 1e-6;

/// How places of the page become places of the sketch.
pub trait Ways {
    fn at(&self, p: P) -> P;
    /// Whether what runs clockwise on the paper has its numbers the other way round in the sketch: y is down there and up here.
    fn turns(&self) -> bool;
    /// mm for a point of the page.
    fn by(&self) -> f64;
}

pub struct Pen<'a> {
    ways: &'a dyn Ways,
    spots: Vec<P>,
    curves: Vec<Value>,
    drawn: BTreeSet<[usize; 2]>,
}

/// The place that is as far from both ends and nearest to this middle.
fn between(c: P, [p, q]: [P; 2]) -> P {
    let long = dist(p, q);
    let square = [(p[1] - q[1]) / long, (q[0] - p[0]) / long];
    let half = [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0];
    let far = (c[0] - half[0]) * square[0] + (c[1] - half[1]) * square[1];
    [half[0] + far * square[0], half[1] + far * square[1]]
}

impl<'a> Pen<'a> {
    pub fn new(ways: &'a dyn Ways) -> Self {
        Pen {
            ways,
            spots: Vec::new(),
            curves: Vec::new(),
            drawn: BTreeSet::new(),
        }
    }

    /// The number of this place in the sketch. The first one is the origin.
    fn spot_by(&mut self, p: P, by: f64) -> usize {
        let there = self.spots.iter().position(|q| dist(*q, p) < by);
        there.unwrap_or_else(|| {
            self.spots.push(p);
            self.spots.len() - 1
        }) + 1
    }

    fn spot(&mut self, p: P) -> usize {
        self.spot_by(p, CORNER)
    }

    fn exact(&mut self, p: P) -> usize {
        self.spot_by(p, EXACT)
    }

    pub fn draw(&mut self, lines: &[Line], arcs: &[Arc], construction: bool) {
        for (a, b) in lines {
            let (a, b) = (self.spot(*a), self.spot(*b));
            // The same edge once more is no other one.
            if a != b && self.drawn.insert([a.min(b), a.max(b)]) {
                self.add(json!({"type": "line", "a": a, "b": b}), construction);
            }
        }
        for arc in arcs {
            if arc.whole() {
                self.circle(arc, construction);
            } else {
                self.arc(arc, construction);
            }
        }
    }

    fn circle(&mut self, arc: &Arc, construction: bool) {
        let c = self.spot(arc.centre);
        let r = arc.radius * self.ways.by();
        if r > SOUND {
            self.add(json!({"type": "circle", "c": c, "r": r}), construction);
        }
    }

    fn arc(&mut self, arc: &Arc, construction: bool) {
        let own = arc.ends();
        let mut ends = own.map(|p| self.spot(p));
        if ends[0] == ends[1] {
            // All of a circle but a gap that nobody sees, or a dot.
            if arc.sweep > PI {
                self.circle(arc, construction);
            }
            return;
        }
        let mut middle = between(arc.centre, ends.map(|i| self.spots[i - 1]));
        if dist(middle, arc.centre) > MIDDLE {
            ends = own.map(|p| self.exact(p));
            middle = between(arc.centre, own);
        }
        let c = self.exact(middle);
        let [a, b] = if self.ways.turns() {
            [ends[1], ends[0]]
        } else {
            ends
        };
        if self.is_sound([c, a, b]) {
            self.add(json!({"type": "arc", "c": c, "a": a, "b": b}), construction);
        }
    }

    /// Whether both ends are as far from the middle, in mm: the last look before the arc goes into the sketch.
    fn is_sound(&self, [c, a, b]: [usize; 3]) -> bool {
        let [c, a, b] = [c, a, b].map(|i| self.ways.at(self.spots[i - 1]));
        let far = dist(c, a);
        far > SOUND && dist(a, b) > SOUND && (far - dist(c, b)).abs() < SOUND
    }

    fn add(&mut self, mut curve: Value, construction: bool) {
        curve["id"] = json!(format!("c{}", self.curves.len() + 1));
        curve["construction"] = json!(construction);
        self.curves.push(curve);
    }

    pub fn sketch(self) -> Value {
        let mut points = vec![json!({"id": "origin", "pos": [0.0, 0.0], "fixed": true})];
        for (i, p) in self.spots.iter().enumerate() {
            let pos = self.ways.at(*p);
            points.push(json!({"id": format!("p{}", i + 1), "pos": pos, "fixed": true}));
        }
        json!({"points": points, "curves": self.curves, "constraints": []})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Double;

    impl Ways for Double {
        fn at(&self, p: P) -> P {
            [2.0 * p[0], -2.0 * p[1]]
        }
        fn turns(&self) -> bool {
            true
        }
        fn by(&self) -> f64 {
            2.0
        }
    }

    fn arc(from: f64, sweep: f64, radius: f64) -> Arc {
        Arc {
            centre: [50.0, 50.0],
            radius,
            from,
            sweep,
            id: 0,
            other: None,
        }
    }

    fn drawn(lines: &[Line], arcs: &[Arc]) -> Value {
        let mut pen = Pen::new(&Double);
        pen.draw(lines, arcs, false);
        pen.sketch()
    }

    /// How far the two ends of each arc are from its middle.
    fn radii(sketch: &Value) -> Vec<[f64; 2]> {
        let at = |i: &Value| {
            let pos = &sketch["points"][i.as_u64().unwrap() as usize]["pos"];
            [0, 1].map(|k| pos[k].as_f64().unwrap())
        };
        let curves = sketch["curves"].as_array().unwrap().iter();
        let arcs = curves.filter(|c| c["type"] == "arc");
        arcs.map(|c| ["a", "b"].map(|e| dist(at(&c["c"]), at(&c[e]))))
            .collect()
    }

    /// The cause of the red sketches: a rounded corner whose lines end a little beside its arc, as each line of a picture does.
    #[test]
    fn an_arc_that_moved_to_the_corner_of_a_line_stays_on_its_circle() {
        let round = arc(0.0, PI / 2.0, 10.0);
        let [p, q] = round.ends();
        let lines = [
            ([p[0] + 0.06, p[1] - 0.05], [60.0, 0.0]),
            ([q[0] + 0.02, q[1] + 0.07], [0.0, 60.0]),
        ];
        let sketch = drawn(&lines, &[round]);
        let all = radii(&sketch);
        assert_eq!(all.len(), 1);
        assert!((all[0][0] - all[0][1]).abs() < SOUND, "{all:?}");
        assert!((all[0][0] - 20.0).abs() < 0.3, "{all:?}");
        // The two lines and the arc have two corners in common: with the middle and the origin there are six points.
        assert_eq!(sketch["points"].as_array().unwrap().len(), 6);
    }

    /// A short piece of a large round: with its ends elsewhere its middle would be far off, so it keeps its own.
    #[test]
    fn a_short_arc_of_a_large_round_keeps_its_ends() {
        let round = arc(0.3, 0.01, 400.0);
        let [p, _] = round.ends();
        let line = ([p[0] + 0.05, p[1] + 0.08], [0.0, 0.0]);
        let all = radii(&drawn(&[line], &[round]));
        assert!((all[0][0] - all[0][1]).abs() < SOUND, "{all:?}");
        assert!((all[0][0] - 800.0).abs() < 0.01, "{all:?}");
    }

    #[test]
    fn an_arc_that_is_nearly_all_of_a_circle_becomes_one_and_a_dot_is_left_out() {
        let sketch = drawn(&[], &[arc(0.0, 6.255, 3.0), arc(0.0, 0.01, 3.0)]);
        let curves = sketch["curves"].as_array().unwrap();
        assert_eq!(curves.len(), 1);
        assert_eq!(curves[0]["type"], "circle");
        assert_eq!(curves[0]["r"], 6.0);
    }

    #[test]
    fn the_same_edge_is_drawn_once() {
        let edge = ([0.0, 0.0], [10.0, 0.0]);
        let back = ([10.02, 0.0], [0.0, 0.03]);
        let sketch = drawn(&[edge, back], &[]);
        assert_eq!(sketch["curves"].as_array().unwrap().len(), 1);
    }
}
