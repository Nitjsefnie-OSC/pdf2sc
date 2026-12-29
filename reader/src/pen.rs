//! The pen of a stroke, from the way that the file sets it.
//! Provenance: original code on the public interface of hayro-interpret (MIT or Apache-2.0).

use hayro_interpret::StrokeProps;
use hayro_interpret::kurbo::Affine;

/// How a stroke is drawn: its width in points, and "none", "dash" or "chain" (as in linework.js).
#[derive(Clone, Debug, PartialEq)]
pub struct Pen {
    pub width: f64,
    pub dash: &'static str,
}

impl Pen {
    /// Of a line that is drawn as a thin filled box.
    pub(crate) fn of_box(width: f64) -> Self {
        Self {
            width: (width * 100.0).round() / 100.0,
            dash: "none",
        }
    }

    pub(crate) fn of(props: &StrokeProps, transform: Affine) -> Self {
        let scale = transform.determinant().abs().sqrt();
        let mut long: Vec<i64> = props
            .dash_array
            .iter()
            .step_by(2)
            .map(|x| (f64::from(*x) * 100.0).round() as i64)
            .collect();
        long.sort_unstable();
        long.dedup();
        Self {
            width: (f64::from(props.line_width) * scale * 100.0).round() / 100.0,
            dash: match (props.dash_array.is_empty(), long.len()) {
                (true, _) => "none",
                (false, 1) => "dash",
                _ => "chain",
            },
        }
    }
}
