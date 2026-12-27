//! Cuts what is drawn at the edge of the box through which it is seen.
//! Provenance: original code; the cut is the known one of Liang and Barsky, a line against the four sides of a box.

use crate::shapes::{Point, Run, distance};
use hayro_interpret::kurbo::Rect;

/// The part of a line that lies in the box.
fn cut([p, q]: [Point; 2], clip: Rect) -> Option<[Point; 2]> {
    let (mut from, mut to) = (0.0_f64, 1.0_f64);
    for (k, low, high) in [(0, clip.x0, clip.x1), (1, clip.y0, clip.y1)] {
        let long = q[k] - p[k];
        if long == 0.0 {
            if p[k] < low || p[k] > high {
                return None;
            }
            continue;
        }
        let (a, b) = ((low - p[k]) / long, (high - p[k]) / long);
        from = from.max(a.min(b));
        to = to.min(a.max(b));
    }
    let at = |t: f64| [0, 1].map(|k| p[k] + (q[k] - p[k]) * t);
    (from <= to).then(|| {
        [
            if from > 0.0 { at(from) } else { p },
            if to < 1.0 { at(to) } else { q },
        ]
    })
}

/// What can be seen of a run through this box: all of it, or pieces. A step of a curve that is seen in part stays whole, so
/// that its round can still be found.
pub fn seen(run: &Run, clip: Rect) -> Vec<Run> {
    let inside =
        |p: &Point| (clip.x0..=clip.x1).contains(&p[0]) && (clip.y0..=clip.y1).contains(&p[1]);
    if run.points.iter().all(inside) {
        return vec![run.clone()];
    }
    let mut out: Vec<Run> = Vec::new();
    // Does the next step go on where the last piece ends?
    let mut goes_on = false;
    for (step, bent) in run.points.windows(2).zip(&run.bent) {
        let whole = [step[0], step[1]];
        let Some(mut part) = cut(whole, clip) else {
            goes_on = false;
            continue;
        };
        if *bent && distance(whole[0], whole[1]) < clip.width() + clip.height() {
            part = whole;
        }
        match out.last_mut() {
            Some(piece) if goes_on && part[0] == whole[0] => {
                piece.points.push(part[1]);
                piece.bent.push(*bent);
            }
            _ => out.push(Run {
                points: part.to_vec(),
                bent: vec![*bent],
            }),
        }
        goes_on = part[1] == whole[1];
    }
    out
}

/// Does any of this shape reach into the box?
pub fn touches(run: &Run, clip: Rect) -> bool {
    [(0, clip.x0, clip.x1), (1, clip.y0, clip.y1)]
        .iter()
        .all(|(k, low, high)| {
            run.points.iter().any(|p| p[*k] >= *low) && run.points.iter().any(|p| p[*k] <= *high)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOX: Rect = Rect::new(0.0, 0.0, 10.0, 10.0);

    fn pieces(points: &[Point]) -> Vec<Vec<Point>> {
        let run = Run {
            points: points.to_vec(),
            bent: vec![false; points.len() - 1],
        };
        seen(&run, BOX).into_iter().map(|r| r.points).collect()
    }

    #[test]
    fn a_line_is_cut_at_the_edge() {
        assert_eq!(
            pieces(&[[2.0, 5.0], [8.0, 5.0]]),
            [[[2.0, 5.0], [8.0, 5.0]]]
        );
        assert_eq!(
            pieces(&[[-5.0, 5.0], [15.0, 5.0]]),
            [[[0.0, 5.0], [10.0, 5.0]]]
        );
        assert_eq!(
            pieces(&[[5.0, 15.0], [5.0, 5.0]]),
            [[[5.0, 10.0], [5.0, 5.0]]]
        );
        assert!(
            pieces(&[[-5.0, 8.0], [2.0, 15.0]]).is_empty(),
            "past the corner"
        );
        assert!(pieces(&[[12.0, 0.0], [12.0, 9.0]]).is_empty(), "beside it");
    }

    #[test]
    fn a_run_that_leaves_the_box_and_comes_back_is_two_pieces() {
        let run = [[2.0, 2.0], [2.0, 12.0], [6.0, 12.0], [6.0, 2.0], [8.0, 2.0]];
        assert_eq!(
            pieces(&run),
            [
                vec![[2.0, 2.0], [2.0, 10.0]],
                vec![[6.0, 10.0], [6.0, 2.0], [8.0, 2.0]]
            ]
        );
    }
}
