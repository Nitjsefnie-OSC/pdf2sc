//! Is 2x 60 two times 60, or 2 by 60 (#63)? The sheet itself has to show it: the length fits its dimension line with two arrows,
//! the number before it does not, and no shape on the sheet is as long as the one and as wide as the other, closed or open. Where a
//! picture can hold one (#88), nobody knows.
//! Provenance: port of `pointed` and `isCount` in `web/page/read-times.js`, of this repository.

use super::ground::Ground;
use super::join::Place;
use super::pairs::Pair;
use super::pattern::{Found, patterns};
use super::reading::Reading;
use super::scale::is_off;
use super::stepped::stepped;
use super::strip::{Strip, hides, shaped};
use std::cell::Cell;

/// Sizes that show how a sheet writes its numbers.
const FEW: usize = 4;
/// Lines and arcs looked at for all counts of a page: beyond that nothing is shown to be a count.
const MOST: usize = 1_500_000;

patterns! {
    ZEROS = new(r"[.,]0+(?!\d)");
    WHOLE = new(r"^[ØR]?\d+(?!\d|[.,/]| \d)");
    BEHIND_POINT = new(r#"^[ØR]?\d*[.,](\d+)(?: ?(?:mm|in|"))?$"#);
    WITH_POINT = new(r"\d[.,]\d|^[.,]\d");
}

/// How the sheet writes its sizes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Written {
    /// Its whole ones with a point, 2.00, and none without: then a 2 is no size.
    Whole,
    /// All with the same number of digits, also with a 0 at the end: a 2 would be 2.000 (#95).
    Zeros,
    Other,
}

fn written<'a>(sizes: impl Iterator<Item = &'a Reading>) -> Written {
    let texts: Vec<&str> = sizes
        .filter(|m| m.is_plain())
        .map(|m| m.text.as_str())
        .collect();
    if texts.iter().any(|t| ZEROS.is(t)) && !texts.iter().any(|t| WHOLE.is(t)) {
        return Written::Whole;
    }
    let part = |t: &&str| BEHIND_POINT.find(t).and_then(|f: Found| f.group(1));
    let digits: Option<Vec<String>> = texts.iter().map(part).collect();
    let same = digits.is_some_and(|d| {
        d.len() >= FEW
            && d.iter().all(|x| x.len() == d[0].len())
            && d.iter().any(|x| x.ends_with('0'))
    });
    if same { Written::Zeros } else { Written::Other }
}

/// What a page shows about the counts of its sizes.
pub struct Counts<'a> {
    ground: &'a Ground,
    pairs: &'a [Pair],
    per_point: Option<f64>,
    written: Written,
    looked: Cell<usize>,
}

impl<'a> Counts<'a> {
    pub fn new<'b>(
        ground: &'a Ground,
        pairs: &'a [Pair],
        per_point: Option<f64>,
        sizes: impl Iterator<Item = &'b Reading>,
    ) -> Self {
        Self {
            ground,
            pairs,
            per_point,
            written: written(sizes),
            looked: Cell::new(0),
        }
    }

    /// Is the number before the X of this size surely a count?
    pub fn is_count(&self, main: &Reading, place: &Place) -> bool {
        let pair = place.pair.filter(|_| place.circle.is_none());
        let (Some(either), Some(pair), Some(scale), Some(value)) =
            (&main.either, pair, self.per_point, main.value)
        else {
            return false;
        };
        let d = &self.pairs[pair];
        let n = f64::from(either.n);
        if is_off(value, d.long, scale) || !is_off(n, d.long, scale) {
            return false;
        }
        let written = if WITH_POINT.is(&main.text) {
            self.written
        } else {
            Written::Other
        };
        if written == Written::Whole {
            return true;
        }
        if (either.apart && written == Written::Other) || self.looked.get() > MOST {
            return false;
        }
        let strip = Strip::new(self.ground, d);
        let looked = strip.all.len() + strip.sides.len();
        self.looked.set(self.looked.get() + looked);
        // Zeros show less than a whole size with its point: a drawn slot of just these two sides is still asked about.
        !hides(&strip, n / scale)
            && !shaped(&strip, n / scale)
            && (written == Written::Zeros || !stepped(&strip, n / scale, self.pairs))
    }
}
