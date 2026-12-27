//! The commands for SolidCraft: ordinary sketches and features, whose places and lengths are formulas of the
//! parameters. `{3}` stands for the parameter of size 3, `@sketch` for the sketch that was made last,
//! `@body` for the name of the part.
//! Provenance: original code against SolidCraft's commands (docs/commands, v0.68.0).

use super::corners::{Side, Spot, on_axis};
use super::num::{Num, named};
use super::page::Role;
use super::sides::toward;
use serde_json::{Value, json};

pub const SKETCH: &str = "@sketch";
pub const BODY: &str = "@body";

/// How far a cut goes, on the axis that its view looks along.
#[derive(Clone, PartialEq, Debug)]
pub enum Cut {
    Between([Num; 2]),
    /// Through all of the part, which lies there.
    Through([Num; 2]),
    /// From the face `top` so deep into the part, away from the eye; and from there on out to `end`.
    Blind {
        top: Num,
        depth: Num,
        sign: f64,
        end: Num,
    },
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum How {
    New,
    /// Keeps what both have.
    Keep,
    Cut,
}

impl How {
    fn operation(self) -> &'static str {
        match self {
            How::New => "new",
            How::Keep => "intersect",
            How::Cut => "cut",
        }
    }
}

/// One call to SolidCraft.
pub type Step = (String, Value);

#[derive(Default)]
pub struct Script {
    pub steps: Vec<Step>,
}

/// SolidCraft's plane across an axis, and the axes and signs of its sketch.
fn plane(axis: usize) -> (&'static str, [(usize, f64); 2]) {
    match axis {
        0 => ("YZ", [(1, 1.0), (2, 1.0)]),
        1 => ("XZ", [(0, 1.0), (2, -1.0)]),
        _ => ("XY", [(0, 1.0), (1, 1.0)]),
    }
}

/// A place in a sketch. A place without a formula would not hold by itself, so the only one that can be
/// without one, the middle of all, is the sketch's own origin.
fn point(at: &Spot) -> Value {
    if at.iter().all(|n| n.is_plain() && n.value == 0.0) {
        return json!("origin");
    }
    json!([at[0].text(), at[1].text()])
}

impl Script {
    fn add(&mut self, command: &str, args: Value) {
        self.steps.push((command.into(), args));
    }

    /// Lines that follow each other are one call: SolidCraft gives a plugin only so many.
    fn curves(&mut self, sides: &[Side]) {
        let mut path: Vec<Value> = Vec::new();
        for side in sides {
            if let Side::Line(p, q) = side {
                if path.is_empty() {
                    path.push(point(p));
                }
                path.push(point(q));
                continue;
            }
            self.line(&mut path);
            match side {
                Side::Arc(centre, p, q, clockwise) => self.add(
                    "sketch.arc.center_point",
                    json!({"center": point(centre), "start": point(p), "end": point(q), "clockwise": clockwise}),
                ),
                Side::Circle(centre, radius) => self.add(
                    "sketch.circle.center",
                    json!({"center": point(centre), "diameter": radius.times(2.0).text()}),
                ),
                Side::Line(..) => {}
            }
        }
        self.line(&mut path);
    }

    fn line(&mut self, path: &mut Vec<Value>) {
        if path.len() > 1 {
            let points = std::mem::take(path);
            self.add("sketch.line", json!({"points": points, "infer": false}));
        }
    }

    fn sketch(&mut self, plane: &str, offset: &Num, sides: &[Side], name: &str) {
        let mut args = json!({"plane": plane, "name": format!("{BODY}, {name}")});
        if !offset.is_plain() || offset.value != 0.0 {
            args["offset"] = json!(offset.text());
        }
        self.add("sketch.create", args);
        self.curves(sides);
        self.add("sketch.finish", json!({}));
    }

    /// A body, a cut or a common part with these sides, which are given in the paper's directions of a view.
    pub fn extrude(&mut self, role: Role, sides: &[Side], cut: &Cut, how: How, name: &str) {
        let (plane, axes) = plane(toward(role).0);
        let turn = |at: &Spot| -> Spot {
            let true_places = [on_axis(role, 0, &at[0]), on_axis(role, 1, &at[1])];
            axes.map(|(axis, sign)| {
                let mine = &true_places[usize::from(true_places[0].0 != axis)];
                mine.1.times(sign)
            })
        };
        // Whether the paper's way round is the other one in the sketch.
        let unit = |x: f64, y: f64| turn(&[Num::plain(x), Num::plain(y)]).map(|n| n.value);
        let (right, up) = (unit(1.0, 0.0), unit(0.0, 1.0));
        let mirrored = right[0] * up[1] - right[1] * up[0] < 0.0;
        let sides: Vec<Side> = sides
            .iter()
            .map(|s| match s {
                Side::Line(p, q) => Side::Line(turn(p), turn(q)),
                Side::Arc(c, p, q, clockwise) => {
                    Side::Arc(turn(c), turn(p), turn(q), *clockwise != mirrored)
                }
                Side::Circle(c, r) => Side::Circle(turn(c), r.clone()),
            })
            .collect();
        let (offset, mut args) = match cut {
            Cut::Between([low, high]) => (low, json!({"distance": high.sub(low).text()})),
            Cut::Through([low, _]) => (low, json!({"through_all": true})),
            Cut::Blind {
                top,
                depth,
                sign,
                end,
            } => {
                let away = if *sign > 0.0 { "negative" } else { "positive" };
                let mut args = json!({"distance": depth.text(), "direction": away});
                if (end.value - top.value).abs() > super::places::AGREE {
                    args["distance2"] = json!(end.sub(top).times(*sign).text());
                }
                (top, args)
            }
        };
        self.sketch(plane, offset, &sides, name);
        self.feature("solid.extrude", &mut args, how, name);
    }

    /// Turns sides, given along the axis and away from it, once around the axis X.
    pub fn revolve(&mut self, sides: &[Side], how: How, name: &str) {
        self.sketch("XY", &Num::zero(), sides, name);
        self.feature("solid.revolve", &mut json!({"axis": "X"}), how, name);
    }

    fn feature(&mut self, command: &str, args: &mut Value, how: How, name: &str) {
        args["sketch"] = json!(SKETCH);
        args["name"] = json!(format!("{BODY}, {name}"));
        args["operation"] = json!(how.operation());
        if how == How::New {
            args["body_name"] = json!(BODY);
        } else {
            args["targets"] = json!([BODY]);
        }
        self.add(command, args.take());
    }
}

/// The arguments of a step with the true names in them.
pub fn filled(args: &Value, name: &dyn Fn(usize) -> String, body: &str, sketch: &Value) -> Value {
    match args {
        Value::String(text) if text == SKETCH => sketch.clone(),
        Value::String(text) => match text.strip_prefix(BODY) {
            Some(rest) => json!(format!("{body}{rest}")),
            None => json!(named(text, name)),
        },
        Value::Array(all) => all.iter().map(|v| filled(v, name, body, sketch)).collect(),
        Value::Object(all) => all
            .iter()
            .map(|(k, v)| (k.clone(), filled(v, name, body, sketch)))
            .collect::<serde_json::Map<_, _>>()
            .into(),
        other => other.clone(),
    }
}
