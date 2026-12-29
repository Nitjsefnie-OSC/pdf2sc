//! The second unit of a size, right above or below it: 25.40 over 1.000.
//! Provenance: port of `secondUnit` and `sameTolerance` in `web/page/read-join.js`, of this repository.

use super::convert::{Two, Written};
use super::doubt::Doubt;
use super::geometry::round;
use super::ground::Ground;
use super::join::Item;
use super::levels::split;
use super::pattern::{Found, patterns};
use super::run::{Run, over};
use super::twice::may_count;
use super::value;
use super::words::read_drawn;
use super::{Both, Unit};

patterns! {
    PART = new(r"[.,](\d+)");
}

/// How many digits the text of a size has behind its point.
fn digits(item: &Item) -> i32 {
    let part = item.main.text.split(['.', ',']).nth(1);
    let digits = |p: &str| p.chars().take_while(char::is_ascii_digit).count();
    part.map_or(0, |p| digits(p) as i32)
}

/// The most digits that a number of this run has behind its point.
fn finest(r: &Run) -> i32 {
    let limits = r.limits.as_ref().or(r.pair.as_ref());
    let texts = limits.into_iter().flatten().chain([&r.text]);
    let long = |f: Found| f.group(1).map_or(0, |p| p.chars().count() as i32);
    texts.flat_map(|t| PART.all(t)).map(long).max().unwrap_or(0)
}

/// Do the tolerances of both units say the same? Each number is rounded by itself: at most by the last digit that its text has,
/// and never by a third.
fn is_same_tolerance(mm: &Item, inch: &Item) -> bool {
    let (Some(a), Some(b)) = (mm.main.tolerance, inch.main.tolerance) else {
        return true;
    };
    let last = |i: &Item| 10_f64.powi(-finest(&i.run));
    let slip = 0.6 * (25.4 * last(inch) + last(mm));
    [(a.upper, b.upper), (a.lower, b.lower)]
        .into_iter()
        .all(|(a, b)| {
            let b = 25.4 * b;
            (a - b).abs() <= slip.min(0.34 * a.abs().max(b.abs()) + 1e-9)
        })
}

/// Its number in the unit that stands at it. A size in the other unit than that of the drawing has no value of its own.
fn number_of(i: &Item) -> Option<f64> {
    let bare = |own: Unit| {
        let text = i.main.text.trim_start_matches(['Ø', 'R']);
        let ends = match own {
            Unit::Mm => ["mm", "mm"],
            Unit::Inch => ["in", "\""],
        };
        let number = ends.iter().find_map(|e| text.strip_suffix(e))?;
        value::value(number.trim_end()).ok()
    };
    i.main.value.or_else(|| bare(i.main.unit?))
}

fn can_be_one(i: &Item) -> bool {
    i.more.is_empty() && i.main.is_plain() && number_of(i).is_some_and(|v| v != 0.0)
}

/// Does each of them name its own unit, `a` millimeters and `b` inches?
fn both_named(a: &Item, b: &Item) -> bool {
    (a.main.unit, b.main.unit) == (Some(Unit::Mm), Some(Unit::Inch))
}

/// Are these the same size, `a` in millimeters and `b` in inches? Then whether only its rounded inches say so.
fn is_same(a: &Item, b: &Item, unit: Option<Unit>, ground: &Ground) -> Option<bool> {
    let (mm, inch) = (number_of(a)?, number_of(b)?);
    let (r, q) = (&a.run, &b.run);
    if (r.y - q.y).abs() > 2.0 * r.size || !r.same_way(q) || over(r, q) < 0.0 {
        return None;
    }
    // Square brackets say that it is a second unit: then only the last digit is rounded, .8 [.03].
    let bracket = [r, q].iter().any(|x| x.text.contains(['[', ']']));
    let miss = (mm / 25.4 - inch).abs();
    let named = both_named(a, b);
    if miss > 0.6 * 10_f64.powi(-digits(b)) || (unit.is_none() && !bracket && !named) {
        return None;
    }
    let same_sort = a.main.sort == b.main.sort;
    if !same_sort && a.main.signed && b.main.signed {
        return None;
    }
    // Whole inches and fractions are not rounded: 1" over 40 mm are two sizes.
    if named && digits(b) == 0 && miss > 0.01 * inch {
        return None;
    }
    // A small size over its rounded inches, 0.8 over .03, is asked about; not when a dimension line goes between them.
    let rough = !bracket && miss > if named { 0.01 } else { 0.03 } * inch;
    let (up, down) = if r.y > q.y { (r, q) } else { (q, r) };
    let may =
        unit == Some(Unit::Mm) && inch < 1.0 && digits(b) > digits(a) && digits(b) > 1 && same_sort;
    (!rough || named || (may && !split(ground, up, down))).then_some(rough)
}

/// Is the other number the one that stays, converted?
fn check(main: &mut Item, second: &Item, own: Unit) {
    let both = Written::of(&main.main.text).zip(Written::of(&second.main.text));
    let two = both.map(|(a, b)| Two::new(a, own, b));
    if let Some(two) = two.filter(|two| !two.agrees(own)) {
        main.main.doubt(Doubt::NotTheSame {
            own: main.main.text.clone(),
            other: second.run.text.clone(),
            apart: Some(two.apart()),
        });
    }
}

