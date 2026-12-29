//! What can be taken where a size is missing (#201), or what speaks against it: a hole that is drawn in the middle is there, equal
//! rounds of which one has a size all have it, and any other length is measured from the lines when their scale is sure.
//! Nothing is built here: `assume.rs` puts it into the sizes, where each one says "check this:".
//! Provenance: original code; plane geometry. The rules are docs/decisions/201-assumed.md.

use super::counts::counts;
use super::given::{Sizes, Turn};
use super::page::{Arc, P, View, circle, dist, near};
use super::places::Solver;
use super::sides::{page_at, place_on, runs};
use super::sure_scale::{Scale, scale_of};
use super::true_scale::{is_against, is_no_scale, mm_per_point};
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
/// mm: a length that can be off by more is not measured. A whole mm could not be told from the next one.
const COARSE: f64 = 0.25;

/// What has no size, in the view with this number.
#[derive(Clone, Debug, PartialEq)]
pub enum Open {
    /// A place along the paper's k. `from`: the nearer end of the view that has a place, or else what is nearest and has one.
    Place {
        view: usize,
        k: usize,
        at: f64,
        from: Option<f64>,
    },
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
    Lines(Lines),
    /// Nothing, and why.
    Not(String),
}

/// A length as the lines show it.
#[derive(Clone, Debug, PartialEq)]
pub struct Lines {
    /// Its marks on the page of the file.
    pub points: Vec<P>,
    pub mm: f64,
    /// By how much that can be off.
    pub off: f64,
    /// Which way it runs in which view, in words for behind "measured".
    pub way: String,
}

/// What a size that is not known has to be about, to speak against what is taken.
enum About {
    /// Where the hole in the middle of the view is.
    Middle,
    /// A length along one axis of the part, in each view that shows this axis.
    Along(Vec<Run>),
    /// How large the rounds with this radius on the paper are.
    Rounds(f64),
}

/// How an axis of the part runs in a view.
struct Run {
    /// Along the paper's x or y.
    k: usize,
    /// The two ends of the view.
    ends: P,
    /// Where the length ends.
    at: f64,
}

struct Sheet<'a> {
    views: &'a [View],
    /// All sizes that the drawing gives.
    sizes: Vec<&'a Given>,
    /// Those of them that are only for reference and that the builder did not use.
    aside: Vec<&'a Given>,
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
        aside: all.aside.iter().map(|a| &a.0).collect(),
        unread: file.unread.as_ref().map(|all| {
            let turned = all.iter().map(|l| l.map(|p| turn.at(p)));
            turned.collect()
        }),
        unusable: unusable(file, turn),
        file,
    };
    let mut lack = sheet.lack(&open).unwrap_or_else(Lack::Not);
    if let Lack::Lines(l) = &mut lack {
        l.points.iter_mut().for_each(|p| *p = turn.back(*p));
    }
    stop.lack = Some(lack.into());
    stop
}

impl Solver<'_> {
    /// The nearest place of a line or a middle in this view that the sizes lead to, for when they lead to no end of it.
    pub fn beside(&self, view: usize, k: usize, on_page: f64) -> Option<f64> {
        let v = &self.views[view];
        let lines = v.lines.iter().flat_map(|(a, b)| [a[k], b[k]]);
        let all = lines.chain(v.arcs.iter().map(|c| c.centre[k]));
        let known = all.filter(|at| {
            let (axis, value) = self.on(view, k, *at);
            self.known(axis, value).is_some()
        });
        known.min_by(|a, b| (a - on_page).abs().total_cmp(&(b - on_page).abs()))
    }
}

