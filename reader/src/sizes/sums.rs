//! Equal steps with what they make together: 6X 20° (=120°), 4 x 18 = 72.
//! Provenance: original code (#311); how such steps are written: `std-equal-angles` and `std-step-in-brackets` in
//! `tests/charts/STANDARDS.md`, of this repository.

use super::Unit;
use super::doubt::Doubt;
use super::measure::{NUMBER, size};
use super::odd::Odd;
use super::pattern::patterns;
use super::reading::{Reading, Sort};
use super::run::Run;
use super::value::{angle, value};

patterns! {
    STEPS = new(r"^(?<n>\d{{1,3}}) ?[X×] ?(?<one>{NUMBER}) ?(?<turn>°)? ?\(? ?= ?(?<all>{NUMBER}) ?°? ?\)?$");
}

/// One step with its count. `up`: the text in capital letters.
pub fn steps(r: &Run, up: &str, unit: Option<Unit>) -> Option<Reading> {
    let m = STEPS.find(up)?;
    let (one, all) = (m.named("one")?, m.named("all")?);
    let n: u32 = m.named("n")?.parse().ok().filter(|n| *n > 1)?;
    let turn = m.named("turn").is_some();
    let sign = if turn { "°" } else { "" };
    let mut read = if turn {
        let mut read = Reading::new(Sort::Angle, format!("{one}°"));
        read.value = angle(&one).ok();
        (read.count, read.counted, read.signed) = (n, true, true);
        read
    } else {
        size(r, &format!("{n}X {one}"), unit)?
    };
    let sum = value(&all).ok()?;
    let own = read.value? * f64::from(n);
    if (own - sum).abs() <= 1e-6 * sum {
        read.either = None;
        read.told.push(format!(
            "{n} of them = {all}{sign}: equal steps with their sum."
        ));
    } else {
        read.doubt(Doubt::Odd(Odd::Sum(format!("{all}{sign}"))));
    }
    Some(read)
}
