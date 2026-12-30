//! Which numbers are one note: those of one row, and rows under each other. And where a number of a note goes that is not
//! drawn in its view: a depth, a thread, an angle.
//! Provenance: original code. That the numbers of one note share their leader is from
//! `reader/src/sizes/witness/choose.rs` (`Claim::block`) on the branch `issue-301-ties` of this repository.

use crate::drawn::Number;
use crate::geometry::middle_of;
use crate::places::Place;
use crate::solve::{CLEAR, Found, STANDS, stand_of};
use crate::stands::{Stand, is_level};
use crate::whole::is_drawn;
use pdf2sc_sheet::Sort;

/// Two words of one row have a smaller gap than this, in letter heights.
const WORDS: f64 = 0.75;

/// For each number the note that it is in: level words in one row, or in rows under each other, are one note.
pub fn notes(numbers: &[&Number]) -> Vec<usize> {
    let mut of: Vec<usize> = (0..numbers.len()).collect();
    fn root(of: &mut [usize], mut i: usize) -> usize {
        while of[i] != i {
            of[i] = of[of[i]];
            i = of[i];
        }
        i
    }
    for i in 0..numbers.len() {
        for j in i + 1..numbers.len() {
            let (a, b) = (numbers[i], numbers[j]);
            if !is_level(a) || !is_level(b) {
                continue;
            }
            let em = a.high_and_long().0.max(b.high_and_long().0);
            let (p, q) = (&a.area, &b.area);
            let gap_x = (q.left - p.right).max(p.left - q.right);
            let gap_y = (q.top - p.bottom).max(p.top - q.bottom);
            let (ca, cb) = (middle_of(p), middle_of(q));
            let row = (ca[1] - cb[1]).abs() < 0.5 * em && gap_x < 1.5 * em;
            let over = gap_x < 0.0
                && gap_y < 1.0 * em
                && ((p.left - q.left).abs() < em || (ca[0] - cb[0]).abs() < 0.6 * em);
            if row || over {
                let (x, y) = (root(&mut of, i), root(&mut of, j));
                of[x.max(y)] = x.min(y);
            }
        }
    }
    (0..numbers.len()).map(|i| root(&mut of, i)).collect()
}

fn in_row(a: &Number, b: &Number) -> bool {
    let (a, b) = (&a.area, &b.area);
    (a.top - b.top).abs() < 0.5 * (a.bottom - a.top).abs().max(1.0)
}

/// All that a number which is not drawn is tied by.
pub struct Beside<'a> {
    pub numbers: &'a [&'a Number],
    pub places: &'a [Place],
    pub notes: &'a [usize],
    /// Where each number stands by itself.
    pub own: &'a [Vec<Stand>],
    /// Where it can stand, also at the leader of its note.
    pub stands: &'a [Vec<Stand>],
}

