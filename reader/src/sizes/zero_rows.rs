//! Which numbers stand together in a row of sizes from one zero edge (#370), by their lines (zero_lines.rs) and their places alone. The 0
//! of a row is taken out of the sizes: it is a place. What only looks like a row, as a scale bar, is left alone.
//! Provenance: original code; the rules are those of the issue.

use super::Unit;
use super::areas::{Sheet, Why};
use super::arrows::Arrows;
use super::ground::Ground;
use super::join::Item;
use super::level::is_zero;
use super::reading::Sort;
use super::run::Run;
use super::words::read_drawn;
use super::zero_edge::Tie;
use super::zero_lines::{Stub, stubs_at};
use std::collections::{BTreeMap, HashMap};

/// Points: two places that are one.
pub const ONE: f64 = 0.6;
/// In heights of the letters: the marks of a scale bar are not longer.
const MARK: f64 = 1.5;

const MINUS: [char; 2] = ['-', '\u{2212}'];

/// The sign of a centre line before a 0, as one sign or as its letters, of which one can stand apart.
const CENTRE: [&str; 4] = ["\u{2104}", "CL", "C L", "L"];

/// The same behind a number.
const BEHIND: [&str; 4] = ["\u{2104}", "CL", "C L", "C"];

/// The number beside the sign of a centre line: a 0 behind it, or any number before it.
fn at_centre(text: &str) -> Option<&str> {
    let zero = CENTRE.iter().find_map(|c| text.strip_prefix(c));
    let zero = zero.map(str::trim).filter(|t| is_zero(t));
    zero.or_else(|| {
        let rest = BEHIND.iter().find_map(|c| text.strip_suffix(c))?;
        Some(rest.trim()).filter(|t| t.ends_with(|c: char| c.is_ascii_digit()))
    })
}

/// The lines of one number, the likelier one first.
pub struct Number {
    /// Of its item.
    pub item: usize,
    pub value: f64,
    pub row: usize,
    pub lines: Vec<Stub>,
}

/// The rows of a page.
pub struct Rows {
    pub numbers: Vec<Number>,
    pub zeros: Vec<(usize, Stub)>,
    /// How many items there are without the numbers that were set aside for another reason, which stand behind them.
    pub before: usize,
    /// That reason, by the number of the run.
    freed: BTreeMap<usize, Why>,
}

/// Two numbers of one row: on the same side of the part, their lines run the same way, and they stand side by side.
fn is_beside(a: &Stub, b: &Stub) -> bool {
    let more = a.em.max(b.em);
    a.k == b.k && a.out == b.out && a.text[0] - more < b.text[1] && b.text[0] - more < a.text[1]
}

/// Of each line the number of its row.
fn rows_of(lines: &[Stub]) -> Vec<usize> {
    let mut row: Vec<usize> = (0..lines.len()).collect();
    for i in 0..lines.len() {
        for j in 0..i {
            if row[i] != row[j] && is_beside(&lines[i], &lines[j]) {
                let (old, new) = (row[i].max(row[j]), row[i].min(row[j]));
                row.iter_mut().filter(|r| **r == old).for_each(|r| *r = new);
            }
        }
    }
    row
}

/// The bar that says how long 10 mm are on the paper: short marks in even steps, whose numbers go up evenly.
fn is_bar(all: &[(f64, Stub)]) -> bool {
    let mut all = all.to_vec();
    all.sort_by(|a, b| a.1.at.total_cmp(&b.1.at));
    let steps = |of: &dyn Fn(&(f64, Stub)) -> f64, slip: f64| {
        let first = of(&all[1]) - of(&all[0]);
        let even = |w: &[(f64, Stub)]| (of(&w[1]) - of(&w[0]) - first).abs() <= slip;
        all.windows(2).all(even)
    };
    all.len() >= 3
        && all.iter().all(|(_, s)| s.long <= MARK * s.em)
        && steps(&|x| x.1.at, ONE)
        && steps(&|x| x.0, 1e-6)
}

/// A number that another step set aside, read as a size: one behind a minus, which stands on the other side of its zero, and one
/// among many lines, which looks like a table.
fn aside(runs: &[Run], id: usize, why: Option<Why>, unit: Option<Unit>) -> Option<(Item, Why)> {
    let why = why?;
    let mut run = runs[id].clone();
    match why {
        Why::Note => {
            run.whole = Some(run.text.clone());
            let bare = run.text.strip_prefix(MINUS).map(str::trim);
            run.text = bare.or_else(|| at_centre(&run.text))?.into();
        }
        Why::Table | Why::Zone | Why::Outside => {}
        _ => return None,
    }
    let is_number = |c: char| c.is_ascii_digit() || matches!(c, '.' | ',');
    if !run.text.starts_with(is_number) || run.nil {
        return None;
    }
    let reads = read_drawn(&run, unit);
    let mut item = Item::of(id, run, reads)?;
    if runs[id].text.starts_with(MINUS) {
        let told = "A minus stands before it: it lies on the other side of the zero.";
        item.main.told.push(told.into());
    }
    Some((item, why))
}

/// What the item says as a number of a row. A 0 alone has no value as a size.
fn value_of(item: &Item) -> Option<f64> {
    if is_zero(&item.run.text) {
        return Some(0.0);
    }
    let is_plain = item.main.sort == Sort::Length && !item.main.loose;
    item.main.value.filter(|v| is_plain && *v > 0.0)
}

