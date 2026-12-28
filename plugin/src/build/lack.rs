//! What can be taken where a size is missing (#201), or what speaks against it: a hole that is drawn in the middle is there, and
//! equal rounds of which one has a size all have it.
//! Nothing is built here: `assume.rs` puts it into the sizes, where each one says "check this:".
//! Provenance: original code; plane geometry. The rules are docs/decisions/201-assumed.md.

use super::counts::counts;
use super::given::{Sizes, Turn};
use super::page::{P, View, near};
use super::true_scale::{is_against, not_in_scale};
use super::unplaced::own;
use super::{Given, Stop};
use crate::assume::AS_DRAWN;
use crate::file::{File, Kind};
use crate::short;

/// Points: how far the middle of a hole may be from that of its view, as for the word CENTERED.
const EVEN: f64 = 0.2;
/// Points: two places that are one.
const SAME: f64 = 0.5;

/// What has no size, in the view with this number.
#[derive(Clone, Debug, PartialEq)]
pub enum Open {
    /// A place along the paper's k.
    Place { view: usize, k: usize, at: f64 },
    /// So many equal rounds, and the size that stands at one of them.
    Rounds {
        view: usize,
        size: usize,
        many: usize,
    },
}

/// What can be taken there. The sizes have their numbers in the file.
#[derive(Clone, Debug, PartialEq)]
pub enum Lack {
    Middle(usize),
    Equal(usize, usize),
    /// Nothing, and why.
    Not(String),
}

struct Sheet<'a> {
    views: &'a [View],
    /// All sizes that the drawing gives.
    sizes: Vec<&'a Given>,
    /// The dimension lines without a number that could be read.
    unread: Option<Vec<[P; 2]>>,
    file: &'a File,
}

/// The same stop, with what can be taken there. `turned`: the number of the only view that the builder of turned parts knows.
pub fn with_lack(
    mut stop: Stop,
    file: &File,
    turn: &Turn,
    views: &[View],
    all: &Sizes,
    turned: Option<usize>,
) -> Stop {
    let Some(mut open) = stop.open.take().map(|o| *o) else {
        return stop;
    };
    if let (Open::Place { view, .. }, Some(side)) = (&mut open, turned) {
        *view = side;
    }
    let sheet = Sheet {
        views,
        sizes: all
            .used
            .iter()
            .chain(all.aside.iter().map(|a| &a.0))
            .collect(),
        unread: file.unread.as_ref().map(|all| {
            let turned = all.iter().map(|l| l.map(|p| turn.at(p)));
            turned.collect()
        }),
        file,
    };
    stop.lack = match sheet.lack(&open) {
        Ok(lack) => lack.map(Box::new),
        Err(why) => Some(Lack::Not(why).into()),
    };
    stop
}

impl Stop {
    /// Whether the same can be taken for both, though they call the view by another name.
    pub fn lacks_as(&self, other: &Stop) -> bool {
        let not = matches!(self.lack.as_deref(), None | Some(Lack::Not(_)));
        !not && self.rule == other.rule && self.lack == other.lack
    }
}

impl Sheet<'_> {
    /// A text that forbids to go by the lines, wherever it stands.
    fn against(&self) -> Option<&String> {
        let sizes = self.file.dimensions.iter();
        let texts = sizes.flat_map(|d| d.text.iter().chain(d.words.iter()));
        let scale = &self.file.drawing.title_block.scale;
        let mut all = texts.chain(&self.file.texts).chain(scale);
        all.find(|t| is_against(t))
    }

    /// None when it is another place than that of a hole in the middle.
    fn lack(&self, open: &Open) -> Result<Option<Lack>, String> {
        let (Open::Place { view, .. } | Open::Rounds { view, .. }) = open;
        let v = &self.views[*view];
        let found = match *open {
            Open::Rounds { size, many, .. } => Lack::Equal(size, many),
            Open::Place { k, at, .. } => match self.in_the_middle(v, k, at) {
                Some(size) => Lack::Middle(size),
                None => return Ok(None),
            },
        };
        if self.unread.is_none() {
            return Err("the file of sizes does not say what else stands on the drawing".into());
        }
        if let Some(text) = self.against() {
            return Err(format!("on the drawing stands \"{}\"", short(text, 40)));
        }
        // What looks even or equal there proves nothing.
        if let Some(why) = not_in_scale(v, &self.sizes) {
            return Err(why);
        }
        match found {
            Lack::Equal(size, _) if self.counted(size) => {
                Err(format!("beside {{{size}}} stands how often it is there"))
            }
            Lack::Middle(_) if self.unread_in_the_middle(v) => {
                Err("the number of a dimension line there could not be read".into())
            }
            found => Ok(Some(found)),
        }
    }

    /// Whether its own words say for how many a size is.
    fn counted(&self, size: usize) -> bool {
        let d = &self.file.dimensions[size];
        let mut said = d.text.iter().chain(d.words.iter());
        said.any(|t| !counts(t).is_empty())
    }

    /// The hole that is drawn in the middle of its view, both ways, when the missing place is its own.
    fn in_the_middle(&self, v: &View, k: usize, at: f64) -> Option<usize> {
        let middle = middle(v);
        let is = |s: &&&Given| {
            let one = s.kind == Kind::Diameter && s.count == 1 && s.centered.is_none();
            let arc = own(v, s).filter(|a| one && a.whole() && near(a.centre[k], at, SAME));
            arc.is_some_and(|a| (0..2).all(|j| near(a.centre[j], middle[j], EVEN)))
        };
        self.sizes.iter().find(is).map(|s| s.size)
    }

    /// Whether a dimension line without a number that could be read ends at the middle of this view: the drawing says there where
    /// the hole is.
    fn unread_in_the_middle(&self, v: &View) -> bool {
        let middle = middle(v);
        let there = |l: &[P; 2], k: usize| {
            let along = near(l[0][1 - k], l[1][1 - k], SAME);
            along && l.iter().any(|p| near(p[k], middle[k], 2.0 * SAME))
        };
        let mut all = self.unread.iter().flatten();
        all.any(|l| there(l, 0) || there(l, 1))
    }
}

fn middle(v: &View) -> P {
    [(v.x0 + v.x1) / 2.0, (v.y0 + v.y1) / 2.0]
}

/// What is told about a hole whose middle is that of its view.
pub fn told_middle(s: &Given, v: &View) -> String {
    let (name, view) = (s.name(), v.called());
    if s.centered.as_deref() == Some(AS_DRAWN) {
        return format!("{name} is drawn in the middle of {view}, and no text says where it is");
    }
    format!("{name} is CENTERED: its middle is that of {view}")
}
