//! 3 x 33.33 = 100: a chain that differs from its total by no more than one of the last decimal of each of its members (#301).
//! None of the numbers is wrong, so there is a part. It goes by the total, one size of the chain follows from the others, and both
//! are said: the person sees it before and after.
//! Provenance: original code; school arithmetic. Decision: docs/decisions/301-sanity.md.

use super::given::Sizes;
use super::num::sizes_in;
use super::places::{APART, NEARLY};
use super::plan::Plan;
use super::sane::rounded;
use super::{Given, Res, Stop};
use crate::file::{File, Kind};
use crate::general::Role;
use crate::holds::role;

/// So many chains of one part are looked at.
const MOST: usize = 8;

/// The size that follows from the others, and the total, by their places in `used`. None when the rounding does not explain it.
fn follows(file: &File, all: &Sizes, why: &Stop) -> Option<(usize, usize)> {
    if ![NEARLY, APART].contains(&why.rule.as_str()) {
        return None;
    }
    let named: Vec<usize> = sizes_in(&why.about).collect();
    let mine = |s: &&Given| named.contains(&s.size);
    let chain: Vec<&Given> = all.used.iter().filter(mine).collect();
    // One for reference has its own rule (reference.rs): it gives way.
    let is_length = |s: &&Given| {
        let own = role(&file.dimensions[s.size]) != Some(Role::Reference);
        own && s.kind == Kind::Length && s.points.len() == 2 && s.count == 1
    };
    // Two sizes of one place contradict each other, however little.
    if chain.len() < 3 || chain.len() != named.len() || !chain.iter().all(is_length) {
        return None;
    }
    let total = chain.iter().max_by(|a, b| a.value.total_cmp(&b.value))?;
    let parts = chain.iter().filter(|s| s.size != total.size);
    let sum: f64 = parts.clone().map(|s| s.value).sum();
    // One of the last decimal for each member of the chain: twice the half that rounding hides. A whole number counts as exact.
    let slack: f64 = parts.clone().map(|s| 2.0 * rounded(file, s.size)).sum();
    if (sum - total.value).abs() > slack + 1e-9 {
        return None;
    }
    // What is rounded most follows from the others: of equal ones the last one.
    let least = parts.max_by(|a, b| rounded(file, a.size).total_cmp(&rounded(file, b.size)))?;
    let at = |size: usize| all.used.iter().position(|s| s.size == size);
    Some((at(least.size)?, at(total.size)?))
}

/// `made`, and when a chain adds up only nearly, once more without the one size of it that follows from the others.
pub fn with_rounding(file: &File, mut all: Sizes, made: impl Fn(Sizes) -> Res<Plan>) -> Res<Plan> {
    let mut told: Vec<(usize, String)> = Vec::new();
    for _ in 0..MOST {
        let why = match made(all.clone()) {
            Ok(mut plan) => {
                plan.assumed.extend(told.iter().map(|t| t.1.clone()));
                plan.rounded = told;
                return Ok(plan);
            }
            Err(why) => why,
        };
        let Some((least, total)) = follows(file, &all, &why) else {
            return Err(why);
        };
        let (last, whole) = (all.used[least].name(), all.used[total].name());
        told.push((
            all.used[total].size,
            format!(
                "{}, as after rounding: the part goes by {whole}, and {last} follows from the others",
                why.about
            ),
        ));
        let one = all.used.remove(least);
        all.aside.push((one, true));
    }
    made(all)
}
