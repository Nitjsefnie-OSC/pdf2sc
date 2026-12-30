//! Finds what is shaded in a picture, as a 3D picture of the part beside its views is: grey faces that are wider than any line.
//! Provenance: original code.

use super::grey::{Grey, Ink, Pieces};
use std::collections::BTreeMap;

/// A face is lighter than ink and darker than paper.
const DARKEST: u8 = 60;
/// How far ink reaches to all sides of a place in a face, in heights of a letter.
const REACH: f64 = 0.3;
/// So much of a piece is a face, in squares of a letter's height.
const LEAST: f64 = 5.0;

/// The box of each shaded picture. Its ink is taken out: `ink` is then without it.
pub fn unshaded(pic: &Grey, ink: &mut Ink, all: &mut Pieces, cap: f64) -> Vec<[usize; 4]> {
    let r = ((REACH * cap).round() as usize).max(3);
    let mut faces: BTreeMap<u16, usize> = BTreeMap::new();
    // Each third place is enough.
    for y in (r..ink.h.saturating_sub(r)).step_by(3) {
        for x in (r..ink.w.saturating_sub(r)).step_by(3) {
            let i = y * ink.w + x;
            if ink.b[i] == 0 || pic.g[i] < DARKEST {
                continue;
            }
            let (up, down) = (i - r * ink.w, i + r * ink.w);
            let places = [i - r, i + r, up, down, up - r, up + r, down - r, down + r];
            if places
                .iter()
                .all(|k| ink.b[*k] == 1 && pic.g[*k] >= DARKEST)
            {
                *faces.entry(all.id[i]).or_default() += 9;
            }
        }
    }
    faces.retain(|_, n| *n as f64 > LEAST * cap * cap);
    let boxes: Vec<[usize; 4]> = all
        .list
        .iter()
        .filter(|p| faces.contains_key(&p.id))
        .map(|p| [p.x0, p.y0, p.x1, p.y1])
        .collect();
    if boxes.is_empty() {
        return boxes;
    }
    // What stands inside of its box belongs to it.
    all.list.retain(|p| {
        !boxes
            .iter()
            .any(|b| b[0] <= p.x0 && b[1] <= p.y0 && b[2] >= p.x1 && b[3] >= p.y1)
    });
    let mut kept = vec![false; usize::from(u16::MAX) + 1];
    for p in &all.list {
        kept[usize::from(p.id)] = true;
    }
    for (b, id) in ink.b.iter_mut().zip(&all.id) {
        *b &= u8::from(kept[usize::from(*id)]);
    }
    boxes
}
