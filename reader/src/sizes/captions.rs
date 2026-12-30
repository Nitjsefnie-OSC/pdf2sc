//! Which text is the value of which label of a title block, near a general tolerance (#73). A label takes at most one value: one in its
//! row wins over one below it, whatever the distances, and of two alike the nearer one wins. A text goes to one label only. What stands
//! between the two ends it, and no text goes to a label across the line of the tolerance. All distances are compared in points.
//! Provenance: original code; the labels are those of `title.rs`.

use super::letters::tidy;
use super::pattern::patterns;
use super::rows::{DATE, is_month};
use super::run::Run;
use super::title::is_label;
use super::understood::is_heading;

patterns! {
    /// Nothing but words that name a field: MATERIAL, DRAWN BY, SIZE DWG. NO. REV. One with its value has other words too.
    BARE = any_case(r"^(?:(?:DRAWING|DWG|DRG|PART|NO|NR|NUMBER|NUMMER|TITLE|NAME|DESCRIPTION|REV|REVISION|LEVEL|MATERIAL|MAT'?L|SPEC|SPECIFICATION|TYPE|SCALE|SHEET|OF|DRAWN|CHECKED|CHK|CHKD|APPROVED|APPROVALS?|APPR|APPD|BY|ENG|ENGR|ENGINEER|MFG|QA|Q\.A|DATE|FINISH|SURFACE|SIZE|WEIGHT|PROJECTION|DESIGNED|QTY|QUANTITY|COMPANY|SCHOOL|CAGE|CODE|NEXT|ASSY|ASSEMBLY|USED|ON|APPLICATION|HEAT|TREAT|TREATMENT|COMMENTS|SIGNATURES?|WERKSTOFF|BENENNUNG|BEZEICHNUNG|TITEL|ZEICHNUNGS?(?:NUMMER|NR)?|TEILE?(?:NUMMER|NR)?|SACH(?:NUMMER|NR)?|REVISIONSSTAND|MA(?:SS|ß)STAB|BLATT|DATUM|GEZ|GEPR|BEARB|NORM|GEWICHT|OBERFLÄCHE|FORMAT)(?![A-ZÄÖÜß])[ .,:/&#-]*)+$");
    COLON_AT_END = new(r":$");
    /// These say what to do: they have no value of this kind, also with a colon.
    NO_FIELD = any_case(r"^(?:DO NOT|INTERPRET|PROPRIETARY|REMOVE|BREAK|DEBUR)");
    /// Begins with a word about sizes. Only when all of it is known does it limit nothing: not DIMENSIONS OF PINS.
    OF_SIZES = any_case(r"^(?:(?:ALL )?DIM|SIZE|(?:GENERAL )?TOL|UNLESS|ALLGEMEINTOL|FREIMA|MA(?:SS|ß)E)");
    /// The size of the paper: the bare label, also with the fields behind it in the same row (SIZE DWG. NO. REV), or its value.
    PAPER = any_case(r"^SIZE(?: (?:CAGE(?: CODE)?|(?:DWG|DRG|DRAWING|PART)\.? ?(?:NO|NUMBER)|REV(?:ISION)?|SCALE|SHEET|WEIGHT|DATE)\.?)* ?:?$|^SIZE ?:? ?[A-F]\d?$");
    /// Its value is a number, a letter or a date, and no words.
    CODED = any_case(r"^(?:REV|SCALE|SHEET|DATE|DATUM|WEIGHT|GEWICHT|SIZE|FORMAT|QTY|QUANTITY|CAGE|MA(?:SS|ß)STAB|BLATT)|(?:NO|NR|NUMBER|NUMMER|#)[ .:]*$");
    /// Words that such a value can have.
    IN_CODE = any_case(r"^(?:NONE|N/A|NTS|N\.T\.S\.?|NOT|TO|SCALE|FULL|HALF|SIZE|SEE|NOTE|AS|NOTED|SHOWN|LBS?|KGS?|GRAMS?|OHNE)\.?$");
    /// A material, though SHEET begins a field.
    SHEET_METAL = any_case(r"^SHEET METAL(?![A-Z])");
    LONG_WORD = any_case(r"^[^\d]*[A-ZÄÖÜ]{{3}}[^\d]*$");
}

/// Is it a label that has no value in its own text, and can have one beside or below it?
pub fn is_caption(text: &str) -> bool {
    is_label(text)
        && !NO_FIELD.is(text)
        && !is_of_sizes(text)
        && (BARE.is(text) || COLON_AT_END.is(text))
}

/// Does it speak of the sizes of the part, and not of the paper?
pub fn is_of_sizes(text: &str) -> bool {
    OF_SIZES.is(text) && !PAPER.is(text)
}

/// Can this text be the value of the label?
fn fits(label: &str, text: &str) -> bool {
    let is_other = is_label(text) && !SHEET_METAL.is(text);
    if text.contains('±') || is_other || is_heading(text) {
        return false;
    }
    let is_code = || {
        let mut words = text.split(' ');
        words.all(|w| IN_CODE.is(w) || !LONG_WORD.is(w))
    };
    !CODED.is(label) || DATE.is(text) || is_month(text) || is_code()
}

