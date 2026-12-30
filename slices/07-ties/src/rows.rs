//! Two checks that need no scale. The numbers of a row add up to the number over all of them; and the same two edges have
//! the same number, in one view and in two that stand in line. Both look only at ties that were made, and both raise a doubt, never
//! a change.
//! Provenance: original code. That a size is given once and that a second one may not disagree is rule 158 of
//! docs/standards/RULES.md on the branch `issue-301-rules`; the sum of a row is school arithmetic.

use crate::doubt::Doubt;
use crate::drawn::Number;
use crate::geometry::{cross, dot, minus, unit};
use crate::looks::Looks;
use crate::places::{Place, Way};
use crate::scales::decimals;
use crate::whole::is_drawn;
use pdf2sc_sheet::{Point, Shows, Sort};

/// Two ends are one, in points.
const SAME: f64 = 1.0;
/// So far off can a value be that was converted and kept with six digits.
const NOISE: f64 = 1e-6;
/// No more rows are tried for one size.
const MOST_TRIES: usize = 2000;
/// So many looks a pair of sizes that disagree costs: its two doubts are kept.
const PAIR: usize = 1000;

/// A tied size between two tips: its number, its direction, and from where to where it goes along it.
struct Laid {
    number: usize,
    view: Option<usize>,
    way: Point,
    low: f64,
    high: f64,
    value: f64,
    /// Half of the last digit that is written.
    rounded: f64,
}

fn laid(numbers: &[&Number], places: &[Place], at: &[Option<usize>]) -> Vec<Laid> {
    let mut out = Vec::new();
    for (n, place) in at.iter().enumerate() {
        let Some(place) = place.map(|p| &places[p]) else {
            continue;
        };
        let reading = &numbers[n].reading;
        let is_length = place.span.shows == Shows::Length && place.way != Way::Leader;
        if !is_length || !is_drawn(numbers[n]) || reading.sort == Sort::Radius {
            continue;
        }
        let Some(mut way) = unit(minus(place.tips[1], place.tips[0])) else {
            continue;
        };
        if way[0] < -1e-6 || (way[0].abs() <= 1e-6 && way[1] < 0.0) {
            way = [-way[0], -way[1]];
        }
        let (a, b) = (dot(place.tips[0], way), dot(place.tips[1], way));
        out.push(Laid {
            number: n,
            view: place.span.view,
            way,
            low: a.min(b),
            high: a.max(b),
            value: reading.value.unwrap_or(0.0),
            rounded: 0.5
                * 10f64.powi(-(decimals(&reading.text, reading.value.unwrap_or(0.0)) as i32)),
        });
    }
    out
}

/// Walks from `at` to the end of `whole` over sizes that follow each other, and gives each row that gets there. False: the
/// tries of the size or the looks of the sheet are used up, and there may be more rows.
fn walk(
    all: &[Laid],
    whole: &Laid,
    at: f64,
    row: &mut Vec<usize>,
    found: &mut Vec<Vec<usize>>,
    tries: &mut usize,
    looks: &mut Looks,
) -> bool {
    if looks.spend(all.len() + row.len()).is_none() {
        return false;
    }
    if (at - whole.high).abs() <= SAME {
        if row.len() >= 2 {
            found.push(row.clone());
        }
        return true;
    }
    for (i, one) in all.iter().enumerate() {
        let follows = one.view == whole.view
            && cross(one.way, whole.way).abs() < 0.02
            && (one.low - at).abs() <= SAME
            && one.high <= whole.high + SAME
            && one.number != whole.number
            && !row.contains(&i);
        if !follows {
            continue;
        }
        if *tries >= MOST_TRIES {
            return false;
        }
        *tries += 1;
        row.push(i);
        let is_done = walk(all, whole, one.high, row, found, tries, looks);
        row.pop();
        if !is_done {
            return false;
        }
    }
    true
}

/// Can the last digits of the members explain that a row differs from the size over all of it by so much? Three members or
/// more, and no more than one of the last digit of each. Some(true): their decimals alone do, and the size over all has the
/// mark. Some(false): only whole numbers do, less than one each, and each size of the row has it.
/// The rule: https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8198681222, and for whole numbers
/// https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8199953700 (docs/decisions/301-sanity.md).
fn rounded(members: &[&Laid], differs: f64) -> Option<bool> {
    if members.len() < 3 {
        return None;
    }
    let digits = |some: &dyn Fn(&Laid) -> bool| -> f64 {
        let of = members.iter().filter(|m| some(m));
        of.map(|m| 2.0 * m.rounded).sum()
    };
    if differs <= digits(&|m| m.rounded < 0.5) + 1e-9 {
        return Some(true);
    }
    (differs < digits(&|_| true) - 1e-9).then_some(false)
}

/// The doubts of the ties, each with the number that it is about. `at`: the place of each number, or none.
/// `in_line`: are these two views in one group?
pub fn checked(
    numbers: &[&Number],
    places: &[Place],
    at: &[Option<usize>],
    in_line: &dyn Fn(usize, usize) -> bool,
) -> Vec<(usize, Doubt)> {
    let all = laid(numbers, places, at);
    let mut out: Vec<Vec<Doubt>> = vec![Vec::new(); numbers.len()];
    // One limit for the whole sheet: a hostile one has thousands of sizes with thousands of rows under each.
    let mut looks = Looks::new();
    for whole in &all {
        if add_up(&all, whole, &mut out, &mut looks).is_none() {
            out[whole.number].push(Doubt::RowNotChecked);
        }
    }
    for (i, a) in all.iter().enumerate() {
        if compare(a, &all[i + 1..], in_line, &mut out, &mut looks).is_none() {
            // From here on nobody knows which of them agree.
            for b in &all[i..] {
                if !out[b.number].contains(&Doubt::RowNotChecked) {
                    out[b.number].push(Doubt::RowNotChecked);
                }
            }
            break;
        }
    }
    let of_one = |(n, doubts): (usize, Vec<Doubt>)| doubts.into_iter().map(move |d| (n, d));
    out.into_iter().enumerate().flat_map(of_one).collect()
}

