//! Which zero a number of a row is measured from (#370). One rule for a zero of its own row and for one of another row: the number fits
//! it, and nothing else on the page says that another place can be meant. Else it keeps that zero, with a doubt.
//! Provenance: original code; the rules are those of the issue and of docs/decisions/370-zero-edge.md.

use super::doubt::Doubt;
use super::scale::is_off;
use super::zero_lines::Stub;
use super::zero_rows::{Number, ONE, Rows};
use std::collections::{BTreeSet, HashMap};

/// So many numbers say together where their zero is.
const VOTES: usize = 3;
/// More numbers in one row are not looked through for the place that most of them say.
const MOST: usize = 60;

/// The zero of a number, on the page, with its line when there is one.
pub struct Zero {
    pub at: f64,
    pub line: Option<[f64; 2]>,
    pub doubt: Option<Doubt>,
}

/// What a number of a row says before its own zero is known.
struct Hint {
    /// It fits no zero of the page.
    lost: bool,
    /// It fits a zero, and no other one of the row of that zero stands between them. Those of other rows can stand anywhere.
    clear: bool,
}

/// What the rows of a page say in this scale.
pub struct Meant<'a> {
    rows: &'a Rows,
    scale: f64,
    /// One for each number.
    hints: Vec<Hint>,
    /// Of each row the place where most of its numbers say that their zero is, when no zero of that row stands there.
    most: HashMap<usize, f64>,
}

fn is_apart(a: f64, b: f64) -> bool {
    (a - b).abs() > ONE
}

fn is_between(p: f64, a: f64, b: f64) -> bool {
    a.min(b) + ONE < p && p < a.max(b) - ONE
}

impl<'a> Meant<'a> {
    pub fn new(rows: &'a Rows, scale: f64) -> Self {
        let hints = rows.numbers.iter().map(|n| hint(rows, n, scale)).collect();
        let mut all = Self {
            rows,
            scale,
            hints,
            most: HashMap::new(),
        };
        let each: BTreeSet<usize> = rows.numbers.iter().map(|n| n.row).collect();
        for row in each {
            let mut own = rows.zeros.iter().filter(|z| z.0 == row);
            if let Some((at, _)) = rows.voted(row, Some(scale))
                && !own.any(|z| all.is_that_zero(row, at, z.1.at))
            {
                all.most.insert(row, at);
            }
        }
        all
    }

    /// Is the place that most numbers of a row say this zero? A long number may be off by more than a line is wide: when each of those
    /// that say the place fits the zero too, they do not tell the two apart.
    fn is_that_zero(&self, row: usize, at: f64, zero: f64) -> bool {
        let fits = |n: &Number, p: f64| !is_off(n.value, (n.lines[0].at - p).abs(), self.scale);
        let its = self.rows.numbers.iter().filter(|n| n.row == row);
        let mut say = its.filter(|n| !n.lines[0].short && fits(n, at));
        !is_apart(at, zero) || say.all(|n| fits(n, zero))
    }

    /// The zero that this line of the number is measured from, when the number fits one: one of its own row goes first, then the
    /// nearest. It has a doubt when another place fits as well, or when another one is likelier.
    pub fn zero_of(&self, n: &Number, line: &Stub) -> Option<Zero> {
        let away = |z: &Stub| (line.at - z.at).abs();
        let fits = |at: f64| !is_off(n.value, (line.at - at).abs(), self.scale);
        let its_way = || self.rows.zeros.iter().filter(|z| z.1.k == line.k);
        let fitting: Vec<&(usize, Stub)> = its_way().filter(|z| fits(z.1.at)).collect();
        let (row, zero) = fitting.iter().min_by(|a, b| {
            let own_first = (a.0 != n.row).cmp(&(b.0 != n.row));
            own_first.then(away(&a.1).total_cmp(&away(&b.1)))
        })?;
        let most = self.most.get(&n.row).copied();
        let most = most.filter(|at| !self.is_that_zero(n.row, *at, zero.at));
        let mut others = fitting.iter().map(|z| z.1.at).chain(most);
        let doubt = if others.any(|at| is_apart(at, zero.at) && fits(at))
            || self.fits_with_lost(n, line, zero.at)
        {
            Some(Doubt::TwoZeros)
        } else {
            let is_strange = *row != n.row && its_way().any(|z| z.0 == n.row)
                || most.is_some()
                || self.is_across(n, line.at, (*row, zero));
            is_strange.then_some(Doubt::OtherZero)
        };
        Some(Zero {
            at: zero.at,
            line: Some(zero.piece),
            doubt,
        })
    }

