//! Breaks the sizes and the views that the check is given, on purpose: one size wrong, one missing, a view too many,
//! and the faults that only moving a size shows (#323): a size that drives nothing, two equal sizes at each other's place.
//! Provenance: original code. The list of faults is that of issues #319 and #323 and of the brief of this slice.

use crate::draw::Frame;
use crate::given::{Given, Look};
use crate::trial::{Broken, nums_of};
use pdf2sc_sheet::Area;

/// One size is wrong, as a reader gets it wrong, and the part was made from it: the last digit, the point, another size's value.
pub fn wrong_sizes(given: &Given) -> Vec<Broken> {
    let mut out = Vec::new();
    for (i, size) in given.sizes.iter().enumerate() {
        let Some(v) = size.value else { continue };
        let other = given
            .sizes
            .iter()
            .filter(|o| o.kind == size.kind)
            .filter_map(|o| o.value)
            .find(|o| (o - v).abs() > 1e-9);
        let all = [
            ("one last digit more", Some(v + size.step)),
            ("one last digit less", Some(v - size.step)),
            ("two last digits more", Some(v + 2.0 * size.step)),
            ("ten times", Some(v * 10.0)),
            ("a tenth", Some(v / 10.0)),
            ("the value of another size", other),
        ];
        for (how, new) in all {
            let Some(new) = new.filter(|n| *n > 1e-9) else {
                continue;
            };
            let mut g = given.clone();
            g.sizes[i].value = Some(new);
            out.push(Broken {
                kind: "one size wrong",
                given: g,
                about: format!("{}: {how}", size.words),
                size: Some(i),
                ring: Vec::new(),
            });
        }
    }
    out
}

/// Takes a size out of the formulas of the part: what it drove is a fixed number now.
fn fold(given: &mut Given, size: usize, value: f64) {
    for body in &mut given.part.bodies {
        for num in nums_of(body) {
            num.rest += num
                .by
                .iter()
                .filter(|b| b.0 == size)
                .map(|b| b.1 * value)
                .sum::<f64>();
            num.by.retain(|b| b.0 != size);
        }
    }
}

/// What the slices before the check can hand over wrongly while the part is still the right one: a size that is not there
/// (its number was taken from the lines), and a view that is none.
pub fn damaged(given: &Given) -> Vec<Broken> {
    let mut out = Vec::new();
    for (i, size) in given.sizes.iter().enumerate() {
        let Some(v) = size.value else { continue };
        let mut g = given.clone();
        fold(&mut g, i, v);
        g.sizes.remove(i);
        for body in &mut g.part.bodies {
            nums_of(body)
                .into_iter()
                .flat_map(|n| n.by.iter_mut())
                .filter(|b| b.0 > i)
                .for_each(|b| b.0 -= 1);
        }
        out.push(Broken {
            kind: "one size missing",
            given: g,
            about: size.words.clone(),
            size: None,
            ring: Vec::new(),
        });
    }
    // The box around all strokes in the lower right of the page that are in no view: a title block, taken for a view.
    let mids: Vec<[f64; 2]> = given.strokes.iter().map(|s| s.path.at(0.5)).collect();
    let (right, bottom) = mids
        .iter()
        .fold((0.0f64, 0.0f64), |m, p| (m.0.max(p[0]), m.1.max(p[1])));
    let in_view = |p: [f64; 2]| {
        given.views.iter().any(|v| {
            p[0] > v.area.left - 30.0
                && p[0] < v.area.right + 30.0
                && p[1] > v.area.top - 30.0
                && p[1] < v.area.bottom + 30.0
        })
    };
    let there: Vec<[f64; 2]> = mids
        .iter()
        .copied()
        .filter(|p| {
            p[0] > 0.6 * right
                && p[1] > 0.6 * bottom
                && p[0] < right - 2.0
                && p[1] < bottom - 2.0
                && !in_view(*p)
        })
        .collect();
    if let (Some(first), true) = (given.views.first(), there.len() >= 4) {
        let area = Area::of([
            there.iter().map(|p| p[0]).fold(f64::INFINITY, f64::min) - 1.0,
            there.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min) - 1.0,
            there.iter().map(|p| p[0]).fold(0.0, f64::max) + 1.0,
            there.iter().map(|p| p[1]).fold(0.0, f64::max) + 1.0,
        ]);
        let mut g = given.clone();
        g.views.push(Look { area, ..*first });
        out.push(Broken {
            kind: "a view too many",
            given: g,
            about: "the title block as a view".to_string(),
            size: None,
            ring: Vec::new(),
        });
    }
    // A view of the sheet again, as if it showed the part from another side.
    if let Some(first) = given.views.first() {
        let frame = [Frame::ABOVE, Frame::RIGHT, Frame::FRONT]
            .into_iter()
            .find(|f| given.views.iter().all(|v| v.frame != *f));
        if let Some(frame) = frame {
            let mut g = given.clone();
            g.views.push(Look { frame, ..*first });
            out.push(Broken {
                kind: "a view too many",
                given: g,
                about: "a view twice, from two sides".to_string(),
                size: None,
                ring: Vec::new(),
            });
        }
    }
    out
}

/// Faults that leave the part as it is today and show only when a size is moved (#323): two sizes of the same value drive
/// each other's place, or a number of the part is driven by no size though the sheet has one for it.
pub fn latent(given: &Given) -> Vec<Broken> {
    let mut out = Vec::new();
    let used = |g: &mut Given, i: usize| {
        g.part
            .bodies
            .iter_mut()
            .any(|b| nums_of(b).iter().any(|n| n.by.iter().any(|by| by.0 == i)))
    };
    for i in 0..given.sizes.len() {
        let Some(v) = given.sizes[i].value else {
            continue;
        };
        let mut g = given.clone();
        if !used(&mut g, i) {
            continue;
        }
        fold(&mut g, i, v);
        out.push(Broken {
            kind: "a size that drives nothing",
            given: g,
            about: given.sizes[i].words.clone(),
            size: None,
            ring: Vec::new(),
        });
        for j in i + 1..given.sizes.len() {
            let alike = given.sizes[j].kind == given.sizes[i].kind
                && given.sizes[j].value.is_some_and(|w| (w - v).abs() < 1e-9);
            let mut g = given.clone();
            if !alike || !used(&mut g, j) {
                continue;
            }
            for body in &mut g.part.bodies {
                for by in nums_of(body).into_iter().flat_map(|n| n.by.iter_mut()) {
                    by.0 = if by.0 == i {
                        j
                    } else if by.0 == j {
                        i
                    } else {
                        by.0
                    };
                }
            }
            if g.part != given.part {
                out.push(Broken {
                    kind: "two equal sizes at each other's place",
                    given: g,
                    about: format!("{} and {}", given.sizes[i].words, given.sizes[j].words),
                    size: None,
                    ring: Vec::new(),
                });
            }
        }
    }
    out
}