impl Rows {
    /// Takes the zeros of the rows out of the items, and puts what was set aside and has such a line behind them.
    pub fn new(
        items: &mut Vec<Item>,
        runs: &[Run],
        sheet: &mut Sheet,
        (ground, arrows): (&Ground, &Arrows),
        unit: Option<Unit>,
    ) -> Self {
        let lines_of = |i: &Item| {
            let lines = value_of(i).map(|v| (v, stubs_at(i.id, &i.run, ground, arrows)));
            lines.filter(|(_, l)| !l.is_empty())
        };
        let mut found: Vec<(f64, Vec<Stub>)> = items.iter().filter_map(lines_of).collect();
        let mut others = Vec::new();
        for (id, why) in sheet.others.iter().enumerate() {
            // With a minus it is a loose text among the items, or a note already.
            let text = &runs[id].text;
            let is_loose = text.starts_with(MINUS) || at_centre(text).is_some();
            let why = why.or(is_loose.then_some(Why::Note));
            let Some((item, why)) = aside(runs, id, why, unit) else {
                continue;
            };
            if let Some(lines) = lines_of(&item) {
                found.push(lines);
                others.push((item, why));
            }
        }
        let first: Vec<Stub> = found.iter().map(|f| f.1[0]).collect();
        let row = rows_of(&first);
        let of_row = |r: usize| -> Vec<(f64, Stub)> {
            let all = found.iter().zip(&row).filter(|(_, o)| **o == r);
            all.map(|(f, _)| (f.0, f.1[0])).collect()
        };
        let bars: Vec<bool> = row.iter().map(|r| is_bar(&of_row(*r))).collect();
        // A 0 without any number along the same way is no zero of anything.
        let has_numbers = |s: &Stub| {
            let mut all = found.iter().zip(&bars);
            all.any(|(f, bar)| !bar && f.0 != 0.0 && f.1[0].k == s.k)
        };
        let (mut zeros, mut numbers) = (Vec::new(), Vec::new());
        for (((value, lines), r), bar) in found.iter().zip(&row).zip(&bars) {
            if *bar {
                continue;
            }
            if *value != 0.0 {
                numbers.push((*r, *value, lines.clone()));
            } else if has_numbers(&lines[0]) {
                zeros.push((*r, lines[0]));
            }
        }
        let is_nil = |id: usize| zeros.iter().any(|z: &(usize, Stub)| z.1.id == id);
        let is_number = |id: usize| numbers.iter().any(|n| n.2[0].id == id);
        let freed = others.iter().map(|(i, why)| (i.id, *why)).collect();
        items.retain(|i| !is_nil(i.id) && !others.iter().any(|o| o.0.id == i.id));
        let before = items.len();
        for (item, _) in others {
            if is_number(item.id) {
                sheet.others[item.id] = None;
                items.push(item);
            }
        }
        for (_, zero) in &zeros {
            sheet.others[zero.id] = Some(Why::Nil);
        }
        let at: HashMap<usize, usize> = items.iter().enumerate().map(|(n, i)| (i.id, n)).collect();
        let numbers = numbers.into_iter().filter_map(|(row, value, lines)| {
            let item = *at.get(&lines[0].id)?;
            Some(Number {
                item,
                value,
                row,
                lines,
            })
        });
        Self {
            numbers: numbers.collect(),
            zeros,
            before,
            freed,
        }
    }

    /// What was set aside goes back there, unless it is as far from a zero as it says, or has a minus and a zero. One that stands in
    /// a row with others that fit is told, not dropped.
    pub fn close(&self, items: &mut Vec<Item>, sheet: &mut Sheet, ties: &mut Vec<Tie>) {
        let row_of: HashMap<usize, usize> = self.numbers.iter().map(|n| (n.item, n.row)).collect();
        let fitting = |row: usize| {
            let its = ties.iter().filter(|t| row_of.get(&t.item) == Some(&row));
            its.filter(|t| t.fits).count()
        };
        let is_kept = |n: usize, item: &Item| {
            let tie = ties.iter().find(|t| t.item == n);
            let whole = item.run.whole.as_ref();
            let minus = whole.is_some_and(|w| w.starts_with(MINUS));
            let many = || row_of.get(&n).is_some_and(|r| fitting(*r) >= 2);
            tie.is_some_and(|t| t.fits || minus || many())
        };
        let all = items.iter().enumerate();
        let kept: Vec<bool> = all.map(|(n, i)| n < self.before || is_kept(n, i)).collect();
        for (item, _) in items.iter().zip(&kept).filter(|(_, kept)| !**kept) {
            sheet.others[item.id] = self.freed.get(&item.id).copied();
        }
        if ties.is_empty() {
            for (_, zero) in &self.zeros {
                let why = self.freed.get(&zero.id).copied();
                sheet.others[zero.id] = why.or(Some(Why::Nil));
            }
        }
        ties.retain(|t| kept[t.item]);
        for t in ties.iter_mut() {
            t.item = kept[..t.item].iter().filter(|k| **k).count();
        }
        let mut each = kept.iter();
        items.retain(|_| each.next() == Some(&true));
    }
}
