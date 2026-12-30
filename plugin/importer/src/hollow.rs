//! A part that is made from tube and came out solid (#301): the material says TUBE 40 OD X 3 WALL, and no line shows a bore. Then its name
//! says "CHECK: ", and a row names the wall. What the drawing shows is built all the same: no bore is made up from the text.
//! Provenance: original code; which texts speak of a tube, `reader/src/sizes/tubes.rs` says.

use crate::points::ROW;
use crate::solid::{Solid, others};
use pdf2sc_plugin::short;
use pdf2sc_reader::sizes::{Tube, tube};

/// Letters of the text of the tube behind the row.
const TEXT: usize = 300;
/// At least so much of the part is empty in its middle, both ways across, when it is a tube. A hole across a long bar is not.
const EMPTY: f64 = 1.0 / 3.0;

/// How far the empty place around `at` reaches between the ends of the part. 0 when there is none.
fn empty(solid: &Solid, at: [f64; 3], way: usize) -> f64 {
    let [low, high] = solid.ends.map(|end| end[way]);
    let spans = solid.along(at, way);
    if spans.iter().any(|s| s[0] < at[way] && s[1] > at[way]) {
        return 0.0;
    }
    let before = spans.iter().map(|s| s[1]).filter(|s| *s <= at[way]);
    let after = spans.iter().map(|s| s[0]).filter(|s| *s >= at[way]);
    after.fold(high, f64::min) - before.fold(low, f64::max)
}

/// Whether one can look through the part from end to end, as through a tube. `is_turned`: around the axis X.
fn is_hollow(solid: &Solid, is_turned: bool) -> bool {
    let [low, high] = solid.ends;
    let middle = [0, 1, 2].map(|k| (low[k] + high[k]) / 2.0);
    let is_open = |way: usize| solid.along(middle, way).is_empty();
    if is_turned {
        return is_open(0);
    }
    let is_wide = |way: usize| empty(solid, middle, way) >= EMPTY * (high[way] - low[way]);
    (0..3).any(|way| is_open(way) && others(way).into_iter().all(is_wide))
}

/// The text that says most about the tube: one with a wall first.
fn named(material: Option<&String>, texts: &[String]) -> Option<(String, Tube)> {
    // A text that only names a tube is about the stock when it is the material. Elsewhere it can be the name of the part.
    let of = material.and_then(|m| Some((m.clone(), tube(m)?)));
    let sized = texts.iter().filter_map(|t| Some((t.clone(), tube(t)?)));
    let mut all: Vec<(String, Tube)> = of
        .into_iter()
        .chain(sized.filter(|t| t.1.is_stock))
        .collect();
    all.sort_by_key(|t| t.1.wall.is_none());
    all.into_iter().next()
}

/// The row about the tube that this solid part should be, and what stands behind it.
pub fn lacks_its_bore(
    material: Option<&String>,
    texts: &[String],
    solid: &Solid,
    is_turned: bool,
) -> Option<[String; 2]> {
    let (text, its) = named(material, texts)?;
    if is_hollow(solid, is_turned) {
        return None;
    }
    let row = its
        .wall
        .map(|w| format!("Look here: made from tube with a wall of {w}, but built solid"));
    let row = row
        .filter(|r| r.chars().count() <= ROW)
        .unwrap_or_else(|| "Look here: it is made from tube, and this part is solid".into());
    let more = format!(
        "The drawing says \"{}\", and nothing that was used from it shows the bore. Cut the bore into the part, or look whether the text is about something else.",
        short(&text, TEXT)
    );
    Some([row, more])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::How;
    use crate::solid::{Shape, Side};
    use std::f64::consts::TAU;

    fn round(axis: usize, diameter: f64, reach: [f64; 2]) -> Shape {
        let sides = vec![Side::Arc {
            centre: [0.0; 2],
            radius: diameter / 2.0,
            from: 0.0,
            sweep: TAU,
        }];
        Shape::Long { axis, sides, reach }
    }

    /// A bar of 40, 200 long, with this cut from it.
    fn bar(cut: Option<Shape>) -> Solid {
        let mut shapes = vec![(round(0, 40.0, [0.0, 200.0]), How::New)];
        shapes.extend(cut.map(|c| (c, How::Cut)));
        let ends = [[0.0, -20.0, -20.0], [200.0, 20.0, 20.0]];
        Solid { shapes, ends }
    }

    #[test]
    fn a_bore_from_end_to_end_makes_a_tube_and_a_hole_across_does_not() {
        let text = ["TUBE 40 OD X 3 WALL".to_string()];
        let is_asked = |solid: &Solid| lacks_its_bore(None, &text, solid, false).is_some();
        assert!(is_asked(&bar(None)));
        assert!(!is_asked(&bar(Some(round(0, 34.0, [0.0, 200.0])))));
        assert!(
            is_asked(&bar(Some(round(0, 34.0, [0.0, 150.0])))),
            "a blind bore"
        );
        let mut across = bar(Some(round(1, 20.0, [-20.0, 20.0])));
        assert!(is_asked(&across));
        // The hole goes through the middle of the bar.
        across.ends[0][0] = -200.0;
        across.shapes[0].0 = round(0, 40.0, [-200.0, 200.0]);
        assert!(is_asked(&across));
    }

    #[test]
    fn a_turned_part_is_a_tube_when_its_axis_is_empty() {
        let text = ["TUBE 40 OD X 3 WALL".to_string()];
        let turned = |from: f64| {
            let p = [[0.0, from], [50.0, from], [50.0, 20.0], [0.0, 20.0]];
            let sides = (0..4).map(|i| Side::Line(p[i], p[(i + 1) % 4])).collect();
            Solid {
                shapes: vec![(Shape::Around(sides), How::New)],
                ends: [[0.0, -20.0, -20.0], [50.0, 20.0, 20.0]],
            }
        };
        assert!(lacks_its_bore(None, &text, &turned(0.0), true).is_some());
        assert!(lacks_its_bore(None, &text, &turned(17.0), true).is_none());
        assert!(lacks_its_bore(None, &[], &turned(0.0), true).is_none());
    }

    #[test]
    fn each_row_can_be_read_whole() {
        let long = ["TUBE 1000 X 1000.125 WALL, SEAMLESS".to_string()];
        for texts in [long, ["PIPE SCHEDULE 160S".into()]] {
            let [row, _] = lacks_its_bore(None, &texts, &bar(None), false).expect("a row");
            assert!(row.chars().count() <= ROW, "{row}");
        }
    }
}
