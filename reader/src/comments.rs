//! What lies on the page and does not belong to it: comments, stamps, form fields. They can be a correction of a size.
//! Provenance: port of `commentsOf` in `web/page/content.js`, of this repository; the keys are those of ISO 32000-1, 12.5.2.

use crate::shapes::Point;
use hayro_interpret::hayro_syntax::object::dict::keys::{ANNOTS, CONTENTS, RECT, SUBTYPE};
use hayro_interpret::hayro_syntax::object::{Array, Dict, Name, Rect, String as PdfString};
use hayro_interpret::kurbo::{Affine, Point as At};

/// More are not looked at: no drawing has so many.
const MOST: usize = 2000;
const HIDDEN: i32 = 2;

#[derive(Clone, Debug, PartialEq)]
pub struct Comment {
    pub text: String,
    /// On the page as it is shown, y down.
    pub corners: [Point; 4],
}

/// A text of a PDF: UTF-16 or UTF-8 with its mark in front, else one byte for a letter.
fn text_of(bytes: &[u8]) -> String {
    if let Some(rest) = bytes.strip_prefix(&[0xfe, 0xff]) {
        let (pairs, _) = rest.as_chunks::<2>();
        let units: Vec<u16> = pairs.iter().map(|p| u16::from_be_bytes(*p)).collect();
        String::from_utf16_lossy(&units)
    } else if let Some(rest) = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]) {
        String::from_utf8_lossy(rest).into_owned()
    } else {
        bytes.iter().map(|b| char::from(*b)).collect()
    }
}

/// `start`: from the places of the file to those of the page. Links have nothing to say. Also how many comments are left out: those
/// after the first ones, and those whose place cannot be read.
pub fn comments_of(page: &Dict<'_>, start: Affine) -> (Vec<Comment>, usize) {
    let Some(all) = page.get::<Array<'_>>(ANNOTS) else {
        return (Vec::new(), 0);
    };
    let says = |a: &Dict<'_>| {
        let kind = a.get::<Name<'_>>(SUBTYPE);
        let kind = kind.as_ref().map_or("", |k| k.as_str());
        let flags = a.get::<i32>(b"F").unwrap_or(0);
        !["Link", "Popup"].contains(&kind) && flags & HIDDEN == 0
    };
    let read = |a: Dict<'_>| {
        let kind = a.get::<Name<'_>>(SUBTYPE);
        let kind = kind.as_ref().map_or("", |k| k.as_str());
        let r = a.get::<Rect>(RECT)?;
        let corners = [(r.x0, r.y0), (r.x1, r.y0), (r.x1, r.y1), (r.x0, r.y1)].map(|(x, y)| {
            let p = start * At::new(x, y);
            [p.x, p.y]
        });
        let said = [CONTENTS, b"V"].into_iter().find_map(|key| {
            let bytes = a.get::<PdfString<'_>>(key)?;
            let text = text_of(bytes.as_bytes()).trim().to_string();
            (!text.is_empty()).then_some(text)
        });
        let text = said.unwrap_or_else(|| format!("({kind})"));
        corners
            .iter()
            .flatten()
            .all(|v| v.is_finite())
            .then_some(Comment { text, corners })
    };
    let (mut out, mut left) = (Vec::new(), 0);
    for a in all.iter::<Dict<'_>>().filter(says) {
        match read(a).filter(|_| out.len() < MOST) {
            Some(comment) => out.push(comment),
            None => left += 1,
        }
    }
    (out, left)
}
