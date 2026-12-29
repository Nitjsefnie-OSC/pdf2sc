//! Texts on a sheet that can say nothing about the shape: the name of a section, who drew it, the heads of the list of changes.
//! They are named nowhere (#188). What has a number or another word stays: better one text too many than a lost one. So the name of a
//! person is only taken for one with its first letter (J. DOE), or with the year in which the sheet was drawn: BY HAND FILING and
//! CHECKED BY GO GAUGE say how the part is made.
//! Provenance: original code; the words are those of the drawings in tests/.

use super::letters::tidy;
use super::pattern::patterns;

patterns! {
    /// SECTION A-A. With a scale behind it, it is no longer only a name.
    CAPTION = any_case(r"^(?:SECTION|VIEW|DETAIL|SCHNITT|ANSICHT|EINZELHEIT) [A-Z]{{1,2}}(?: ?- ?[A-Z]{{1,2}})?$");
    WHO = any_case(r"^(?:DRAWN|DRN|CHECKED|CHKD|APPROVED|DESIGNED) BY:?(?: (?:[A-Z]\. ?){{1,3}}[A-Z]+)?$");
    DRAWN = any_case(r"^(?:DRAWN|DRN|DESIGNED) BY:?(?: [A-Z.]+){{1,4}} (?:19|20)\d\d$");
    /// In a title block the word before it is often a field of its own. In a note, BY can go on from the row above.
    BY = any_case(r"^BY:?(?: (?:[A-Z]\. ?){{1,3}}[A-Z]+|(?: [A-Z.]+){{1,4}} (?:19|20)\d\d)$");
    HEAD = any_case(r"^(?:NOTES? ?:?|REVISIONS?|REVISION HISTORY|REV\.?|DESCRIPTION|DATE|APPROVED|[A-Z][.)])$");
}

/// `block`: it stands in the title block.
pub fn is_idle(text: &str, block: bool) -> bool {
    let text = tidy(text);
    CAPTION.is(&text)
        || WHO.is(&text)
        || DRAWN.is(&text)
        || HEAD.is(&text)
        || (block && BY.is(&text))
}

#[cfg(test)]
mod tests {
    use super::is_idle;

    #[test]
    fn a_name_and_who_drew_it_are_idle() {
        let all = [
            "SECTION A-A",
            "Detail B",
            "VIEW C - C",
            "DRAWN BY J. DOE 2026",
            "CHECKED BY",
            "CHECKED BY: J.D. DOE",
            "REVISIONS",
            "NOTES:",
            "A.",
        ];
        for text in all {
            assert!(is_idle(text, false), "{text}");
        }
        assert!(is_idle("BY A SCRIPT 2026", true));
        assert!(is_idle("BY J. DOE", true));
    }

    #[test]
    fn what_can_be_about_the_shape_is_not() {
        let all = [
            "SECTION A-A SCALE 2:1",
            "SECTION 2",
            "DETAIL HOLES",
            "70°",
            "BREAK ALL EDGES 1 X 45°",
            "BREAK SHARP EDGES",
            "DRAWN BY J. DOE. 2 HOLES",
            "BY 4 PLACES",
            "BY CASE HARDENING",
            "BY HAND FILING",
            "CHECKED BY GO GAUGE",
            "DRAWN BY COLD PROCESS",
            "THRU",
            "TYP",
            "BOTH SIDES",
            "1.",
            "5",
            "DEBURR",
        ];
        for text in all {
            assert!(!is_idle(text, true), "{text}");
        }
        assert!(!is_idle("BY HAND", false));
    }
}
