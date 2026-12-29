//! What the text of a size itself makes doubtful, though each of its parts can be read: a point that is missing, a blank that got
//! lost, a tolerance on a size for reference, a number that can be a count or a name.
//! Provenance: original code (#311); the usual parts of an inch are those of value.rs.

use super::Unit;
use super::doubt::Doubt;
use super::pattern::patterns;
use super::reading::{Reading, Sort};
use super::value::PARTS;
use std::f64::consts::TAU;
use std::fmt;

/// More holes than this are seldom counted by a number in brackets alone.
const MANY: u32 = 24;

patterns! {
    /// 005 is .005 whose point is lost, and -000 is -.000.
    NO_POINT = new(r"(?<![\d.,/⁄])0\d+(?![\d.,/⁄])");
    FRACTION = new(r"^(?<top>\d+) ?[/⁄] ?(?<bottom>\d+)$");
    BOTTOM = new(r"[/⁄] ?(\d+)$");
    STEEL = new(r"^1\.\d{{4}}$");
    ALONE = new(r"^\( ?(\d{{1,2}}) ?\)$");
    /// Only in small letters: .25 RAD is a radius.
    RADIANS = new(r"\d ?rad\b");
}

#[derive(Clone, Debug, PartialEq)]
pub enum Odd {
    /// The tolerance is as large as its size, or has lost its point.
    Point(String),
    /// Of a size for reference.
    Tolerated,
    /// 11/2: what it is when its blank got lost.
    Blank(String),
    /// Sevenths of an inch.
    Parts,
    /// 1.4301 is a steel.
    Steel,
    /// (12)
    CountOrSize,
    Radians,
    /// At each end of the part, as the drawing says it.
    Ends(String),
    /// A chamfer without its angle.
    NoAngle,
    /// CHAM 45°
    NoLength,
    /// 6X 20° (=100°)
    Sum(String),
    /// M12 x 45, 1/4-19: no usual thread of this size has it.
    Pitch(String),
    /// m6 in small letters.
    SmallLetter,
    /// Words behind a thread.
    Behind(String),
}

impl Odd {
    /// Does it no longer ask when the number is as long as its line?
    pub fn is_settled(&self) -> bool {
        matches!(
            self,
            Self::Blank(_) | Self::Parts | Self::Steel | Self::CountOrSize
        )
    }
}

impl fmt::Display for Odd {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Point(t) => write!(
                f,
                "The tolerance {t} is as large as the size, or its point is missing."
            ),
            Self::Tolerated => {
                f.write_str("It is for reference, and has a tolerance: one of the two is wrong.")
            }
            Self::Blank(t) => write!(f, "It can also be {t}: the blank in it can be lost."),
            Self::Parts => {
                f.write_str("An inch is not divided like this. Look at the number below the bar.")
            }
            Self::Steel => f.write_str("It can also be the number of a steel."),
            Self::CountOrSize => f.write_str(
                "A whole number in brackets, alone: a size for reference, or how often something is there.",
            ),
            Self::Radians => f.write_str("It can be a radius, or an angle in radians."),
            Self::Ends(t) => write!(f, "It is there more than once: {t}."),
            Self::NoAngle => f.write_str("The angle of this chamfer is not said."),
            Self::NoLength => f.write_str("How long this chamfer is, is not said."),
            Self::Sum(t) => write!(f, "{t} is not what these make together."),
            Self::Pitch(t) => write!(
                f,
                "No usual thread of this size has the pitch {t}. It can be a length, or a slip."
            ),
            Self::SmallLetter => f.write_str("With a small m it can be a fit, or a thread."),
            Self::Behind(t) => write!(f, "Behind this thread stands {t}, and that is not read."),
        }
    }
}

/// 11/2 as 1 1/2, 21/4 as 2 1/4.
fn with_blank(number: &str) -> Option<String> {
    let m = FRACTION.find(number)?;
    let (top, bottom) = (m.named("top")?, m.named("bottom")?);
    let below: u32 = bottom.parse().ok()?;
    // 13/64 is a whole fraction as it stands.
    top.parse::<u32>().ok().filter(|n| *n > below)?;
    // The shortest whole number whose rest is less than one.
    (1..top.len()).rev().find_map(|at| {
        let (whole, rest) = top.split_at(at);
        let n: u32 = rest.parse().ok()?;
        let fair = n > 0 && n < below && n % 2 == 1 && !rest.starts_with('0');
        fair.then(|| format!("{whole} {rest}/{bottom}"))
    })
}

/// `whole`: the text with its brackets. `number`: only its number. `limits`: how its tolerance is written.
pub fn look(read: &mut Reading, whole: &str, number: &str, limits: &str, unit: Option<Unit>) {
    let turn = read.value.is_some_and(|v| v <= TAU);
    if RADIANS.is(whole) && turn && unit != Some(Unit::Inch) {
        read.doubt(Doubt::Odd(Odd::Radians));
    }
    if STEEL.is(whole) && unit != Some(Unit::Inch) {
        read.doubt(Doubt::Odd(Odd::Steel));
    }
    let count = ALONE.find(whole).and_then(|m| m.group(1)?.parse().ok());
    if count.is_some_and(|n: u32| n > 0 && n <= MANY) {
        read.doubt(Doubt::Odd(Odd::CountOrSize));
    }
    if let Some(other) = with_blank(number) {
        read.doubt(Doubt::Odd(Odd::Blank(other.clone())));
        read.others.push(other);
    }
    let bottom = BOTTOM.find(number).and_then(|m| m.group(1)?.parse().ok());
    if bottom.is_some_and(|n: u64| !PARTS.contains(&n)) && read.value.is_some() {
        read.doubt(Doubt::Odd(Odd::Parts));
    }
    let large = read.value.zip(read.tolerance);
    let large = large.is_some_and(|(v, t)| t.upper.abs().max(t.lower.abs()) >= v);
    if (large && read.sort != Sort::Angle && !limits.is_empty()) || NO_POINT.is(limits) {
        read.doubt(Doubt::Odd(Odd::Point(limits.trim().into())));
    }
    if read.reference && read.tolerance.is_some() {
        read.doubt(Doubt::Odd(Odd::Tolerated));
    }
}

#[cfg(test)]
mod tests {
    use super::with_blank;

    #[test]
    fn a_lost_blank_is_found_only_where_one_can_be() {
        assert_eq!(with_blank("11/2").as_deref(), Some("1 1/2"));
        assert_eq!(with_blank("21/4").as_deref(), Some("2 1/4"));
        assert_eq!(with_blank("111/16").as_deref(), Some("11 1/16"));
        for text in ["1/2", "3/2", "13/64", "15/16", "20/4", "1 1/2", "1.5"] {
            assert_eq!(with_blank(text), None, "{text}");
        }
    }
}