impl Stop {
    /// Whether the same can be taken for both, though they call the view by another name.
    pub fn lacks_as(&self, other: &Stop) -> bool {
        let plain = |stop: &Stop| {
            let mut lack = stop.lack.as_deref().cloned();
            if let Some(Lack::Lines(l)) = &mut lack {
                l.way.clear();
            }
            lack.filter(|l| !matches!(l, Lack::Not(_)))
        };
        let own = plain(self);
        own.is_some() && self.rule == other.rule && own == plain(other)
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

    fn lack(&self, open: &Open) -> Result<Lack, String> {
        if self.unread.is_none() {
            return Err("the file of sizes does not say what else stands on the drawing".into());
        }
        if let Some(text) = self.against() {
            return Err(format!("on the drawing stands \"{}\"", short(text, 40)));
        }
        let (Open::Place { view, .. } | Open::Rounds { view, .. }) = open;
        let v = &self.views[*view];
        let scale = scale_of(v, &self.sizes);
        // What looks even or equal there proves nothing.
        if let Scale::Wrong(why) = scale {
            return Err(why);
        }
        // What can be taken, and what a size that is not known has to be about to speak against it.
        let (about, found) = match *open {
            Open::Rounds { size, .. } if self.counted(size) => {
                return Err(format!("beside {{{size}}} stands how often it is there"));
            }
            Open::Rounds {
                size, many, radius, ..
            } => (About::Rounds(radius), Ok(Lack::Equal(size, many))),
            Open::Place { k, at, from, .. } => match self.in_the_middle(v, k, at) {
                Some(size) => (About::Middle, Ok(Lack::Middle(size))),
                None => {
                    // When nothing has a place, the first thing that is missing is how long all of it is.
                    let about = About::Along(self.shown(v, k, at));
                    (about, length(v, k, from.map(|from| [from, at]), &scale))
                }
            },
        };
        if self.unread.iter().flatten().any(|l| is_about(l, &about, v)) {
            return Err("the number of a dimension line there could not be read".into());
        }
        if let Some(u) = self.can_be_about(&about, v) {
            return Err(format!(
                "the size \"{}\" can be about this, and it could not be used",
                short(&u.text, 40)
            ));
        }
        if let Some(s) = self.reference(&about, v) {
            return Err(format!(
                "this can follow from {}, which is only for reference and could not be used with the other sizes",
                s.name()
            ));
        }
        found
    }

    /// The axis of this place in each view that shows it: depth runs up and down in one view, and from left to right in another.
    fn shown(&self, v: &View, k: usize, at: f64) -> Vec<Run> {
        let long = |v: &View, k: usize| ends(v, k)[1] - ends(v, k)[0];
        let (axis, along) = place_on(v, k, at);
        let all = self.views.iter().flat_map(|w| [(w, 0), (w, 1)]);
        let same = all.filter(|(w, j)| runs(w.role)[*j].0 == axis);
        let run = |(w, j): (&View, usize)| Run {
            k: j,
            ends: ends(w, j),
            // The other view can have another scale.
            at: page_at(w, j, along * long(w, j) / long(v, k)),
        };
        same.map(run).collect()
    }

    /// A length for reference that can say what is missing, one that ends there before any other. Those that fit the other sizes are
    /// used before anything is taken (plan.rs), so this one did not.
    fn reference(&self, about: &About, v: &View) -> Option<&Given> {
        let is = |s: &&&Given| match s.points[..] {
            [p, q] => s.kind == Kind::Length && is_about(&[p, q], about, v),
            _ => false,
        };
        let elsewhere = |s: &&Given| match about {
            About::Along(all) => !all.iter().any(|r| {
                let mut ends = s.points.iter();
                ends.any(|p| near(p[r.k], r.at, 2.0 * SAME))
            }),
            _ => false,
        };
        self.aside.iter().filter(is).copied().min_by_key(elsewhere)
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
    fn can_be_about(&self, about: &About, v: &View) -> Option<&Unusable> {
        let whole = mm_per_point(v, &self.sizes).map(|by| by * dist([v.x0, v.y0], [v.x1, v.y1]));
        let too_large = |u: &Unusable| {
            let larger = u.value.zip(whole).is_some_and(|(mm, all)| mm > all);
            u.points.is_empty() && larger
        };
        let mut all = self.unusable.iter();
        all.find(|u| !too_large(u) && can_be_about(u, about, v))
    }
}

/// The middles of the rounds of this view that are as large.
fn rounds(v: &View, radius: f64) -> impl Iterator<Item = P> {
    let like = move |a: &&Arc| near(a.radius, radius, EQUAL);
    v.arcs.iter().filter(like).map(|a| a.centre)
}

/// Whether the drawing gives with this dimension line what is missing: where the hole is, when it ends at the middle of the view; how
/// large a round is, when it goes from one side of it to the other; or a length.
fn is_about(l: &[P; 2], about: &About, v: &View) -> bool {
    let level = |k: usize| near(l[0][1 - k], l[1][1 - k], SAME);
    let ends_at = |k: usize, at: f64| l.iter().any(|p| near(p[k], at, 2.0 * SAME));
    match about {
        About::Middle => (0..2).any(|k| level(k) && ends_at(k, middle(v)[k])),
        // Any place can follow from the number of a line that runs this way at a view, not only its ends.
        About::Along(all) => all.iter().any(|&Run { k, ends, at }| {
            let there = |p: &P| ends[0] - 2.0 * SAME < p[k] && p[k] < ends[1] + 2.0 * SAME;
            let runs = level(k) && !near(l[0][k], l[1][k], SAME);
            runs && (l.iter().all(there) || ends_at(k, at))
        }),
        &About::Rounds(radius) => rounds(v, radius).any(|c| {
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
fn can_be_about(u: &Unusable, about: &About, v: &View) -> bool {
    match (u.points.as_slice(), about) {
        _ if u.kind == Kind::Angle => false,
        ([], About::Middle | About::Along(..)) => u.kind == Kind::Length,
        ([], About::Rounds(_)) => true,
        (&[p, q], _) => is_about(&[p, q], about, v),
        (points, About::Rounds(radius)) => circle(points).is_some_and(|(c, r)| {
            near(r, *radius, MARKED) && rounds(v, *radius).any(|o| dist(o, c) < MARKED)
        }),
        _ => false,
    }
}

/// The two ends of the view along the paper's k.
fn ends(v: &View, k: usize) -> P {
    [[v.x0, v.x1], [v.y0, v.y1]][k]
}

/// `part`: from where to where. None for all of the view.
fn length(v: &View, k: usize, part: Option<P>, scale: &Scale) -> Result<Lack, String> {
    let [from, at] = part.unwrap_or(ends(v, k));
    let way = match part {
        None => [
            "from the left to the right of",
            "from the top to the bottom of",
        ],
        Some(_) => ["from left to right in", "up and down in"],
    };
    let mut points = [middle(v); 2];
    (points[0][k], points[1][k]) = (from, at);
    let [mm, off] = measured(v, k, (at - from).abs(), scale)?;
    Ok(Lack::Lines(Lines {
        points: points.to_vec(),
        mm,
        off,
        way: format!("{} {}", way[k], v.called()),
    }))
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

fn measured(v: &View, k: usize, points: f64, scale: &Scale) -> Result<[f64; 2], String> {
    let sure = match scale {
        Scale::Sure(s) if s.runs(k) => s,
        Scale::Sure(_) => return Err(format!("no size of {} runs this way", v.called())),
        Scale::Unknown(why) | Scale::Wrong(why) => return Err(why.clone()),
    };
    let [mm, off] = sure.measure(k, points);
    if off > COARSE {
        return Err("the drawing is too small to measure on it".into());
    }
    Ok([mm, off])
}
