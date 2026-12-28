//! What the texts about a general tolerance say together, and a note and a title block that both give one: they are compared for each
//! kind of size by itself, by the digits behind its point.
//! Provenance: port of `web/page/read-agree.js` and of `merged` and `together` in `web/page/read-general.js`, of this repository.

use super::doubt::Doubt;
use super::pattern::patterns;
use super::reading::About;
use super::statement::{For, Rule, Statement};
use super::{Kind, Note, Size};

/// Values that one sheet can have.
const MOST: usize = 12;

patterns! {
    BAR = new(r"[/⁄]");
    NUMBER = new(r"\d+[.,]\d+|[.,]\d+|\d+");
    THOUSANDS = new(r"^[1-9]\d{{0,2}},\d{{3}}$");
}

/// What the sheet says about all sizes: values, or a standard.
#[derive(Clone, Debug, PartialEq)]
pub struct Common {
    pub rules: Vec<Rule>,
    pub standard: Option<String>,
}

/// Do two rules speak of some of the same sizes? One for all does of each length, one for decimals of each number of them.
fn overlap(a: For, b: For) -> bool {
    match (a, b) {
        (For::Angles, _) | (_, For::Angles) => a == b,
        (For::All, _) | (_, For::All) => true,
        (For::Decimals(m), For::Decimals(n)) => m.is_none() || n.is_none() || m == n,
        _ => a == b,
    }
}

pub fn is_nothing(rule: &Rule) -> bool {
    rule.tolerance.upper == 0.0 && rule.tolerance.lower == 0.0
}

/// None when they do not agree.
pub fn together<'a>(all: impl Iterator<Item = &'a Statement> + Clone) -> Option<Common> {
    let mut rules: Vec<Rule> = Vec::new();
    for rule in all.clone().flat_map(|s| &s.rules) {
        if rules.contains(rule) {
            continue;
        }
        let differs = |o: &Rule| overlap(rule.of, o.of) && rule.tolerance != o.tolerance;
        if rules.len() >= MOST || is_nothing(rule) || rules.iter().any(differs) {
            return None;
        }
        rules.push(*rule);
    }
    let mut standards: Vec<&String> = all.filter_map(|s| s.standard.as_ref()).collect();
    standards.sort();
    standards.dedup();
    let one = match standards[..] {
        [] => None,
        [one] if rules.is_empty() => Some(one.clone()),
        _ => return None,
    };
    Some(Common {
        rules,
        standard: one,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sort {
    Decimals(usize),
    Fraction,
    Angle,
}

/// How the drawing shows a number: 3 decimals for .500, none for 40; nothing when that is not clear.
fn sort_of(text: &str) -> Option<Sort> {
    if BAR.is(text) {
        return Some(Sort::Fraction);
    }
    let all = NUMBER.all(text);
    let [number] = &all[..] else { return None };
    let number = number.all();
    let places = number
        .split_once(['.', ','])
        .map_or(0, |(_, behind)| behind.len());
    (!THOUSANDS.is(&number) && places <= 5).then_some(Sort::Decimals(places))
}

/// Do these words speak of a size of this kind?
fn speaks_of(of: For, sort: Sort) -> bool {
    match (sort, of) {
        (Sort::Angle, of) => of == For::Angles,
        (_, For::All) => true,
        (Sort::Fraction, of) => of == For::Fractions,
        (Sort::Decimals(n), For::Decimals(places)) => places.map_or(n > 0, |p| p == n),
        (Sort::Decimals(_), _) => false,
    }
}

/// The kinds of the sizes that a general tolerance is for; none when one of them is not clear. One with a tolerance of its own, a
/// basic size and one for reference need none. A depth is written as a note. A text that was not read is not clear, also when a
/// number stands in it.
fn sorts_of(sizes: &[Size], notes: &[Note]) -> Option<Vec<Sort>> {
    let is_unread = |d: &Doubt| matches!(d, Doubt::Unread(_) | Doubt::Strange);
    let need = |s: &&Size| s.tolerance.is_none() && !s.reference && !s.basic;
    let own = sizes.iter().filter(need).map(|s| match s.kind {
        Kind::Angle => Some(Sort::Angle),
        _ if s.doubts.iter().any(is_unread) => None,
        _ => sort_of(&s.text),
    });
    let depths = notes.iter().filter(|n| n.about == About::Depth);
    let all: Option<Vec<Sort>> = own.chain(depths.map(|n| sort_of(&n.text))).collect();
    all.filter(|a| !a.is_empty())
}

/// The rules for each kind of size that all of them agree about; none when they do not agree about a size of this sheet, or say
/// nothing about any.
pub fn agreed(rules: &[Rule], sizes: &[Size], notes: &[Note]) -> Option<Vec<Rule>> {
    let used = sorts_of(sizes, notes)?;
    let mut out = Vec::new();
    let mut is_used = false;
    let sorts = (0..=5).map(Sort::Decimals);
    for sort in sorts.chain([Sort::Fraction, Sort::Angle]) {
        let mut own = rules.iter().filter(|r| speaks_of(r.of, sort));
        let Some(first) = own.next() else { continue };
        if own.all(|r| r.tolerance == first.tolerance) {
            is_used |= used.contains(&sort);
            out.push(Rule {
                of: match sort {
                    Sort::Decimals(n) => For::Decimals(Some(n)),
                    Sort::Fraction => For::Fractions,
                    Sort::Angle => For::Angles,
                },
                ..*first
            });
        } else if used.contains(&sort) {
            return None;
        }
    }
    is_used.then_some(out)
}

#[cfg(test)]
mod tests {
    use super::super::statement::statement;
    use super::{Sort, sort_of, together};

    #[test]
    fn the_digits_behind_the_point_are_counted() {
        assert_eq!(sort_of("Ø.500"), Some(Sort::Decimals(3)));
        assert_eq!(sort_of("40"), Some(Sort::Decimals(0)));
        assert_eq!(sort_of("3 7/16"), Some(Sort::Fraction));
        assert!(sort_of("1,250").is_none() && sort_of("1.2 3.4").is_none());
    }

    #[test]
    fn texts_that_do_not_agree_say_nothing_together() {
        let say = |texts: &[&str]| {
            let all: Vec<_> = texts.iter().map(|t| statement(t)).collect();
            together(all.iter()).map(|c| c.rules.len())
        };
        assert_eq!(
            say(&["TOLERANCES .XX ±.01", "TOLERANCES .XXX ±.005"]),
            Some(2)
        );
        assert_eq!(say(&["TOLERANCES .XX ±.01", "TOLERANCES .XX ±.02"]), None);
        assert_eq!(say(&["TOLERANCES ±.01", "TOLERANCES .XX ±.02"]), None);
        assert_eq!(say(&["TOLERANCES ±.01", "ISO 2768-m"]), None);
    }
}