/// The doubts of the rows under one size. None: not all of them were added up.
fn add_up(all: &[Laid], whole: &Laid, out: &mut [Vec<Doubt>], looks: &mut Looks) -> Option<()> {
    let (mut row, mut found, mut tries) = (Vec::new(), Vec::new(), 0);
    let is_done = walk(
        all, whole, whole.low, &mut row, &mut found, &mut tries, looks,
    );
    for row in found {
        looks.spend(row.len())?;
        let sum: f64 = row.iter().map(|i| all[*i].value).sum();
        let differs = (sum - whole.value).abs();
        if differs <= NOISE * (row.len() + 1) as f64 {
            continue;
        }
        let members: Vec<&Laid> = row.iter().map(|i| &all[*i]).collect();
        let (doubt, only_whole) = match rounded(&members, differs) {
            Some(decimals) => (Doubt::RowRounded { parts_say: sum }, decimals),
            None => (Doubt::RowOff { parts_say: sum }, false),
        };
        let parts = members.iter().map(|m| m.number).filter(|_| !only_whole);
        for n in parts.chain([whole.number]) {
            looks.spend(out[n].len())?;
            if !out[n].contains(&doubt) {
                out[n].push(doubt.clone());
            }
        }
    }
    is_done.then_some(())
}

/// The doubts of one size and of those `after` it that are for the same two edges. None: not all of them were compared.
fn compare(
    a: &Laid,
    after: &[Laid],
    in_line: &dyn Fn(usize, usize) -> bool,
    out: &mut [Vec<Doubt>],
    looks: &mut Looks,
) -> Option<()> {
    looks.spend(after.len())?;
    for b in after {
        let (Some(v), Some(w)) = (a.view, b.view) else {
            continue;
        };
        let same_edges = (v == w || in_line(v, w))
            && cross(a.way, b.way).abs() < 0.02
            && (a.low - b.low).abs() <= SAME
            && (a.high - b.high).abs() <= SAME;
        if same_edges && (a.value - b.value).abs() > 2.0 * NOISE {
            looks.spend(PAIR)?;
            let doubt = |says: f64| {
                if v == w {
                    Doubt::SameEdges { says }
                } else {
                    Doubt::OtherView { says }
                }
            };
            out[a.number].push(doubt(b.value));
            out[b.number].push(doubt(a.value));
        }
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use pdf2sc_sheet::{Area, Holds, Reading, Span};

    /// Each size from here to there on the page, with its value: what is checked, and how long it took.
    fn timed(sizes: &[(f64, f64, f64)]) -> (Vec<(usize, Doubt)>, f64) {
        let number = |value: f64| Number {
            reading: Reading {
                run: 0,
                sort: Sort::Length,
                text: format!("{value}"),
                value: Some(value),
                limits: None,
                count: 1,
                counted: false,
                reference: false,
                unit: None,
                holds: Holds::Here,
            },
            area: Area::of([0.0; 4]),
            turn: 0.0,
        };
        let place = |from: f64, to: f64| Place {
            span: Span {
                view: Some(0),
                from: [from, 0.0],
                to: [to, 0.0],
                shows: Shows::Length,
            },
            tips: [[from, 0.0], [to, 0.0]],
            way: Way::Inside,
            arms: Vec::new(),
            lead: None,
            touched: true,
        };
        let numbers: Vec<Number> = sizes.iter().map(|s| number(s.2)).collect();
        let places: Vec<Place> = sizes.iter().map(|s| place(s.0, s.1)).collect();
        let at: Vec<Option<usize>> = (0..sizes.len()).map(Some).collect();
        let start = std::time::Instant::now();
        let numbers: Vec<&Number> = numbers.iter().collect();
        let out = checked(&numbers, &places, &at, &|_, _| false);
        (out, start.elapsed().as_secs_f64())
    }

    fn is_marked(out: &[(usize, Doubt)], size: usize) -> bool {
        out.contains(&(size, Doubt::RowNotChecked))
    }

    #[test]
    fn thousands_of_sizes_with_thousands_of_rows_take_no_minutes() {
        // 11 steps, each given twice, and 4000 sizes over all of them: each of those has 2048 rows, and each try looks at
        // every size of the sheet.
        let step = |i: usize| (i as f64 * 30.0, i as f64 * 30.0 + 30.0, 15.0);
        let mut sizes: Vec<(f64, f64, f64)> = (0..22).map(|i| step(i / 2)).collect();
        sizes.resize(4022, (0.0, 330.0, 165.0));
        let (out, took) = timed(&sizes);
        assert!(took < 20.0, "{took} s");
        assert!((22..4022).step_by(100).all(|n| is_marked(&out, n)));
    }

    #[test]
    fn thousands_of_sizes_that_disagree_do_not_fill_the_memory() {
        // Each two of them disagree: that would be 25 million doubts.
        let sizes: Vec<(f64, f64, f64)> = (1..=5000).map(|i| (0.0, 330.0, f64::from(i))).collect();
        let (out, took) = timed(&sizes);
        assert!(
            out.len() < 1_000_000 && took < 20.0,
            "{}, {took} s",
            out.len()
        );
        let mut marked: Vec<usize> = out.iter().map(|d| d.0).collect();
        marked.dedup();
        assert_eq!(marked.len(), 5000);
    }
}
