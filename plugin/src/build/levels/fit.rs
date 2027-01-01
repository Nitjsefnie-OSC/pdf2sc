//! All parts of boxes that these views fit (#362). Two boxes side by side in a view have a full line between them exactly when the eye
//! sees the one deeper than the other, a dashed one when they differ only behind that, and none when they are alike. So each piece
//! of the net says something about two rows of boxes, and what is left open is tried both ways.
//! Provenance: original code; the usual search that tries, follows what must be, and goes back (backtracking).

use super::super::{Res, stop};
use super::grid::{Mark, Net, TOO_MANY};
use super::squares::STRANGE;

/// More parts than this are not told apart, and more tries are not made.
const PARTS: usize = 24;
const TRIES: usize = 3000;

/// Which boxes are full.
pub type Boxes = Vec<bool>;

/// The heap of what lies outside of the net.
const OUTSIDE: usize = 0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Want {
    /// The eye sees one deeper than the other.
    Seen,
    /// As deep, and not alike behind that.
    Hidden,
    /// As deep. The view may have left out what is behind.
    Level,
}

struct Pair {
    want: Want,
    /// Two rows of heaps, from the eye on.
    rows: [Vec<usize>; 2],
}

/// What is known of each heap: full, empty or nothing yet.
type Known = Vec<Option<bool>>;

/// Two rows contradict what the view shows.
struct Wrong;

struct Search<'a> {
    net: &'a Net,
    /// The heap that each box belongs to: those of one heap are alike.
    heap: Vec<usize>,
    pairs: Vec<Pair>,
    found: Vec<Boxes>,
    tries: usize,
}

fn root(of: &mut [usize], mut i: usize) -> usize {
    while of[i] != i {
        of[i] = of[of[i]];
        i = of[i];
    }
    i
}

/// The two rows at each piece of the net, with the view and its line. Boxes are counted from 1, and 0 is outside.
fn at_lines(net: &Net) -> Vec<(usize, Mark, [Vec<usize>; 2])> {
    let mut out = Vec::new();
    for (view, look) in net.looks.iter().enumerate() {
        let cells = net.cells(view);
        for k in 0..2 {
            let row = |i: Option<usize>, along: usize| match i.filter(|i| *i < cells[k]) {
                None => vec![OUTSIDE; net.n[look.deep]],
                Some(i) => {
                    let cell = if k == 0 { [i, along] } else { [along, i] };
                    net.row(view, cell).into_iter().map(|b| b + 1).collect()
                }
            };
            for place in 0..=cells[k] {
                for along in 0..cells[1 - k] {
                    let mark = look.mark(net.n, k, place, along);
                    let rows = [place.checked_sub(1), Some(place)].map(|i| row(i, along));
                    out.push((view, mark, rows));
                }
            }
        }
    }
    out
}

fn put(known: &mut Known, i: usize, full: bool) -> bool {
    let new = known[i].is_none();
    known[i] = Some(full);
    new
}

impl Pair {
    /// What follows from the line between two rows. True when something new did.
    fn follow(&self, known: &mut Known) -> Result<bool, Wrong> {
        let [a, b] = &self.rows;
        let mut new = false;
        for (&x, &y) in a.iter().zip(b) {
            let differs = self.want == Want::Seen;
            match (known[x], known[y]) {
                (Some(false), Some(false)) => {}
                (Some(true), Some(true)) if differs => return Err(Wrong),
                (Some(true), Some(true)) => break,
                (Some(_), Some(_)) if differs => return Ok(new),
                (Some(_), Some(_)) => return Err(Wrong),
                (None, None) if x == y && differs => new |= put(known, x, false),
                (None, None) => break,
                (Some(true), None) if differs => return Ok(put(known, y, false) | new),
                (None, Some(true)) if differs => return Ok(put(known, x, false) | new),
                (Some(false), None) | (None, Some(false)) if differs => return Ok(new),
                (Some(full), None) => {
                    new |= put(known, y, full);
                    if full {
                        break;
                    }
                }
                (None, Some(full)) => {
                    new |= put(known, x, full);
                    if full {
                        break;
                    }
                }
            }
        }
        match self.want {
            Want::Seen if self.is_open(known) => Ok(new),
            Want::Seen => Err(Wrong),
            Want::Level => Ok(new),
            Want::Hidden => Ok(self.differ(known)? || new),
        }
    }

    /// Somewhere the two rows have to differ. When only one place is left for that, and one side of it is known, so is the other.
    fn differ(&self, known: &mut Known) -> Result<bool, Wrong> {
        let [a, b] = &self.rows;
        let all = a.iter().zip(b).filter(|(x, y)| x != y);
        let can = all.filter(|(x, y)| known[**x].is_none() || known[**x] != known[**y]);
        let can: Vec<(usize, usize)> = can.map(|(x, y)| (*x, *y)).collect();
        match can.as_slice() {
            [] => Err(Wrong),
            &[(x, y)] => Ok(match (known[x], known[y]) {
                (Some(full), None) => put(known, y, !full),
                (None, Some(full)) => put(known, x, !full),
                _ => false,
            }),
            _ => Ok(false),
        }
    }

    fn is_open(&self, known: &Known) -> bool {
        self.rows.iter().flatten().any(|i| known[*i].is_none())
    }

    /// The first box from the eye on that is not known.
    fn open(&self, known: &Known) -> Option<usize> {
        let [a, b] = &self.rows;
        let mut both = a.iter().zip(b).flat_map(|(x, y)| [*x, *y]);
        both.find(|i| known[*i].is_none())
    }
}