/// The size that stays covers both, and says what only the other one says.
fn cover(main: &mut Item, second: &Item, is_mm: bool, rough: bool) {
    let text = &second.run.text;
    let r = &second.run;
    let limits = r.limits.as_ref().or(r.pair.as_ref());
    let all: Vec<&str> = [text]
        .into_iter()
        .chain(limits.into_iter().flatten())
        .map(String::as_str)
        .collect();
    let read = &mut main.main;
    if may_count(text) {
        read.doubt(Doubt::MaybeCount(text.clone()));
        read.word(text.clone());
    } else {
        let said = if is_mm { "inches" } else { "millimeters" };
        read.told.push(format!(
            "Beside it stands the same size in {said}: {}.",
            all.join(" ")
        ));
    }
    if rough {
        read.doubt(Doubt::Rough(text.clone()));
    }
    let own = &second.main;
    let words = !own.words.is_empty() && own.words != main.main.words;
    let (mm, inch) = if is_mm {
        (&*main, second)
    } else {
        (second, &*main)
    };
    if !is_same_tolerance(mm, inch)
        || (own.tolerance.is_some() && main.main.tolerance.is_none())
        || own.count != main.main.count
        || words
    {
        main.main.doubt(Doubt::OtherSays(all.join(" ")));
        main.main.word(text.clone());
    }
    main.main.counted |= second.main.counted;
    main.own = Some(main.run.corners(0.0).map(round));
    let r = &mut main.run;
    (r.x0, r.x1) = (r.x0.min(second.run.x0), r.x1.max(second.run.x1));
    (r.low, r.high) = (r.low.min(second.run.low), r.high.max(second.run.high));
    r.row = None;
    r.from.extend(&second.run.from);
}

/// What it says in its own unit. In that of the drawing a tolerance of the other one is only a word.
fn in_its_unit(i: &Item) -> Item {
    let again = i.main.unit.map(|own| read_drawn(&i.run, Some(own)));
    let again = again.and_then(|reads| Item::of(i.id, i.run.clone(), reads));
    again.unwrap_or_else(|| i.clone())
}

/// A run that is only the second unit of another one.
pub struct Second {
    pub id: usize,
    /// It can also be a count.
    pub may_count: bool,
    /// When each of the two names its own unit, without brackets that say which one is the second.
    pub both: Option<Both>,
}

/// The two numbers as the sheet has them, and how far apart they are.
fn both_of(mm: &Item, inch: &Item) -> Option<Both> {
    let in_brackets = [mm, inch].iter().any(|i| i.run.text.contains(['[', ']']));
    if in_brackets || !both_named(mm, inch) {
        return None;
    }
    Some(Both {
        mm: mm.run.text.clone(),
        inch: inch.run.text.clone(),
        apart: (number_of(mm)? - 25.4 * number_of(inch)?).abs(),
    })
}

/// Takes these runs out of `items`.
pub fn second_units(items: &mut Vec<Item>, unit: Option<Unit>, ground: &Ground) -> Vec<Second> {
    let mut gone = vec![false; items.len()];
    let mut out = Vec::new();
    // Where some sizes name only one unit, it is the one of all: in the other they would have no number of their own.
    let named = |own: Unit| items.iter().filter(|i| i.main.unit == Some(own)).count();
    let more = named(Unit::Mm).cmp(&named(Unit::Inch));
    for i in 0..items.len() {
        for k in 0..items.len() {
            if i == k || gone[i] || gone[k] || !can_be_one(&items[i]) || !can_be_one(&items[k]) {
                continue;
            }
            let Some(rough) = is_same(&items[i], &items[k], unit, ground) else {
                continue;
            };
            // Without a unit the number without brackets is the size, and the two together say its unit. When both name
            // their units, it is the unit that more sizes name, or else that of the one above.
            let (r, q) = (&items[i].run, &items[k].run);
            let in_brackets = |r: &Run| r.text.starts_with('[');
            let first = more.then(r.y.total_cmp(&q.y)).is_gt();
            let first = both_named(&items[i], &items[k]) && !in_brackets(r) && first;
            let bare = if in_brackets(q) || first {
                Unit::Mm
            } else {
                Unit::Inch
            };
            let own = unit.unwrap_or(bare);
            let is_mm = own == Unit::Mm;
            let (main, other) = if is_mm { (i, k) } else { (k, i) };
            gone[other] = true;
            let second = in_its_unit(&items[other]);
            out.push(Second {
                id: second.id,
                may_count: may_count(&second.run.text),
                both: both_of(&items[i], &items[k]),
            });
            let main = &mut items[main];
            if unit.is_none() {
                main.main.unit.get_or_insert(own);
            }
            check(main, &second, own);
            cover(main, &second, is_mm, rough);
        }
    }
    let mut left = gone.into_iter();
    items.retain(|_| !left.next().unwrap_or(false));
    out
}
