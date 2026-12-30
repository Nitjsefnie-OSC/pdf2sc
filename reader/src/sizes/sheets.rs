//! Which one of several sheets this is, when a text says so (#301): SHEET 1 OF 2. What the others show can change the part.
//! Provenance: original code; that a title block names its sheet and how many there are is common practice.

use super::areas::Why;
use super::letters::tidy;
use super::pattern::patterns;
use super::{Left, Sizes};

patterns! {
    /// Also inside of a longer text: DWG 4711 SHEET 1 OF 2 REV B.
    SAID = any_case(r"\b(?:SHEET|SHT|SH|PAGE|PG|BLATT|SEITE)\b[.:]? ?(?:(?:NO|NR)\b[.:]? ?)?(\d{{1,3}}) ?(?:OF|VON) ?(\d{{1,3}})(?!\d|[.,/]\d)");
    /// With a slash only when nothing else is there: SHEET 1/4 THK is a plate.
    SLASH = any_case(r"^(?:SHEET|SHT|PAGE|PG|BLATT|SEITE)\b[.:]? ?(\d{{1,3}}) ?/ ?(\d{{1,3}})$");
    /// Its label is another text.
    BARE = any_case(r"^(\d{{1,3}}) ?(?:OF|VON) ?(\d{{1,3}})(?: SHEETS?)?$");
    LABEL = any_case(r"^(?:SHEET|SHT|PAGE|PG|BLATT|SEITE)\b[.:]?(?: ?(?:NO|NR)\b[.:]?)?$");
}

/// Its number, and how many there are.
fn said(left: &Left, has_label: bool) -> Option<[u32; 2]> {
    let text = tidy(&left.text);
    let bare = || {
        let is_one = has_label || left.why == Why::Title;
        BARE.find(&text).filter(|_| is_one)
    };
    let found = SAID.find(&text).or_else(|| SLASH.find(&text));
    let found = found.or_else(bare)?;
    let number = |i: usize| found.group(i)?.parse().ok();
    Some([number(1)?, number(2)?])
}

impl Sizes {
    /// The number of this sheet and how many the drawing has, when that is more than one. Where two texts differ, the one with more
    /// sheets counts, and of these the one in the title block.
    pub fn of_sheets(&self) -> Option<[u32; 2]> {
        let has_label = self.left.iter().any(|l| LABEL.is(&tidy(&l.text)));
        let all = self.left.iter().filter_map(|l| {
            let [number, of] = said(l, has_label)?;
            Some((of, l.why == Why::Title, number))
        });
        let (of, _, number) = all.filter(|s| s.0 > 1).max_by_key(|s| (s.0, s.1))?;
        Some([number, of])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn left(text: &str, why: Why) -> Left {
        Left {
            text: text.into(),
            why,
            corners: [[0.0; 2]; 4],
            used: false,
        }
    }

    #[test]
    fn a_text_says_which_sheet_it_is() {
        for (text, is) in [
            ("SHEET 1 OF 2", Some([1, 2])),
            ("Sheet: 2 of 12", Some([2, 12])),
            ("SHT. 1 OF 3", Some([1, 3])),
            ("SH 1 OF 2", Some([1, 2])),
            ("SHEET NO. 1 OF 2", Some([1, 2])),
            ("BLATT 1 VON 4", Some([1, 4])),
            ("DWG 4711 SHEET 1 OF 2 REV B", Some([1, 2])),
            ("SHEET 1/2", Some([1, 2])),
            ("SHEET 1 OF 1", Some([1, 1])),
            ("STEEL SHEET 1/4 THK", None),
            ("SHEET 1/4 THK", None),
            ("SHEET 2", None),
            ("1 OF 2 HOLES", None),
            ("1 OF 2", None),
        ] {
            assert_eq!(said(&left(text, Why::Note), false), is, "{text}");
        }
    }

    #[test]
    fn a_number_alone_needs_its_label_or_the_title_block() {
        let is = Some([1, 2]);
        assert_eq!(said(&left("1 OF 2", Why::Title), false), is);
        assert_eq!(said(&left("1 OF 2", Why::Note), true), is);
        for text in ["SHEET", "SHEET:", "SHEET NO.", "Blatt"] {
            assert!(LABEL.is(text), "{text}");
        }
        assert!(!LABEL.is("SHEET METAL"));
    }
}
