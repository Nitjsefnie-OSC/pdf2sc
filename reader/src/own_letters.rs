//! What a letter means when the PDF does not say it: the font inside the PDF often has a table of its own for that, and a sign of
//! drawings shows it by its shape (#188).
//! Provenance: original code. The table is `cmap` of the OpenType specification
//! (<https://learn.microsoft.com/typography/opentype/spec/cmap>), read by skrifa (MIT or Apache-2.0).

use crate::sign_shape::sign_of;
use hayro_interpret::font::OutlineGlyph;
use skrifa::{FontRef, MetadataProvider};
use std::collections::HashMap;

/// More than any font has: it can have 65535 shapes, and one shape can stand for a few letters.
const MOST_PAIRS: usize = 200_000;
const MOST_FONTS: usize = 64;
const MOST_SIGNS: usize = 4096;

/// One shape for a digit and for something else, such as 0 and O.
const EITHER: char = '\u{fffd}';

#[derive(Default)]
pub struct OwnLetters {
    fonts: HashMap<u128, HashMap<u32, char>>,
    signs: HashMap<(u128, u32), Option<char>>,
}

fn both(a: char, b: char) -> char {
    if a == EITHER || a.is_ascii_digit() != b.is_ascii_digit() {
        EITHER
    } else {
        // Such as a space and one that holds two words together, or A in two alphabets.
        a.min(b)
    }
}

/// The letters of a font by its shapes. The codes of a font of symbols are no letters: there an "n" can be a Ø.
fn letters(font: &[u8]) -> HashMap<u32, char> {
    let mut out = HashMap::new();
    let Ok(font) = FontRef::new(font) else {
        return out;
    };
    let table = font.charmap();
    if table.is_symbol() {
        return out;
    }
    for (code, shape) in table.mappings().take(MOST_PAIRS) {
        let private = (0xe000..=0xf8ff).contains(&code) || code >= 0xf_0000;
        let letter = char::from_u32(code).filter(|c| !c.is_control() && !private);
        if let Some(c) = letter.filter(|_| shape.to_u32() != 0) {
            out.entry(shape.to_u32())
                .and_modify(|known| *known = both(*known, c))
                .or_insert(c);
        }
    }
    out
}

impl OwnLetters {
    /// The shape comes first: a font of signs can have a table that calls its Ø an "n".
    pub fn letter(&mut self, glyph: &OutlineGlyph) -> Option<char> {
        let (font, shape) = (glyph.identifier().font_key(), glyph.glyph_id().to_u32());
        let sign = match self.signs.get(&(font, shape)) {
            Some(known) => *known,
            None => {
                let sign = sign_of(&glyph.outline());
                if self.signs.len() < MOST_SIGNS {
                    self.signs.insert((font, shape), sign);
                }
                sign
            }
        };
        if sign.is_some() {
            return sign;
        }
        if !self.fonts.contains_key(&font) {
            if self.fonts.len() >= MOST_FONTS {
                return None;
            }
            let own = glyph.font_data();
            let own = own.map_or_else(HashMap::new, |f| letters(f.data.as_ref().as_ref()));
            self.fonts.insert(font, own);
        }
        self.fonts.get(&font)?.get(&shape).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_shape_for_a_digit_and_a_letter_is_no_digit() {
        assert_eq!(both('O', '0'), EITHER);
        assert_eq!(both(both('l', '1'), 'I'), EITHER);
        assert_eq!(both('\u{a0}', ' '), ' ');
    }

    #[test]
    fn what_is_no_font_has_no_letters() {
        assert!(letters(b"").is_empty());
        assert!(letters(b"%!PS-AdobeFont").is_empty());
        assert!(letters(&[0, 1, 0, 0, 255, 255, 0, 0, 0, 0, 0, 0]).is_empty());
    }
}
