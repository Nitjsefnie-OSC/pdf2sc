//! How many sheets belong together, and which one this is: SHEET 1 OF 2 in the title block, or a note that points to another
//! sheet. A part can go on, on a sheet that nobody has read.
//! Provenance: original code (#311); the forms are plain shop use, those of tests/meaning/sheets/rows/sheets-parts.txt.

use super::{Fact, SheetsSaid, Sure};
use crate::sizes::Sizes;
use crate::sizes::letters::tidy;
use crate::sizes::pattern::patterns;

patterns! {
    /// SHEET 1 OF 2, SH 1 OF 4, SHEET 1/2, PAGE 2 OF 2, BLATT 1 VON 2. The stroke is no fraction of an inch behind such a word.
    NUMBERED = any_case(r"^(?:SHEET|SHT|SH|PAGE|PG|BLATT|BL)\b[.:]? ?(?:NO\b\.? ?)?(\d{{1,3}}) ?(?:OF|VON|/) ?(\d{{1,3}})$");
    /// 1 OF 2 without the word: most often the sheet, but it can count something else.
    BARE = any_case(r"^(\d{{1,3}}) (?:OF|VON) (\d{{1,3}})$");
    /// CONTINUED ON SHEET 2, SEE SHEET 2 FOR DETAIL A: there is such a sheet.
    POINTS = any_case(r"\b(?:CONT(?:INUED|'?D)?\b\.?|SEE|REFER TO|SIEHE|FORTSETZUNG|WEITER)(?: ON| AUF)? (?:SHEET|SHT|SH|PAGE|BLATT)\b\.? ?(\d{{1,3}})\b");
}

/// This sheet and how many there are, when the two numbers can be that.
fn pair(text: &str, of: &crate::sizes::pattern::Pattern) -> Option<[u32; 2]> {
    let found = of.find(text)?;
    let this: u32 = found.group(1)?.parse().ok()?;
    let all: u32 = found.group(2)?.parse().ok()?;
    (this >= 1 && this <= all).then_some([this, all])
}

pub fn sheets(sizes: &Sizes) -> Fact<SheetsSaid> {
    let (mut numbered, mut bare, mut pointed) = (Vec::new(), Vec::new(), Vec::new());
    let (mut by, mut by_bare) = (Vec::new(), Vec::new());
    for text in sizes.left.iter().map(|l| tidy(&l.text)) {
        if let Some(both) = pair(&text, &NUMBERED) {
            numbered.push(both);
            by.push(text);
        } else if let Some(both) = pair(&text, &BARE) {
            bare.push(both);
            by_bare.push(text);
        } else if let Some(n) = POINTS
            .find(&text)
            .and_then(|f| f.group(1)?.parse::<u32>().ok())
        {
            pointed.push(n.max(2));
            by.push(text);
        }
    }
    numbered.dedup();
    bare.dedup();
    let far = pointed.iter().copied().max();
    let said = |this: Option<u32>, of: u32, at_least: bool| SheetsSaid { this, of, at_least };
    match (&numbered[..], &bare[..], far) {
        ([[this, of]], _, far) if far.is_none_or(|n| n <= *of) => Fact::new(
            Some(said(Some(*this), *of, false)),
            Sure::Sure,
            by,
            "the sheet counts itself",
        ),
        ([], [[this, of]], None) => Fact::new(
            Some(said(Some(*this), *of, false)),
            Sure::Marked,
            by_bare,
            "two numbers without the word for a sheet: they can count something else",
        ),
        ([], _, Some(n)) => Fact::new(
            Some(said(None, n, true)),
            Sure::Sure,
            by,
            "a note points to another sheet",
        ),
        ([], [], None) => Fact::unsaid("no text counts the sheets"),
        _ => Fact::new(
            None,
            Sure::Asked,
            [by, by_bare].concat(),
            "the sheet counts its sheets in more than one way",
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::{BARE, NUMBERED, POINTS, pair};

    #[test]
    fn a_sheet_counts_itself_in_these_ways() {
        for (text, both) in [
            ("SHEET 1 OF 2", [1, 2]),
            ("SH 1 OF 4", [1, 4]),
            ("SHEET 1/2", [1, 2]),
            ("PAGE 2 OF 2", [2, 2]),
            ("BLATT 1 VON 2", [1, 2]),
            ("SHEET: 3 OF 12", [3, 12]),
        ] {
            assert_eq!(pair(text, &NUMBERED), Some(both), "{text}");
        }
        for text in [
            "SHEET 3 OF 2",
            "SHEET METAL 1/2",
            "PART 1 OF 2",
            "1/2",
            "SHEET 0 OF 1",
        ] {
            assert_eq!(pair(text, &NUMBERED), None, "{text}");
            assert_eq!(pair(text, &BARE), None, "{text}");
        }
        assert_eq!(pair("1 OF 2", &BARE), Some([1, 2]));
        assert!(POINTS.is("SEE SHEET 2 FOR DETAIL A") && POINTS.is("CONTINUED ON SHEET 2"));
        assert!(!POINTS.is("SEE NOTE 2") && !POINTS.is("SHEET 2"));
    }
}
