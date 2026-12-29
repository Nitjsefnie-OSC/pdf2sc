//! A claim: the value that a slice takes, what else it can be, how far the second best is behind, and what is doubtful about it.
//! There is no percent. A claim is sure when nothing else fits or the next one is clearly worse, and when it has no open doubt.
//! Provenance: original code, after the plan in issue #301 of this repository.

use crate::closed::{Closed, Closer, Reason};
use crate::slice::Slice;

/// A doubt, and the slice that raised it. `D` is the list of doubts of the program, such as the reader's `Doubt`.
#[derive(Clone, Debug, PartialEq)]
pub struct Raised<D> {
    pub by: Slice,
    pub what: D,
}

/// How far the value that was taken is ahead of the second best.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Margin {
    /// Nothing else fits.
    Only,
    /// Something else fits, and clearly worse.
    Clear,
    /// The second best is as good, or nearly: a mark or a question, never a silent choice.
    Narrow,
}

/// `T`: what is claimed. `D`: the doubts of the program.
#[derive(Clone, Debug, PartialEq)]
pub struct Claim<T, D> {
    value: T,
    others: Vec<T>,
    narrow: bool,
    // Not public, so that the only ways to take a doubt away are `close`, which keeps it in a list, and `into_parts`, which
    // hands it to the caller. `lost` finds what a caller dropped then.
    doubts: Vec<Raised<D>>,
}

impl<T, D> Claim<T, D> {
    /// Nothing else fits.
    pub fn only(value: T) -> Self {
        Self {
            value,
            others: Vec::new(),
            narrow: false,
            doubts: Vec::new(),
        }
    }

    /// `others`: what else it can be, the likeliest first. Without others the margin is `Only`, whatever is said; with others it
    /// is never `Only`: `Narrow` then, which is the careful one.
    pub fn among(value: T, others: Vec<T>, margin: Margin) -> Self {
        Self {
            narrow: !others.is_empty() && margin != Margin::Clear,
            value,
            others,
            doubts: Vec::new(),
        }
    }

    pub fn value(&self) -> &T {
        &self.value
    }

    pub fn others(&self) -> &[T] {
        &self.others
    }

    pub fn margin(&self) -> Margin {
        match (self.others.is_empty(), self.narrow) {
            (true, _) => Margin::Only,
            (false, false) => Margin::Clear,
            (false, true) => Margin::Narrow,
        }
    }

    /// What is open about it, the oldest first.
    pub fn doubts(&self) -> &[Raised<D>] {
        &self.doubts
    }

    /// One candidate or a clear margin, and no open doubt.
    pub fn is_sure(&self) -> bool {
        !self.narrow && self.doubts.is_empty()
    }

    pub fn doubt(&mut self, by: Slice, what: D) {
        self.doubts.push(Raised { by, what });
    }

    pub fn with_doubt(mut self, by: Slice, what: D) -> Self {
        self.doubt(by, what);
        self
    }

    /// The same claim about another form of its value. Its doubts stay.
    pub fn map<U>(self, mut f: impl FnMut(T) -> U) -> Claim<U, D> {
        Claim {
            value: f(self.value),
            others: self.others.into_iter().map(f).collect(),
            narrow: self.narrow,
            doubts: self.doubts,
        }
    }

    /// This claim was made from that one, so the doubts of that one are doubts of this one too. They come first: they are older.
    pub fn after<U>(mut self, from: Claim<U, D>) -> Self {
        let mut all = from.doubts;
        all.append(&mut self.doubts);
        self.doubts = all;
        self
    }

    /// Takes doubts over from what this claim was made from.
    pub fn inherit(&mut self, doubts: impl IntoIterator<Item = Raised<D>>) {
        self.doubts.extend(doubts);
    }

    /// The value, the others and the doubts. Who takes a claim apart has to hand each doubt on: `lost` tells when one is gone.
    pub fn into_parts(self) -> (T, Vec<T>, Vec<Raised<D>>) {
        (self.value, self.others, self.doubts)
    }

    /// Closes the doubts that `which` names, and writes each into `closed` with who closed it and by what. How many it were.
    pub fn close(
        &mut self,
        closer: &Closer,
        by_what: &Reason,
        which: impl Fn(&Raised<D>) -> bool,
        closed: &mut Vec<Closed<D>>,
    ) -> usize {
        let all = std::mem::take(&mut self.doubts);
        let (gone, open): (Vec<_>, Vec<_>) = all.into_iter().partition(which);
        self.doubts = open;
        let count = gone.len();
        closed.extend(gone.into_iter().map(|d| Closed::new(d, closer, by_what)));
        count
    }
}