/// A text near the tolerance, by its number on the page.
pub type Near<'a> = (usize, &'a str);

/// So many letter heights behind its label a text is its value. One farther away can be, so the label takes none below it either.
const BESIDE: f64 = 10.0;
const FAR: f64 = 30.0;

/// How far behind the label the text stands in its row, in points.
fn beside(label: &Run, text: &Run) -> Option<f64> {
    let (up, gap) = (label.y - text.y, text.x0 - label.x1);
    let size = text.size;
    (up.abs() < 0.5 * size && gap > -0.2 * size && gap < FAR * size).then_some(gap.max(0.0))
}

/// How far right below the label the text stands, in points.
fn below(label: &Run, text: &Run) -> Option<f64> {
    let (up, size) = (label.y - text.y, text.size);
    let is_below = up > 0.5 * size && up < 2.6 * size;
    (is_below && (label.x0 - text.x0).abs() < size).then_some(up)
}

/// Does `o` stand between a label and a text? `line`: with its whole line, wherever it stands in it.
fn parts(label: &Run, text: &Run, o: &Run, line: bool) -> bool {
    let little = 0.3 * text.size;
    if (label.y - text.y).abs() < 0.5 * text.size {
        let in_row = (o.y - text.y).abs() < 0.5 * text.size;
        return in_row && o.x0 > label.x0 + little && o.x0 < text.x0 - little;
    }
    let is_over = o.x0 < label.x1.max(text.x1) && o.x1 > label.x0.min(text.x0);
    (line || is_over) && o.y < label.y - little && o.y > text.y + little
}

/// The texts that are the value of a label. `value`: the tolerance, that no label reaches across.
pub fn values_of(runs: &[Run], value: &Run, near: &[Near]) -> Vec<usize> {
    // Each text of the page can stand between, also one that limits nothing: SCALE: 1:2.
    let is_apart = |l: usize, t: usize| {
        let (from, to) = (&runs[l], &runs[t]);
        let is_between = |(i, o): (usize, &Run)| {
            i != l && i != t && from.same_way(o) && parts(from, to, o, false)
        };
        parts(from, to, value, true) || runs.iter().enumerate().any(is_between)
    };
    // Whether it stands below the label, and how far away.
    let mut pairs: Vec<(bool, f64, usize, usize)> = Vec::new();
    for (l, label) in near.iter().filter(|n| is_caption(n.1)) {
        let from = &runs[*l];
        // Also one that limits nothing is the value of its label.
        let has_its_own = runs.iter().enumerate().any(|(t, to)| {
            t != *l
                && from.same_way(to)
                && beside(from, to).is_some()
                && fits(label, &tidy(&to.text))
                && !is_apart(*l, t)
        });
        for (t, text) in near.iter().filter(|n| n.0 != *l) {
            let to = &runs[*t];
            let far = if has_its_own {
                beside(from, to).filter(|gap| *gap < BESIDE * to.size)
            } else {
                below(from, to)
            };
            if let Some(far) = far.filter(|_| fits(label, text) && !is_apart(*l, *t)) {
                pairs.push((!has_its_own, far, *l, *t));
            }
        }
    }
    pairs.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let (mut labels, mut out) = (Vec::new(), Vec::new());
    for (_, _, label, text) in pairs {
        if !labels.contains(&label) && !out.contains(&text) {
            labels.push(label);
            out.push(text);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{fits, is_caption};

    #[test]
    fn only_a_label_without_a_value_can_take_one() {
        for text in [
            "MATERIAL",
            "MATERIAL:",
            "DRAWN BY",
            "SIZE DWG. NO. REV",
            "FINISH",
            "SCALE",
            "SIZE",
            "SIZE:",
            "BENENNUNG",
        ] {
            assert!(is_caption(text), "{text}");
        }
        for text in [
            "MATERIAL: STEEL",
            "SCALE 1:1",
            "DO NOT SCALE DRAWING",
            "BREAK SHARP EDGES",
            "DRAWN BY J. DOE",
            "DIMENSIONS:",
            "SIZES OF PINS:",
            "SIZE OF PART",
            "PINS",
        ] {
            assert!(!is_caption(text), "{text}");
        }
    }

    #[test]
    fn a_value_fits_its_label() {
        for (label, text) in [
            ("MATERIAL", "BRONZE"),
            ("TITLE", "COVER PLATE"),
            ("SCALE", "1:2"),
            ("SCALE", "NONE"),
            ("DATE", "12 MARCH 2026"),
            ("DWG NO.", "ABC-1234"),
            ("REV", "B"),
        ] {
            assert!(fits(label, text), "{label}: {text}");
        }
        for (label, text) in [
            ("SCALE", "PINS"),
            ("REV", "PART 2"),
            ("DATE", "VIEW A"),
            ("MATERIAL", "FINISH"),
            ("MATERIAL", "HOLES ±0.1"),
            ("MATERIAL", "DIMENSIONS OF PINS"),
        ] {
            assert!(!fits(label, text), "{label}: {text}");
        }
    }
}
