//! What makes a size doubtful, each with one plain sentence for the person.
//! Provenance: the doubts are those of `web/page/read.js` and `web/page/read-beside.js`, of this repository.

use super::Unit;
use std::fmt;

/// What a text can hold that this library does not read yet (#167). A size with one of these is never sure.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Later {
    Tolerance,
    Count,
    Depth,
    Chamfer,
    Thread,
    Angle,
    /// Other words: TYP, MAX, a fit, DRILL.
    Words,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Doubt {
    NotYet(Later),
    /// The text gives no value: why.
    NoValue(String),
    /// The number has a unit that the drawing is not set to.
    OtherUnit(Unit),
    /// A letter of it cannot be read.
    Strange,
    OddSign,
    CrossedBar,
    /// Another number right above or below it.
    MaybeLimits(String),
    Bracket,
    SquareBrackets,
    /// What stands in its brackets is not the same size in the other unit.
    NotTheSame(String),
    /// The two units say the same only when the inches are rounded.
    Rough(String),
    /// What the size in the other unit has, and this one has not.
    OtherSays(String),
    NotJoined,
    DoesNotFit,
    /// Some lines of the page may be hidden, and nobody knows which.
    UnsureLines,
    AsNear,
    OnlyFits,
    Pushed,
    NoSign,
    OtherCircle,
    /// Another number of circles is drawn than the callouts of this size say.
    Circles {
        said: usize,
        found: usize,
    },
    /// It stands where a number is seldom a size.
    Where(&'static str),
    Near(String),
    Crowd,
    Frame,
    Comment(String),
    Hidden(String),
}

impl fmt::Display for Later {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Tolerance => "tolerance",
            Self::Count => "number of times",
            Self::Depth => "depth",
            Self::Chamfer => "chamfer",
            Self::Thread => "thread",
            Self::Angle => "angle",
            Self::Words => "words",
        })
    }
}

impl fmt::Display for Doubt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let plain = match self {
            Self::NotYet(Later::Words) => "Other words stand at it, and they are not read yet.",
            Self::NotYet(what) => return write!(f, "Its {what} is not read yet."),
            Self::NoValue(why) => why,
            Self::OtherUnit(unit) => {
                return write!(
                    f,
                    "It says {unit}, but the drawing is set to the other unit."
                );
            }
            Self::Strange => "A letter of this text cannot be read.",
            Self::OddSign => "Something is drawn before this number that cannot be read.",
            Self::CrossedBar => {
                "A line of the drawing runs through the bar of this fraction. Look whether it is a fraction."
            }
            Self::MaybeLimits(other) => {
                return write!(
                    f,
                    "{other} stands right above or below it. Look whether these are the two limits of one size."
                );
            }
            Self::Bracket => {
                "A bracket is drawn beside it, or a curve like one. With brackets it is only for reference."
            }
            Self::SquareBrackets => "It stands in square brackets: often the size in another unit.",
            Self::NotTheSame(other) => {
                return write!(
                    f,
                    "Beside it stands {other}, which is not the same size in another unit."
                );
            }
            Self::Rough(other) => {
                return write!(
                    f,
                    "{other} is the same size only when the inches are rounded. Look whether these are two sizes."
                );
            }
            Self::OtherSays(other) => {
                return write!(f, "The same size in another unit says more: {other}.");
            }
            Self::NotJoined => "Not joined to a line of the drawing.",
            Self::DoesNotFit => "The number does not fit the length of its line.",
            Self::UnsureLines => {
                "The file may hide some lines of this page. Look whether the drawing shows the line of this size."
            }
            Self::AsNear => "Another dimension line is as near to this number.",
            Self::OnlyFits => {
                "The number fits this line, but it also stands at another one, which it does not fit."
            }
            Self::Pushed => "Another number stands at this line too, and has no line now.",
            Self::NoSign => "The line leads to a circle, but no Ø or R stands before the number.",
            Self::OtherCircle => "The arrow stands at another circle with the same middle.",
            Self::Circles { said, found } => {
                return write!(
                    f,
                    "The drawing says {said} of this size, but {found} circles of it are drawn."
                );
            }
            Self::Where(place) => {
                return write!(
                    f,
                    "It stands {place}, where a number is seldom a size of the part."
                );
            }
            Self::Near(text) => {
                return write!(
                    f,
                    "Near it stands {text}. It is not known whether that belongs to it."
                );
            }
            Self::Crowd => "So many texts stand around it that nobody can tell which belong to it.",
            Self::Frame => "A tolerance frame stands at it, and is not read.",
            Self::Comment(text) => {
                return write!(
                    f,
                    "A comment or a stamp of the file lies at it: {text}. It can change this size."
                );
            }
            Self::Hidden(text) => {
                return write!(
                    f,
                    "The file hides a text here. It is not sure that the drawing shows this one: {text}."
                );
            }
        };
        f.write_str(plain)
    }
}