impl Search<'_> {
    fn followed(&self, known: &mut Known) -> Result<(), Wrong> {
        loop {
            let mut new = false;
            for pair in &self.pairs {
                new |= pair.follow(known)?;
            }
            if !new {
                return Ok(());
            }
        }
    }

    fn go(&mut self, mut known: Known) -> Res<()> {
        self.tries += 1;
        if self.tries > TRIES {
            return Err(stop(TOO_MANY, ""));
        }
        if self.followed(&mut known).is_err() {
            return Ok(());
        }
        let first = self.pairs.iter().find_map(|p| p.open(&known));
        let Some(open) = first.or_else(|| known.iter().position(Option::is_none)) else {
            let full = self.heap.iter().map(|h| known[*h] == Some(true)).collect();
            if self.can_be(&full) {
                self.found.push(full);
            }
            if self.found.len() > PARTS {
                return Err(stop(TOO_MANY, ""));
            }
            return Ok(());
        };
        for full in [true, false] {
            let mut next = known.clone();
            next[open] = Some(full);
            self.go(next)?;
        }
        Ok(())
    }

    /// One body whose pieces share more than an edge, and without a hollow that no view says anything about.
    fn can_be(&self, full: &Boxes) -> bool {
        hangs_together(self.net, full) && (!self.net.is_bare() || each_hollow_seen(self.net, full))
    }
}

/// On a sheet without any hidden line each hollow is seen by one of the views: that is what such a sheet is taken for elsewhere too
/// (look_hidden.rs), and the person is told so.
fn each_hollow_seen(net: &Net, full: &Boxes) -> bool {
    let mut seen = full.clone();
    for view in 0..net.looks.len() {
        let [wide, high] = net.cells(view);
        for cell in (0..wide).flat_map(|i| (0..high).map(move |j| [i, j])) {
            let row = net.row(view, cell);
            row.iter()
                .take_while(|b| !full[**b])
                .for_each(|b| seen[*b] = true);
        }
    }
    seen.iter().all(|s| *s)
}

fn hangs_together(net: &Net, full: &Boxes) -> bool {
    let places = |b: usize| {
        let [x, y, _] = net.n;
        [b % x, b / x % y, b / x / y]
    };
    let mut left = full.clone();
    let mut now: Vec<usize> = full.iter().position(|f| *f).into_iter().collect();
    now.iter().for_each(|b| left[*b] = false);
    while let Some(b) = now.pop() {
        let c = places(b);
        for a in 0..3 {
            for next in [c[a].checked_sub(1), Some(c[a] + 1)] {
                let Some(next) = next.filter(|i| *i < net.n[a]) else {
                    continue;
                };
                let mut d = c;
                d[a] = next;
                let d = net.at(d);
                if std::mem::take(&mut left[d]) {
                    now.push(d);
                }
            }
        }
    }
    if left.iter().any(|l| *l) || !full.iter().any(|f| *f) {
        return false;
    }
    // Four boxes around an edge, of which two that lie across are full.
    let edges = (0..net.boxes()).flat_map(|b| [(b, 0, 1), (b, 0, 2), (b, 1, 2)]);
    !edges.into_iter().any(|(b, p, q)| {
        let c = places(b);
        if c[p] + 1 >= net.n[p] || c[q] + 1 >= net.n[q] {
            return false;
        }
        let is = |i: usize, j: usize| {
            let mut d = c;
            (d[p], d[q]) = (c[p] + i, c[q] + j);
            full[net.at(d)]
        };
        is(0, 0) == is(1, 1) && is(0, 1) == is(1, 0) && is(0, 0) != is(0, 1)
    })
}

/// All parts that fit, in no order.
pub fn fits(net: &Net) -> Res<Vec<Boxes>> {
    let lines = at_lines(net);
    let mut of: Vec<usize> = (0..=net.boxes()).collect();
    for (view, mark, [a, b]) in &lines {
        if *mark == Mark::None && net.looks[*view].shows_hidden {
            for (x, y) in a.iter().zip(b) {
                let (x, y) = (root(&mut of, *x), root(&mut of, *y));
                // The outside stays the root of its heap.
                of[x.max(y)] = x.min(y);
            }
        }
    }
    let heap: Vec<usize> = (0..of.len()).map(|i| root(&mut of, i)).collect();
    let pairs = lines.into_iter().filter_map(|(view, mark, rows)| {
        let want = match mark {
            Mark::Seen => Want::Seen,
            Mark::Hidden => Want::Hidden,
            Mark::None if net.looks[view].shows_hidden => return None,
            Mark::None => Want::Level,
        };
        let rows = rows.map(|r| r.into_iter().map(|b| heap[b]).collect());
        Some(Pair { want, rows })
    });
    let mut known: Known = vec![None; heap.len()];
    // Only the first of each heap is asked about.
    for (i, h) in heap.iter().enumerate().filter(|(i, h)| i != *h) {
        debug_assert!(*h < i);
        known[i] = Some(false);
    }
    known[OUTSIDE] = Some(false);
    let mut search = Search {
        net,
        pairs: pairs.collect(),
        heap: heap[1..].to_vec(),
        found: Vec::new(),
        tries: 0,
    };
    search.go(known)?;
    if search.found.is_empty() {
        return Err(stop(STRANGE, ""));
    }
    Ok(search.found)
}
