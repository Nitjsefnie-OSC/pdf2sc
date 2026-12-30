//! The unit that a drawing names: by its words, by the units at its sizes, or by which of two numbers at a size was converted.
//! Provenance: the first two are a port of `unitOf` in `web/page/read.js`, of this repository; the last one is original code (#301).

use super::areas::Why;
use super::arrows::Arrows;
use super::callouts::callouts;
use super::dual::Dual;
use super::dual_text::part_rows;
use super::ground::Ground;
use super::letters::{tidy, upper};
use super::main_unit::Sign;
use super::read_steps::take;
use super::run::Run;
use super::seams::Seen;
use super::second::second_units;
use super::words_of::conversions;
use super::{Both, Unit, none, unit};
use std::collections::HashSet;

pub struct Named {
    pub unit: Option<(Unit, unit::By)>,
    pub units: Vec<Unit>,
    pub marks: unit::Marks,
    pub foreign: Option<&'static str>,
    pub both: Option<Both>,
    /// Which numbers of the sheet are one size in two units.
    pub dual: Dual,
    /// More than half of the sizes stand there in both units.
    pub is_both: bool,
    /// A person chose the unit.
    pub is_chosen: bool,
}

impl Named {
    /// The unit in which the page is read, when it is that of the sheet. A person who chose against the sheet has the last word:
    /// then its numbers stay as they are.
    pub fn own(&self, unit: Option<Unit>) -> Option<Unit> {
        unit.filter(|unit| self.unit.is_none_or(|by| by.0 == *unit))
    }
}

/// `views`, `tables`: see `Dual::of`.
fn named(
    runs: &[Run],
    others: &[Option<Why>],
    views: &[usize],
    tables: &HashSet<usize>,
    ground: &Ground,
) -> Named {
    let sayings: Vec<String> = runs
        .iter()
        .enumerate()
        .filter(|(i, r)| !r.text.starts_with('[') && !tables.contains(i))
        .map(|(_, r)| upper(&tidy(&r.text)))
        .collect();
    // The sizes say their unit too. They are asked on a copy: the pieces of a callout are put together for good only when the
    // unit is known, because a size of the other one has no value.
    let in_words = unit::units_of(&sayings);
    let before = match in_words[..] {
        [one] => Some(one),
        _ => None,
    };
    let (mut copy, mut whys) = (runs.to_vec(), others.to_vec());
    callouts(&mut copy, &mut whys, ground, before);
    let mut asked = take(&copy, &whys, before);
    let both = second_units(&mut asked, before, ground, &Dual::default()).into_iter();
    let both = both.filter_map(|s| s.both);
    let both = both.max_by(|a, b| a.apart.total_cmp(&b.apart));
    let marks = unit::marks_of(&asked);
    let dual = Dual::of(runs, others, views, tables);
    if let Some(main) = &dual.main {
        let by = match main.by {
            Sign::Note | Sign::Title => unit::By::Words,
            _ => unit::By::Sizes,
        };
        return Named {
            unit: Some((main.unit, by)),
            units: vec![main.unit],
            marks,
            foreign: None,
            both: dual.both.clone(),
            dual,
            is_both: false,
            is_chosen: false,
        };
    }
    let (unit, units) = unit::named(&in_words, marks);
    let foreign = if units.is_empty() {
        unit::foreign_of(&sayings, &asked)
    } else {
        None
    };
    Named {
        // Words that name one unit leave no choice.
        both: both.filter(|_| unit.is_some_and(|u| u.1 == unit::By::Sizes)),
        unit,
        units,
        marks,
        foreign,
        dual,
        is_both: false,
        is_chosen: false,
    }
}

/// What the sheet names, and the unit in which the page is read. The numbers that stand there in two units are put in order with it.
/// `chosen`, `tried`: see `read_as`.
pub(super) fn settled(
    seen: &mut Seen,
    arrows: &Arrows,
    chosen: Option<Unit>,
    tried: Option<Unit>,
) -> (Named, Option<Unit>) {
    let (runs, sheet) = (&mut seen.runs, &mut seen.sheet);
    part_rows(runs, &mut sheet.others);
    let tables = conversions(runs);
    for i in &tables {
        sheet.others[*i] = Some(Why::Table);
    }
    let tips: Vec<_> = arrows.all.iter().map(|a| a.tip).collect();
    let views = none::in_views(sheet, &tips, runs);
    let mut named = named(runs, &sheet.others, &views, &tables, &seen.ground);
    if let Some(unit) = tried {
        named.unit = named.unit.or(Some((unit, unit::By::Sizes)));
        named.units = vec![unit];
    }
    named.is_chosen = chosen.is_some();
    let unit = chosen.or(named.unit.map(|n| n.0));
    if let Some(unit) = unit {
        named.dual.put(runs, unit);
    }
    named.dual.free(runs, &mut sheet.others);
    (named, unit)
}
