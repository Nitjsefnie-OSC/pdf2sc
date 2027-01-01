//! Which other view can lend its scale to a view that says none itself, or none this way (#469): one that shows the same axis of the part,
//! is drawn as long along it, and stands in line with it where the two lie side by side on the paper.
//! Provenance: original code; plane geometry. The rules are docs/decisions/201-assumed.md.

use super::page::{View, near};
use super::sides::runs;
use super::sure_scale::{Scale, Sure};
use super::true_scale::LIMIT;

/// How a view lines up with another one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InLine {
    /// The number of the other view.
    pub other: usize,
    /// Which way the axis that both show runs in the other view: along the paper's x or y.
    pub k: usize,
    /// How long both are along it, in points.
    pub points: f64,
}

/// All views that line up with the one of this number.
pub fn in_line(views: &[View], view: usize) -> Vec<InLine> {
    let ends = |v: &View, k: usize| [[v.x0, v.x1], [v.y0, v.y1]][k];
    let v = &views[view];
    let others = views.iter().enumerate().filter(|(i, _)| *i != view);
    let ways = others.flat_map(|(i, w)| [0, 1].map(|own| (i, w, own)));
    let one = |(other, w, own): (usize, &View, usize)| {
        let axis = runs(v.role)[own].0;
        let k = (0..2).find(|k| runs(w.role)[*k].0 == axis)?;
        let (here, there) = (ends(v, own), ends(w, k));
        let points = there[1] - there[0];
        let as_long = near(here[1] - here[0], points, 2.0 * LIMIT);
        // The view from above and the one from the side both show how deep the part is, and do not lie side by side.
        let beside = own != k || (0..2).all(|e| near(here[e], there[e], 2.0 * LIMIT));
        (as_long && beside).then_some(InLine { other, k, points })
    };
    ways.filter_map(one).collect()
}

/// The scale of the first view in line that has one, as `borrow` allows it, and the sentence about it for the person.
pub fn lent(
    views: &[View],
    view: usize,
    scale: impl Fn(usize) -> Scale,
    borrow: impl Fn(&Sure, &InLine) -> Option<Sure>,
) -> Option<(Scale, String)> {
    in_line(views, view).iter().find_map(|l| {
        let Scale::Sure(from) = scale(l.other) else {
            return None;
        };
        let (sure, name) = (borrow(&from, l)?, views[l.other].called());
        let told = format!(
            " No size of its own view says the scale this way: that of {name} was taken, which lines up with it."
        );
        Some((Scale::Sure(sure), told))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::build::page::Role;

    fn view(role: Role, [x0, y0]: [f64; 2], [x1, y1]: [f64; 2]) -> View {
        let corners = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
        let lines = (0..4).map(|i| (corners[i], corners[(i + 1) % 4]));
        let mut view = View::new(lines.collect(), &[]);
        view.role = role;
        view
    }

    #[test]
    fn a_view_lines_up_with_one_that_is_as_long_and_stands_beside_it() {
        let front = || view(Role::Front, [0.0, 0.0], [100.0, 50.0]);
        let found = |other: View| in_line(&[front(), other], 1);
        let right = found(view(Role::Right, [150.0, 0.0], [180.0, 50.0]));
        let (other, k, points) = (0, 1, 50.0);
        assert_eq!(right, [InLine { other, k, points }]);
        // Not in line, and in a larger scale.
        assert!(found(view(Role::Right, [150.0, 9.0], [180.0, 59.0])).is_empty());
        assert!(found(view(Role::Right, [150.0, -25.0], [210.0, 75.0])).is_empty());
    }

    #[test]
    fn the_depth_lines_up_between_the_side_and_the_view_from_above() {
        let right = view(Role::Right, [150.0, 0.0], [180.0, 50.0]);
        let above = |deep: f64| view(Role::Above, [0.0, -60.0], [100.0, deep - 60.0]);
        let (other, k, points) = (1, 1, 30.0);
        let found = in_line(&[right.clone(), above(30.0)], 0);
        assert_eq!(found, [InLine { other, k, points }]);
        assert!(in_line(&[right, above(36.0)], 0).is_empty());
    }
}