impl Beside<'_> {
    /// The drawn number that this one goes with: the one of its note that stands before it in its row, else the nearest one
    /// above it, else what comes after.
    fn mate(&self, n: usize, found: &[Found]) -> Option<usize> {
        let mates = (0..self.numbers.len()).filter(|m| {
            *m != n
                && self.notes[*m] == self.notes[n]
                && is_drawn(self.numbers[*m])
                && found[*m].place.is_some()
        });
        self.nearest(n, mates)
    }

    /// The one that this number is read after: the one before it in its row, else the nearest one above it, else what comes
    /// after.
    fn nearest(&self, n: usize, of: impl Iterator<Item = usize>) -> Option<usize> {
        let mine = &self.numbers[n].area;
        let key = |m: &usize| {
            let o = &self.numbers[*m].area;
            let rank: f64 = if in_row(self.numbers[n], self.numbers[*m]) && o.left <= mine.left {
                0.0
            } else if o.top <= mine.top {
                1.0
            } else {
                2.0
            };
            let far = (mine.top - o.top).abs() + (mine.left - o.left).abs();
            (rank, far, *m)
        };
        of.min_by(|a, b| {
            let (x, y) = (key(a), key(b));
            x.0.total_cmp(&y.0)
                .then(x.1.total_cmp(&y.1))
                .then(x.2.cmp(&y.2))
        })
    }

    fn of_note(&self, n: usize) -> impl Iterator<Item = usize> + '_ {
        (0..self.numbers.len()).filter(move |m| self.notes[*m] == self.notes[n])
    }

    /// How well the best of these numbers stands by itself at the marks of this place, and the best place with other marks.
    fn marks(&self, of: impl Iterator<Item = usize>, place: usize) -> (f64, Option<Stand>) {
        let here = &self.places[place];
        let is_here = |s: &Stand| {
            let there = &self.places[s.place];
            let is_its_lead = here.lead.is_some() && there.lead == here.lead;
            s.place == place || is_its_lead || there.is_same(here)
        };
        let (mut at_it, mut other) = (0.0_f64, None::<Stand>);
        for s in of.flat_map(|m| &self.own[m]) {
            if is_here(s) {
                at_it = at_it.max(s.stands);
            } else if other.is_none_or(|o| s.stands > o.stands) {
                other = Some(*s);
            }
        }
        (at_it, other)
    }

    /// A depth or an angle right behind a drawn number that fits its place, with no wider gap than between two words: it is of
    /// that number, whatever else stands near. A thread is not: it can begin a note of its own.
    fn is_part_of(&self, n: usize, m: usize, found: &[Found]) -> bool {
        let area = |i: usize| &self.numbers[i].area;
        let from = area(m).left;
        let is_behind = |i: &usize| {
            let left = area(*i).left;
            in_row(self.numbers[n], self.numbers[*i])
                && (from..=area(n).left).contains(&left)
                && *i != m
        };
        let mut row: Vec<usize> = self.of_note(n).filter(is_behind).collect();
        row.sort_by(|a, b| area(*a).left.total_cmp(&area(*b).left));
        let mut end = area(m).right;
        let hangs = |i: usize| {
            let is_near = area(i).left - end < WORDS * self.numbers[i].high_and_long().0;
            end = area(i).right;
            is_near && matches!(self.numbers[i].reading.sort, Sort::Depth | Sort::Angle)
        };
        in_row(self.numbers[n], self.numbers[m])
            && row.last() == Some(&n)
            && found[m].fits == Some(true)
            && row.into_iter().all(hangs)
    }

    /// With the number that it goes with. But when lines to two places end at its note, two notes can stand close together.
    /// Then the place of the row that it stands in, or is read after, is taken, and both are handed on.
    fn with_mate(&self, n: usize, m: usize, place: usize, found: &[Found]) -> Found {
        let with = Found {
            next: None,
            stands: stand_of(&self.stands[n], place),
            fits: None,
            line_says: None,
            ..found[m].clone()
        };
        let stands = |s: &Stand| s.stands >= STANDS;
        let of_row = |i: &usize| in_row(self.numbers[n], self.numbers[*i]);
        let (mut at_it, other) = self.marks(self.of_note(n).filter(of_row), place);
        let mut other = other.filter(|o| stands(o) && o.stands > at_it - CLEAR);
        let mut any = None;
        if other.is_none() {
            // Its own row knows of no second place. Does its note?
            any = self.marks(self.of_note(n), place).1.filter(stands);
            if any.is_none() || self.is_part_of(n, m, found) {
                return with;
            }
            if at_it < STANDS {
                let marked = self.of_note(n).filter(|i| self.own[*i].iter().any(stands));
                let near = self.nearest(n, marked);
                (at_it, other) = self.marks(near.into_iter(), place);
            }
            other = other.filter(stands);
        }
        // A row farther off only tells that there is another place.
        let is_better = other.is_some_and(|o| o.stands > at_it);
        let Some(o) = other.or(any) else {
            return with;
        };
        Found {
            place: Some(if is_better { o.place } else { place }),
            next: Some(if is_better { place } else { o.place }),
            stands: at_it.max(o.stands),
            // Its note says one place, and its row or a row near it the other: that is never clear.
            margin: 0.0,
            only: false,
            ..with
        }
    }

    /// Without a mate: the place where it stands by itself.
    fn by_itself(&self, n: usize) -> Found {
        let (best, second) = (self.stands[n].first(), self.stands[n].get(1));
        match best {
            Some(s) if s.stands >= STANDS => Found {
                place: Some(s.place),
                next: second.map(|o| o.place),
                margin: s.stands - second.map_or(0.0, |o| o.stands)
                    + CLEAR * f64::from(u8::from(second.is_none())),
                only: second.is_none(),
                stands: s.stands,
                proven: true,
                ..Found::default()
            },
            _ => Found {
                proven: true,
                ..Found::default()
            },
        }
    }

    /// Where a number goes that is not drawn in its view.
    pub fn found(&self, n: usize, found: &[Found]) -> Found {
        let mate = self.mate(n, found);
        let out = match mate.and_then(|m| Some((m, found[m].place?))) {
            Some((m, place)) => self.with_mate(n, m, place, found),
            None => self.by_itself(n),
        };
        // An angle has no place of its own yet. It is one of a round, or it goes with a diameter (a countersink); at the
        // line of a length, or at the end of an arrow, it says nothing of what is there.
        let sort = |i: usize| self.numbers[i].reading.sort;
        let of_a_round = mate.is_some_and(|m| sort(m) == Sort::Diameter)
            || out.place.is_some_and(|p| self.places[p].is_round());
        if sort(n) == Sort::Angle && !of_a_round {
            return Found {
                proven: true,
                ..Found::default()
            };
        }
        out
    }
}
