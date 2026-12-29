//! What limits a general tolerance to some sizes: a range (OVER 100 MM), another value, a kind of feature or a material, in the lines
//! around it. Which sizes are meant is not worked out: the drawing asks.
//! Provenance: port of `web/page/read-limited.js`, of this repository.

use super::letters::tidy;
use super::pattern::patterns;
use super::run::Run;
use super::value::plain;

const NO: &str = "(?<![A-ZÄÖÜß])";
const END: &str = "(?![A-ZÄÖÜß])";
const BOUND: &str = r"(\d+(?:[.,]\d+)?)";
const UNIT: &str = r#"(?: ?(?:MM|IN(?:CH(?:ES)?)?\.?|"))?"#;
const FINE: &str = "(?:R[AZ]|RMS|AA)";

patterns! {
    RANGE = any_case(r"{NO}(?:OVER|UP TO|UNDER|ABOVE|BELOW|BEYOND|BETWEEN|EXCEEDS?|EXCEEDING|(?:LESS|MORE) THAN|(?:GREAT|LARG|SMALL|LONG|SHORT)ER|INCL(?:USIVE)?|ÜBER|UNTER|BIS|AB){END}");
    SIGNS = any_case(r"[<>≤≥]|\d.*\b(?:MAX|MIN)\b");
    /// A whole range line, with its name or without. THRU needs both bounds: a hole marked just THRU is no range.
    SPAN = any_case(r"^\(?(?:(?:SIZES?|DIMENSIONS?|LENGTHS?) )?{BOUND}(?: ?(?:-|TO|THRU|THROUGH|\.{{2,3}}) ?{BOUND}{UNIT}|{UNIT} AND (?:MORE|UP))\)?$");
    PART = any_case(r"{NO}(?:HOLES?|BORES?|SHAFTS?|SLOTS?|THREADS?|KEYWAYS?|CASTINGS?|FORGINGS?|WELD(?:S|ED|MENTS?)?|MACHINED|CAST|SURFACES?|ONLY|BOHRUNG(?:EN)?|WELLEN?|STEEL|ALUMIN(?:I?UM)|BRASS|BRONZE|COPPER|TITANIUM|IRON|PLASTICS?|WOOD|SHEET METAL|STAHL|MESSING|KUNSTSTOFF){END}");
    /// Another field of the title block, or a surface: the lines of the tolerance end here.
    OTHER = any_case(r"^(?:MATERIAL|MAT'?L|WERKSTOFF|FINISH|OBERFL|PLATING|COATING|HEAT TREAT|TITLE|DWG|DRAWING (?:NO|NUMBER|TITLE)|PART (?:NO|NUMBER|NAME)|REV|SCALE|SHEET(?! METAL)|DATE|DRAWN|CHECKED|APPR|WEIGHT|BENENNUNG|MA(?:SS|ß)STAB)");
    /// How rough a surface may be, as a line of its own: SURFACES 63 RA UNLESS OTHERWISE NOTED. It says nothing about a length.
    ROUGH = any_case(r"^(?:\d{{1,2}}[.)] )?(?:(?:ALL|MACHINED|OTHER) )*(?=.*(?:{FINE}|FINISH|ROUGHNESS|TEXTURE)\b)(?:SURFACES?|(?:SURFACE )?(?:FINISH|ROUGHNESS|TEXTURE))(?: (?:FINISH|ROUGHNESS|TEXTURE))?(?: (?:TO BE|IS|ARE))?[ :=]*(?:{FINE} ?)?\d+(?:[.,]\d+)? ?(?:[µμ] ?(?:M|IN)\.?|MICRO ?-?INCH(?:ES)?|MICRONS?)? ?{FINE}?(?: MAX\.?| OR BETTER)?(?:,? UNLESS OTHERWISE (?:NOTED|SPECIFIED|STATED|SHOWN|INDICATED))?\.?$");
    /// A note of its own begins.
    NUMBERED = new(r"^\d{{1,2}}[.)] ");
}

const LINES: usize = 12;
/// Of the nearest texts: a page can hold thousands on one place.
const MOST: usize = 150;

pub fn is_range(text: &str) -> bool {
    let is_span = || {
        let Some(m) = SPAN.find(text) else {
            return false;
        };
        let bound = |i: usize| m.group(i).and_then(|n| plain(&n));
        bound(2).is_none_or(|to| bound(1).is_some_and(|from| from < to))
    };
    RANGE.is(text) || SIGNS.is(text) || is_span()
}

/// A text near the tolerance. `field`: another field begins; `first`: a note with its number begins.
struct Line {
    id: usize,
    text: String,
    field: bool,
    first: bool,
}

impl Line {
    fn of(id: usize, r: &Run) -> Self {
        let text = tidy(&r.text);
        Self {
            id,
            field: OTHER.is(&text),
            first: NUMBERED.is(&text),
            text,
        }
    }
}