    /// The line of a zero can be one that was not found. Then the numbers that are measured from it fit no zero of the page. Do some
    /// of this row say together with this number that their zero is at another place than this one?
    fn fits_with_lost(&self, n: &Number, line: &Stub, zero: f64) -> bool {
        let long = n.value / self.scale;
        let places = [line.at - long, line.at + long];
        places.into_iter().filter(|p| is_apart(*p, zero)).any(|p| {
            let each = self.rows.numbers.iter().zip(&self.hints);
            let lost = each.filter(|(o, hint)| hint.lost && o.row == n.row);
            let fits = |o: &Number| !is_off(o.value, (o.lines[0].at - p).abs(), self.scale);
            lost.filter(|(o, _)| o.item != n.item && fits(o)).count() + 1 >= VOTES
        })
    }

    /// Two views side by side are one row with two zeros. Does the way from this place to its zero lead over another zero, or over a
    /// number of its row that is measured from another one? Then it is likelier that the number fits this zero by chance. A number
    /// that passes over a zero itself says nothing about the others. When the number fits a zero of its own row, those of other views
    /// above or below it can stand anywhere; when it does not, each zero could be meant.
    fn is_across(&self, n: &Number, at: f64, (row, zero): (usize, &Stub)) -> bool {
        let of_another = |(o, hint): (&Number, &Hint)| {
            let its = o.lines[0].at;
            let fits = !is_off(o.value, (its - zero.at).abs(), self.scale);
            o.row == n.row && hint.clear && is_between(its, at, zero.at) && !fits
        };
        let counts = |z: &&(usize, Stub)| z.1.k == zero.k && (row != n.row || z.0 == row);
        let mut zeros = self.rows.zeros.iter().filter(counts);
        zeros.any(|z| is_between(z.1.at, at, zero.at))
            || self.rows.numbers.iter().zip(&self.hints).any(of_another)
    }
}

fn hint(rows: &Rows, n: &Number, scale: f64) -> Hint {
    let line = &n.lines[0];
    let zeros = rows.zeros.iter().filter(|z| z.1.k == line.k);
    let zeros: Vec<&(usize, Stub)> = zeros.collect();
    let fits = |z: &&&(usize, Stub)| !is_off(n.value, (line.at - z.1.at).abs(), scale);
    let fitting: Vec<_> = zeros.iter().filter(fits).collect();
    let is_clear = |z: &(usize, Stub)| {
        let mut its = zeros.iter().filter(|o| o.0 == z.0);
        !its.any(|o| is_between(o.1.at, line.at, z.1.at))
    };
    Hint {
        lost: !line.short && fitting.is_empty(),
        clear: fitting.iter().any(|z| is_clear(z)),
    }
}

impl Rows {
    /// Where most numbers of a row say that their zero is, and with which scale. None when two places are as good.
    pub fn voted(&self, row: usize, scale: Option<f64>) -> Option<(f64, f64)> {
        let all: Vec<(f64, f64)> = self
            .numbers
            .iter()
            .filter(|n| n.row == row && !n.lines[0].short)
            .map(|n| (n.value, n.lines[0].at))
            .collect();
        if !(VOTES..=MOST).contains(&all.len()) {
            return None;
        }
        let mut scales: Vec<f64> = scale.into_iter().collect();
        if scale.is_none() {
            for (i, a) in all.iter().enumerate() {
                let by = |b: &(f64, f64)| ((a.0 - b.0) / (a.1 - b.1)).abs();
                let by = all[..i].iter().map(by);
                scales.extend(by.filter(|s| s.is_finite() && *s > 0.0));
            }
        }
        let mut best: Option<(usize, f64, f64)> = None;
        let mut second = 0;
        for by in scales {
            for (value, at) in &all {
                for zero in [at - value / by, at + value / by] {
                    let fits = |n: &&(f64, f64)| !is_off(n.0, (n.1 - zero).abs(), by);
                    let votes = all.iter().filter(fits).count();
                    match best {
                        Some(b) if (b.1 - zero).abs() < 2.0 * ONE => {
                            if votes > b.0 {
                                best = Some((votes, zero, by));
                            }
                        }
                        Some(b) if votes <= b.0 => second = second.max(votes),
                        _ => {
                            second = best.map_or(0, |b| b.0);
                            best = Some((votes, zero, by));
                        }
                    }
                }
            }
        }
        let (votes, zero, by) = best?;
        (votes >= VOTES && votes > second && 2 * votes > all.len()).then_some((zero, by))
    }
}
