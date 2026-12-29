//! Why no size was found on a sheet. It is a picture, its letters are drawn as lines, or its texts are not understood: a person has
//! to do something else for each of them (#187).
//! Provenance: original code; when the letters are looked for, and when a picture on a part of the page is the drawing, are the
//! rules of `isDrawn` and `isPicture` in `web/page/read-drawn.js`.

use super::alone::are_alone;
use super::drawn::letters_drawn;
use super::letters::strange;
use super::unsaid::shown;
use super::{Size, Sizes};
use crate::Page;

/// So much of the page has to be one picture: a logo is smaller.
const PICTURE: f64 = 0.5;
/// So much, when no number of the page stands at a line: a drawing in a book.
const PART: f64 = 0.1;
/// Texts: with more of them the sheet says enough by itself.
const FEW: usize = 60;
/// So many texts are named.
const MOST: usize = 6;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoSizes {
    /// A scan or a photo, perhaps with a frame drawn around it.
    Picture,
    /// The drawing is a picture among real words.
    PartPicture,
    /// Its numbers are strokes or filled shapes.
    Drawn,
    /// The texts that have a number, a few of them. `strange`: the file does not say which letters some of its signs are.
    NotUnderstood { texts: Vec<String>, strange: bool },
    /// The only numbers stand away from each line, as the number of a page does: a few of them.
    Alone { texts: Vec<String> },
    /// There is nothing on it that a size could be.
    Nothing,
}

impl Page {
    /// None: a size stands at a line, or there are sizes and nothing says that the others are missing.
    pub fn no_sizes(&self, sizes: &Sizes) -> Option<NoSizes> {
        // "4X ØD THRU" at a circle is a size that nobody can use.
        let per_point = sizes.scale.per_point.or(sizes.scale.per_words);
        let has_number = |s: &&Size| s.likelier(per_point).is_some();
        let read: Vec<&Size> = sizes.sizes.iter().filter(has_number).collect();
        if read.iter().any(|s| !s.points.is_empty()) {
            return None;
        }
        if self.pictured > PICTURE {
            return Some(NoSizes::Picture);
        }
        if self.texts.len() < FEW && letters_drawn(self) {
            return Some(NoSizes::Drawn);
        }
        let alone = !read.is_empty() && are_alone(self, sizes, &read);
        if self.pictured > PART && (read.is_empty() || alone) {
            return Some(NoSizes::PartPicture);
        }
        if alone {
            let texts = read.iter().take(MOST).map(|s| shown(&s.text)).collect();
            return Some(NoSizes::Alone { texts });
        }
        if !read.is_empty() {
            return None;
        }
        if self.texts.is_empty() {
            return Some(NoSizes::Nothing);
        }
        let number = |t: &&str| t.contains(|c: char| c.is_numeric());
        let all = self.texts.iter().map(|t| t.text.as_str());
        Some(NoSizes::NotUnderstood {
            texts: all.clone().filter(number).take(MOST).map(shown).collect(),
            strange: all.clone().any(strange),
        })
    }
}
