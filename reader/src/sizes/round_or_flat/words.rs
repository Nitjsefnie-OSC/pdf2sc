//! What the words of a sheet say about the part: turned, or flat.
//! Provenance: original code; the words are common practice.

use super::super::letters::{tidy, upper};
use super::super::pattern::patterns;

patterns! {
    ROUND = new(r"\bTURN(?:ED|ING)?\b(?! ?(?:OVER|SHEET|PAGE|TO|THE|OF)\b)|\bLATHE\b|\b(?:ROUND|RD\.?|RND\.?) ?(?:BAR|ROD|STOCK)\b|\bBAR\b|\b(?:ROD|STOCK) ?Ø|Ø ?[\d.,/ ]+ ?(?:ROD|STOCK)\b");
    /// 1/4 TURN is a movement.
    MOVED = new(r"[\d/] ?TURNS?\b");
    FLAT = new(r"\b(?:FLAT|SQ\.?|SQUARE|HEX\.?|HEXAGON(?:AL)?|RECT\w*\.?|ANGLE) ?(?:BAR|STOCK|ROD)\b|\bTHK\b|\bTHICK(?:NESS)?\b|\bPLATE\b|\bSHEET (?:METAL|STEEL)\b|\bBAR ?[\d.,/]+ ?[X×] ?[\d.,/]+|[\d.,/]+ ?[X×] ?[\d.,/]+ ?BAR\b");
    /// A coat has a thickness too, and is a plate in another sense.
    COAT = new(r"\b(?:PLATED|PLATING|COAT(?:ED|ING)?|CHROM\w*|NICKEL|ZINC|CADMIUM|ANODI\w*|CASE)\b");
    /// The size itself says that it is none across a round.
    NOT_ROUND = new(r"\b(?:HEX\w*|SQ|SQUARE|FLATS?|A/F|AF|THK|THICK\w*|WIDE|WIDTH|LG|LONG|HIGH|DEEP|KEY\w*|SLOT\w*|CHAM\w*)\b|°");
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Words {
    pub round: bool,
    pub flat: bool,
}

pub fn words_of<'a>(texts: impl Iterator<Item = &'a str>) -> Words {
    let mut out = Words::default();
    for text in texts {
        let up = upper(&tidy(text));
        if COAT.is(&up) {
            continue;
        }
        let flat = FLAT.is(&up);
        out.flat |= flat;
        out.round |= !flat && ROUND.is(&up) && !MOVED.is(&up);
    }
    out
}

pub fn is_not_round(said: &str) -> bool {
    NOT_ROUND.is(&upper(&tidy(said)))
}

#[cfg(test)]
mod tests {
    use super::{Words, words_of};

    #[test]
    fn words_say_round_or_flat() {
        let says = |text: &str| words_of([text].into_iter());
        for text in [
            "TURN ALL OVER",
            "ROUND BAR",
            "Turned",
            "BAR \u{d8}40",
            "STEEL BAR",
        ] {
            assert_eq!(
                says(text),
                Words {
                    round: true,
                    flat: false
                },
                "{text}"
            );
        }
        for text in [
            "FLAT BAR 6 X 30",
            "1/4 THICK",
            "6 THK",
            "BASE PLATE",
            "BAR 10 X 40",
        ] {
            assert_eq!(
                says(text),
                Words {
                    round: false,
                    flat: true
                },
                "{text}"
            );
        }
        for text in [
            "TURN OVER",
            "1/4 TURN",
            "NICKEL PLATE .001 THICK",
            "BARREL",
            "STEEL",
        ] {
            assert_eq!(says(text), Words::default(), "{text}");
        }
    }
}