/// The texts of the page that can limit a value: `texts` those that can, `values` the ones with a ± that was not taken.
pub struct Around<'a> {
    pub runs: &'a [Run],
    pub texts: Vec<usize>,
    pub values: Vec<usize>,
    /// Is it a size of the drawing, whose words speak of itself?
    pub is_size: Vec<bool>,
}

impl Around<'_> {
    fn says(&self, r: &Run, n: &Line, close: bool) -> bool {
        let ratio = self.runs[n.id].size / r.size;
        !n.field
            && !ROUGH.is(&n.text)
            && (is_range(&n.text)
                || self.values.contains(&n.id)
                || (close
                    && !self.is_size[n.id]
                    && ratio.max(1.0 / ratio) < 1.3
                    && PART.is(&n.text)))
    }

    /// The text that limits the value at `i`.
    pub fn limit_of(&self, i: usize) -> Option<usize> {
        let r = &self.runs[i];
        let aside = |o: &Run| (o.x0 - r.x1).max(r.x0 - o.x1);
        let far = |o: &Run| (o.y - r.y).abs() + aside(o).max(0.0);
        let mut ids: Vec<usize> = self.texts.iter().copied().filter(|k| *k != i).collect();
        ids.retain(|k| {
            let o = &self.runs[*k];
            far(o) < 2.6 * LINES as f64 * r.size && r.same_way(o)
        });
        ids.sort_by(|a, b| far(&self.runs[*a]).total_cmp(&far(&self.runs[*b])));
        ids.truncate(MOST);
        let near: Vec<Line> = ids.iter().map(|k| Line::of(*k, &self.runs[*k])).collect();
        let beside = near.iter().find(|n| {
            let o = &self.runs[n.id];
            (o.y - r.y).abs() < 0.5 * r.size
                && aside(o) < 15.0 * r.size
                && self.says(r, n, aside(o) < 4.0 * r.size)
        });
        if let Some(n) = beside {
            return Some(n.id);
        }
        let own = Line::of(i, r);
        self.in_lines(r, &own, &near, true)
            .or_else(|| self.in_lines(r, &own, &near, false))
    }

    /// Line by line, up or down, as long as they follow each other closely. Another field or note right there ends them, also when
    /// what stands behind it is still near. The number of the own note stands in its first line: nothing above it counts.
    fn in_lines(&self, r: &Run, own: &Line, near: &[Line], up: bool) -> Option<usize> {
        let gap = |n: &Line, a: &Line| {
            let (n, a) = (&self.runs[n.id], &self.runs[a.id]);
            (if up { n.y - a.y } else { a.y - n.y }) / a.size
        };
        let next = |n: &Line, a: &Line, wide: f64| {
            let (o, b) = (&self.runs[n.id], &self.runs[a.id]);
            (0.5..2.6).contains(&gap(n, a))
                && gap(n, a) > 0.5
                && o.x0 < b.x1 + wide * b.size
                && o.x1 > b.x0 - wide * b.size
        };
        let mut row = vec![own];
        for i in 0..LINES {
            row.retain(|a| !up || !a.first);
            let from: Vec<(&Line, f64)> = row
                .iter()
                .map(|a| {
                    let ends = near.iter();
                    let ends = ends.filter(|n| (n.field || n.first) && next(n, a, 0.0));
                    (*a, ends.map(|n| gap(n, a)).fold(2.6, f64::min))
                })
                .collect();
            let follows = |n: &&Line| {
                !row.iter().any(|a| a.id == n.id)
                    && !n.field
                    && (up || !n.first)
                    && from
                        .iter()
                        .any(|(a, end)| next(n, a, 2.0) && gap(n, a) <= end + 0.3)
            };
            let here: Vec<&Line> = near.iter().filter(follows).collect();
            if let Some(n) = here.iter().find(|n| self.says(r, n, i == 0)) {
                return Some(n.id);
            }
            if here.is_empty() {
                break;
            }
            row = here;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::{ROUGH, is_range};

    #[test]
    fn a_range_is_known_by_its_words_or_its_bounds() {
        for text in [
            "OVER 100 MM",
            "6 - 30",
            "0 TO 6 IN",
            "Ø > 10",
            "UP TO 24",
            "120 AND UP",
        ] {
            assert!(is_range(text), "{text}");
        }
        for text in ["30 - 6", "THRU", "±0.1", "ANGLES"] {
            assert!(!is_range(text), "{text}");
        }
    }

    #[test]
    fn the_roughness_of_a_surface_is_no_limit() {
        assert!(ROUGH.is("SURFACES 63 RA UNLESS OTHERWISE NOTED"));
        assert!(ROUGH.is("SURFACE FINISH 32"));
        assert!(!ROUGH.is("MACHINED SURFACES ±.1") && !ROUGH.is("ON SURFACES 63 RA"));
    }
}
