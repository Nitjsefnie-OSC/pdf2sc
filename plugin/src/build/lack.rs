//! What can be taken where a size is missing (#201), or what speaks against it: a hole that is drawn in the middle is there, and
//! equal rounds of which one has a size all have it.
//! Nothing is built here: `assume.rs` puts it into the sizes, where each one says "check this:".
//! Provenance: original code; plane geometry. The rules are docs/decisions/201-assumed.md.

use super::alike::in_two_widths;
use super::counts::counts;
use super::given::{Sizes, Turn};
use super::page::{Arc, P, View, circle, dist, near};
use super::true_scale::{is_against, is_no_scale, mm_per_point, not_in_scale};
use super::unplaced::{EQUAL, own};
use super::{Given, Stop};
use crate::assume::AS_DRAWN;
use crate::file::{File, Kind};
use crate::short;
use crate::unusable::{Unusable, unusable};

/// Points: how far the middle of a hole may be from that of its view, as for the word CENTERED.
const EVEN: f64 = 0.2;
/// Points: two places that are one.
const SAME: f64 = 0.5;
/// Points: how far a mark or the end of a line may be from the round that it is about, as in unplaced.rs.
const MARKED: f64 = 1.0;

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
        /// On the paper.
        radius: f64,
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
    /// The sizes that no part can go by.
    unusable: Vec<Unusable>,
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
        unusable: unusable(file, turn),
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
        let mut all = texts.chain(&self.file.texts);
        let field = || scale.as_ref().filter(|t| is_no_scale(t));
        all.find(|t| is_against(t)).or_else(field)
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
        if matches!(found, Lack::Equal(size, _) if self.in_two_widths(v, size)) {
            return Err("one of these rounds is drawn in another width of line".into());
        }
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
            _ if self.unread_there(open, v) => {
                Err("the number of a dimension line there could not be read".into())
            }
            found => match self.can_be_about(open, v) {
                Some(u) => Err(format!(
                    "the size \"{}\" can be about this, and it could not be used",
                    short(&u.text, 40)
                )),
                None => Ok(Some(found)),
            },
        }
    }

    /// Whether the equal rounds of this size are drawn in lines of two widths.
    fn in_two_widths(&self, v: &View, size: usize) -> bool {
        let its = self.sizes.iter().find(|s| s.size == size);
        let arc = its.and_then(|s| own(v, s));
        arc.is_some_and(|a| in_two_widths(v, a))
    }

    /// Whether the drawing says for how many a size is, also when that is for one.
    fn counted(&self, size: usize) -> bool {
        if self.file.counted.contains(&size) {
            return true;
        }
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

    /// A size that was seen and could not be used, when it can be the missing one. A number that is larger than the whole view is
    /// neither a place nor a round in it.
    fn can_be_about(&self, open: &Open, v: &View) -> Option<&Unusable> {
        let whole = mm_per_point(v, &self.sizes).map(|by| by * dist([v.x0, v.y0], [v.x1, v.y1]));
        let too_large = |u: &Unusable| {
            let larger = u.value.zip(whole).is_some_and(|(mm, all)| mm > all);
            u.points.is_empty() && larger
        };
        let mut all = self.unusable.iter();
        all.find(|u| !too_large(u) && can_be_about(u, open, v))
    }

    /// Whether a dimension line without a number that could be read is about this.
    fn unread_there(&self, open: &Open, v: &View) -> bool {
        self.unread.iter().flatten().any(|l| is_about(l, open, v))
    }
}

/// The middles of the rounds of this view that are as large.
fn rounds(v: &View, radius: f64) -> impl Iterator<Item = P> {
    let like = move |a: &&Arc| near(a.radius, radius, EQUAL);
    v.arcs.iter().filter(like).map(|a| a.centre)
}

/// Whether the drawing gives with this dimension line what is missing: where the hole is, when it ends at the middle of the view, or
/// how large a round is, when it goes from one side of it to the other.
fn is_about(l: &[P; 2], open: &Open, v: &View) -> bool {
    let level = |k: usize| near(l[0][1 - k], l[1][1 - k], SAME);
    match *open {
        Open::Place { .. } => {
            let there = |k: usize| l.iter().any(|p| near(p[k], middle(v)[k], 2.0 * SAME));
            (0..2).any(|k| level(k) && there(k))
        }
        Open::Rounds { radius, .. } => rounds(v, radius).any(|c| {
            let side = |k: usize, at: f64| l.iter().any(|p| near(p[k], at, MARKED));
            let beside = |k: usize| level(k) && side(k, c[k] - radius) && side(k, c[k] + radius);
            let through = [0, 1].map(|k| (l[0][k] + l[1][k]) / 2.0);
            let across = near(dist(l[0], l[1]), 2.0 * radius, MARKED) && dist(through, c) < MARKED;
            across || (0..2).any(beside)
        }),
    }
}

/// The same for a size that was seen. One without a line can stand for any place or round of its kind; a number without the sign
/// of a diameter for both. An angle says neither.
fn can_be_about(u: &Unusable, open: &Open, v: &View) -> bool {
    match (u.points.as_slice(), open) {
        _ if u.kind == Kind::Angle => false,
        ([], Open::Place { .. }) => u.kind == Kind::Length,
        ([], Open::Rounds { .. }) => true,
        (&[p, q], _) => is_about(&[p, q], open, v),
        (points, Open::Rounds { radius, .. }) => circle(points).is_some_and(|(c, r)| {
            near(r, *radius, MARKED) && rounds(v, *radius).any(|o| dist(o, c) < MARKED)
        }),
        _ => false,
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
