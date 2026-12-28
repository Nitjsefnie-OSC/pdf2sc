//! A tolerance to one side with only its own limit written, as on old US drawings (#141): 1.21-.02 is 1.21 with +0 and -.02.
//! Provenance: port of `web/page/read-one-side.js`, of this repository; docs/decisions/141-one-sided-tolerances.md says when it
//! is taken without a question.

use super::pattern::patterns;
use super::value::{Tolerance, limit_of, plain};

/// One limit with its sign and a point: 60-32 and 60 -40 are none.
pub const ONE: &str = r"[+-] ?(?:\d+[.,]\d+|[.,]\d+)(?![\d.,/⁄])";

patterns! {
    ALONE = new(r"^{ONE}$");
}

pub struct Side {
    /// None: its limit can mean two things, as 1,575.
    pub tolerance: Option<Tolerance>,
    pub sure: bool,
    pub said: String,
}

fn digits(s: &str) -> usize {
    let part = s.split_once(['.', ',']);
    part.map_or(0, |(_, p)| p.chars().count())
}

/// `number`: as it is written, of the size `value`. 1.01-1.03 and 1.03-1.01 are two limits of one size or a range, and stay a
/// question.
pub fn one_side(number: &str, value: Option<f64>, limit: &str, inch: bool) -> Option<Side> {
    let value = value.filter(|_| ALONE.is(limit))?;
    let less = limit.starts_with('-');
    let bare = limit[1..].trim_start();
    let n = plain(bare)?;
    if n <= 0.0 || (less && n >= 0.75 * value) {
        return None;
    }
    let range = less && n > 0.5 * value;
    // The sheets that write it so are in inches and give the limit as many digits as the size. All else is asked.
    let sure = inch
        && !range
        && n <= value
        && digits(limit) == digits(number)
        && !limit[1..].starts_with(' ');
    let other = if range {
        format!(" It can also be a size between {bare} and {number}.")
    } else {
        String::new()
    };
    Some(Side {
        tolerance: limit_of(bare).map(|n| Tolerance {
            upper: if less { 0.0 } else { n },
            lower: if less { -n } else { 0.0 },
        }),
        sure,
        said: format!(
            "Only one limit is written: {number}{limit}. 0 is taken for the other one.{other}"
        ),
    })
}
