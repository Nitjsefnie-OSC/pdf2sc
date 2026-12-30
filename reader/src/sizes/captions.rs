//! Which text is the value of which label of a title block, near a general tolerance (#73). A label takes at most one value, the nearest
//! one that fits it, and a text goes to one label only. What stands between the two ends it, and no text goes to a label across the
//! line of the tolerance. All distances are compared in points.
//! Provenance: original code; the labels are those of `title.rs`.

use super::pattern::patterns;
use super::rows::{DATE, is_month};
use super::run::Run;
use super::title::is_label;
use super::understood::is_heading;

patterns! {
    /// Nothing but words that name a field: MATERIAL, DRAWN BY, SIZE DWG. NO. REV. One with its value has other words too.
    BARE = any_case(r"^(?:(?:DRAWING|DWG|DRG|PART|NO|NR|NUMBER|NUMMER|TITLE|NAME|DESCRIPTION|REV|REVISION|LEVEL|MATERIAL|MAT'?L|SPEC|SPECIFICATION|TYPE|SCALE|SHEET|OF|DRAWN|CHECKED|CHK|CHKD|APPROVED|APPROVALS?|APPR|APPD|BY|ENG|ENGR|ENGINEER|MFG|QA|Q\.A|DATE|FINISH|SURFACE|SIZE|WEIGHT|PROJECTION|DESIGNED|QTY|QUANTITY|COMPANY|SCHOOL|CAGE|CODE|NEXT|ASSY|ASSEMBLY|USED|ON|APPLICATION|HEAT|TREAT|TREATMENT|COMMENTS|SIGNATURES?|WERKSTOFF|BENENNUNG|BEZEICHNUNG|TITEL|ZEICHNUNGS?(?:NUMMER|NR)?|TEILE?(?:NUMMER|NR)?|SACH(?:NUMMER|NR)?|REVISIONSSTAND|MA(?:SS|ß)STAB|BLATT|DATUM|GEZ|GEPR|BEARB|NORM|GEWICHT|OBERFLÄCHE|FORMAT)(?![A-ZÄÖÜß])[ .,:/&#-]*)+$");
    COLON_AT_END = new(r":$");
    /// These speak of the sizes or say what to do: they have no value of this kind, also with a colon.
    NO_FIELD = any_case(r"^(?:(?:ALL )?DIM|(?:GENERAL )?TOL|UNLESS|DO NOT|INTERPRET|PROPRIETARY|REMOVE|BREAK|DEBUR|ALLGEMEINTOL|FREIMA|MA(?:SS|ß)E)");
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
    is_label(text) && !NO_FIELD.is(text) && (BARE.is(text) || COLON_AT_END.is(text))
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

/// How far the text stands from the label, in points: in the row behind it, or right below it.
fn away(label: &Run, text: &Run) -> Option<f64> {
    let (up, gap) = (label.y - text.y, text.x0 - label.x1);
    let size = text.size;
    if up.abs() < 0.5 * size && gap > -0.2 * size && gap < 10.0 * size {
        return Some(gap.max(0.0));
    }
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
    let mut pairs: Vec<(f64, usize, usize)> = Vec::new();
    for (l, label) in near.iter().filter(|n| is_caption(n.1)) {
        for (t, text) in near.iter().filter(|n| n.0 != *l) {
            let (from, to) = (&runs[*l], &runs[*t]);
            let Some(far) = away(from, to).filter(|_| fits(label, text)) else {
                continue;
            };
            // Each text of the page can stand between, also one that limits nothing: SCALE: 1:2.
            let mut all = runs.iter().enumerate();
            let is_apart = parts(from, to, value, true)
                || all.any(|(i, o)| {
                    i != *l && i != *t && from.same_way(o) && parts(from, to, o, false)
                });
            if !is_apart {
                pairs.push((far, *l, *t));
            }
        }
    }
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (mut labels, mut out) = (Vec::new(), Vec::new());
    for (_, label, text) in pairs {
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
