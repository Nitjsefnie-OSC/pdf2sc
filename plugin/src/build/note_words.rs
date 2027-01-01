//! A note as its numbers, words, codes and signs, for the rules that say what its numbers are about (#383, other_notes.rs).
//! Provenance: original code.

#[derive(Clone, Debug, PartialEq)]
pub enum Piece {
    /// `12`, `.5`, `1/4`.
    Number(String),
    /// In capital letters: `DRILL`, `C'BORE`.
    Word(String),
    /// Letters with a number right behind them: `H7`, `A36`, `S235JR`, `X14.93`.
    Code(String),
    Sign(char),
}

/// What says how many, behind the number.
const MANY: &str = "HOLE HOLES PLACE PLACES PLCS PLC PL TIMES SLOT SLOTS SIDES ENDS REQD REQ'D REQUIRED PCS PIECES";

/// Whether this is one of the words of a list.
pub fn is_one(word: &str, list: &str) -> bool {
    list.split_whitespace().any(|w| w == word)
}

pub struct Pieces(pub Vec<Piece>);

impl Pieces {
    pub fn of(text: &str) -> Self {
        let all = text.to_uppercase().replace('\u{2019}', "'");
        let all: Vec<char> = all
            .chars()
            .map(|c| match c {
                '×' => 'X',
                '⌀' => 'Ø',
                '\u{2010}'..='\u{2015}' | '\u{2212}' => '-',
                c => c,
            })
            .collect();
        let digit = |i: usize| all.get(i).is_some_and(char::is_ascii_digit);
        let (mut out, mut i) = (Vec::new(), 0);
        while i < all.len() {
            let (from, c) = (i, all[i]);
            let text = |to: usize| all[from..to].iter().collect::<String>();
            if digit(i) || c == '.' && digit(i + 1) {
                while digit(i)
                    || ['.', ',', '/'].contains(all.get(i).unwrap_or(&' ')) && digit(i + 1)
                {
                    i += 1;
                }
                let own = text(i).replace(',', ".");
                // Nobody knows what 1.2.3 is.
                let one = own.matches(['.', '/']).count() < 2;
                out.push(if one {
                    Piece::Number(own)
                } else {
                    Piece::Word(own)
                });
            } else if c.is_alphabetic() && c != 'Ø' {
                while all
                    .get(i)
                    .is_some_and(|c| (c.is_alphabetic() && *c != 'Ø') || *c == '\'')
                {
                    i += 1;
                }
                // 2X45 has the sign between two sizes, and no code.
                let cross = text(i) == "X" && from > 0 && digit(from - 1);
                if !digit(i) || cross {
                    out.push(Piece::Word(text(i)));
                    continue;
                }
                let on = |c: Option<&char>| c.is_some_and(|c| c.is_alphanumeric() && *c != 'Ø');
                while on(all.get(i))
                    || all.get(i).is_some_and(|c| "./-".contains(*c)) && on(all.get(i + 1))
                {
                    i += 1;
                }
                out.push(Piece::Code(text(i)));
            } else {
                i += 1;
                if !c.is_whitespace() && !".,;()[]'".contains(c) {
                    out.push(Piece::Sign(c));
                }
            }
        }
        Self(out)
    }

    pub fn word(&self, i: usize) -> &str {
        match self.0.get(i) {
            Some(Piece::Word(w)) => w,
            _ => "",
        }
    }

    pub fn is_sign(&self, i: usize, signs: &str) -> bool {
        matches!(self.0.get(i), Some(Piece::Sign(c)) if signs.contains(*c))
    }

    pub fn number(&self, i: usize) -> Option<&str> {
        match self.0.get(i) {
            Some(Piece::Number(n)) => Some(n),
            _ => None,
        }
    }

    pub fn is_whole(&self, i: usize) -> bool {
        let whole = |n: &str| n.chars().all(|c| c.is_ascii_digit());
        self.number(i).is_some_and(whole)
    }

    /// The place before this one; one that is none for the first.
    pub fn before(&self, i: usize) -> usize {
        i.checked_sub(1).unwrap_or(usize::MAX)
    }

    /// The place behind a number and its unit.
    pub fn past(&self, i: usize) -> usize {
        let unit = ["MM", "IN", "INCH"].contains(&self.word(i + 1)) || self.is_sign(i + 1, "\"");
        i + 1 + usize::from(unit)
    }

    pub fn has(&self, words: &str) -> bool {
        (0..self.0.len()).any(|i| is_one(self.word(i), words))
    }

    /// Whether each word is in one of these lists, and each sign and each code is known too.
    pub fn only(&self, lists: &[&str], signs: &str, code: impl Fn(&str) -> bool) -> bool {
        self.0.iter().all(|p| match p {
            Piece::Number(_) => true,
            Piece::Word(w) => lists.iter().any(|some| is_one(w, some)),
            Piece::Code(c) => code(c),
            Piece::Sign(c) => signs.contains(*c),
        })
    }

    pub fn each_number(&self, is: impl Fn(usize) -> bool) -> bool {
        let mut all = (0..self.0.len()).filter(|i| self.number(*i).is_some());
        all.all(is)
    }

    /// Whether this number says how many: `4X`, `4 HOLES`. In `2 X 45` the two can be a length each, and `X 45` can be a place.
    pub fn is_count(&self, i: usize) -> bool {
        let few = self.is_whole(i) && self.number(i).is_some_and(|n| n.len() <= 2);
        let times = self.word(i + 1) == "X" && self.number(i + 2).is_none();
        few && (times || is_one(self.word(i + 1), MANY) || self.word(self.before(i)) == "QTY")
    }
}

#[cfg(test)]
mod tests {
    use super::Piece::{Code, Number, Sign, Word};
    use super::Pieces;

    #[test]
    fn a_note_in_its_pieces() {
        let w = |s: &str| Word(s.into());
        let n = |s: &str| Number(s.into());
        let c = |s: &str| Code(s.into());
        for (text, is) in [
            ("2x45°", vec![n("2"), w("X"), n("45"), Sign('°')]),
            (
                "4X Ø8,5H7 thru.",
                vec![n("4"), w("X"), Sign('Ø'), n("8.5"), c("H7"), w("THRU")],
            ),
            ("6061-T6", vec![n("6061"), Sign('-'), c("T6")]),
            (
                "X14.93 C'BORE 1/4",
                vec![c("X14.93"), w("C'BORE"), n("1/4")],
            ),
            ("ASME Y14.5-2018", vec![w("ASME"), c("Y14.5-2018")]),
        ] {
            assert_eq!(Pieces::of(text).0, is, "{text}");
        }
    }
}
