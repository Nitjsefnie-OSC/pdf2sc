//! What a person has to know about a size that was read from a picture.
//! Provenance: port of the plain part of `web/page/scan-doubt.js`, of this repository.

use super::Size;
use super::doubt::Doubt;
use super::geometry::box_of;
use crate::scan::Doubtful;

/// So many signs of one text are named.
const MOST: usize = 3;

/// The signs of its text that were not clear.
pub fn unclear(size: &mut Size, signs: &[Doubtful]) {
    let [x0, y0, x1, y1] = box_of(&size.corners);
    let on = |d: &&Doubtful| (x0..=x1).contains(&d.at[0]) && (y0..=y1).contains(&d.at[1]);
    let all = signs.iter().filter(on);
    let mut out: Vec<Doubt> = all.map(|d| Doubt::Sign(d.sign, d.other)).collect();
    out.dedup();
    size.doubts.extend(out.into_iter().take(MOST));
}

/// A bare number on a picture that stands at no line can be a mark, a part of the frame or no number at all.
pub fn is_loose(points: usize, text: &str) -> bool {
    points == 0
        && text
            .chars()
            .all(|c| c.is_ascii_digit() || " .,-".contains(c))
}
