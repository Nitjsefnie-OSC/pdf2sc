//! What the panel says about tolerances: which ones SolidCraft gets, which ones are only notes, and which size
//! the part has when the drawing gives limits. No tolerance is left out without a word.
//! Provenance: original code.

use crate::build::plan::Plan;
use crate::design::Parameter;
use crate::file::{Kind, Tolerance};
use crate::general::Role;
use crate::holds::{Whole, its_fit};
use crate::kept::{Kept, Size};
use crate::measure::tidy;
use crate::part::called;
use crate::row::{Call, Row};
use crate::short;

/// The tolerance in numbers that holds for the size: its own, else the general one.
fn numbers(size: &Size) -> Option<Tolerance> {
    match (&size.role, size.tolerance, &size.general) {
        (Some(_), ..) => None,
        (_, Some(t), _) => Some(t),
        (_, _, Some(Whole::Gives { tolerance, .. })) => Some(*tolerance),
        _ => None,
    }
}

/// Whether there is something to say: how far the size may be off, or that it is for reference or a basic one.
fn has_any(size: &Size) -> bool {
    let fits = its_fit(size.kind, size.beside.as_deref().unwrap_or("")).is_some();
    let says = size.tolerance.is_some() || numbers(size).is_some() || fits || size.role.is_some();
    size.kind != Kind::Note && says
}

/// The sizes with what the drawing says beside them; the tolerance in numbers stands in the size already.
fn names(kept: &Kept, rows: &[Row], all: &[usize]) -> String {
    let one = |i: &usize| {
        let size = &kept.sizes[*i];
        let name = called(rows, *i);
        match size.role {
            Some(Role::Reference) => return format!("{name} for reference, without a tolerance"),
            Some(Role::Basic) => return format!("{name} basic, without a tolerance"),
            None => {}
        }
        let general = size.general.as_ref().zip(size.unit);
        if let Some(text) = general.and_then(|(g, unit)| g.text(unit)) {
            return format!("{name} {text}");
        }
        let fit = its_fit(size.kind, size.beside.as_deref().unwrap_or(""));
        fit.map_or(name.clone(), |fit| format!("{name} {fit}"))
    };
    let all: Vec<String> = all.iter().map(one).collect();
    short(&all.join(", "), 1200)
}

/// The sizes of the part that the general tolerance says nothing for, those with one reason together.
fn without(kept: &Kept, plan: &Plan, rows: &[Row]) -> String {
    let mut whys: Vec<(&str, Vec<String>)> = Vec::new();
    for i in &plan.sizes {
        let size = kept.sizes.get(*i).filter(|s| !has_any(s));
        let Some(Whole::None(why)) = size.and_then(|s| s.general.as_ref()) else {
            continue;
        };
        match whys.iter_mut().find(|(other, _)| *other == why.as_str()) {
            Some((_, names)) => names.push(called(rows, *i)),
            None => whys.push((why, vec![called(rows, *i)])),
        }
    }
    if whys.is_empty() {
        return String::new();
    }
    let one = |(why, names): &(&str, Vec<String>)| format!("{}: {why}", names.join(", "));
    let mine: Vec<String> = whys.iter().map(one).collect();
    format!(" Without any tolerance: {}.", short(&mine.join("; "), 500))
}

/// The sizes with a tolerance or a role: those that a dimension carries, and the others.
fn sorted(kept: &Kept, plan: &Plan) -> (Vec<usize>, Vec<usize>) {
    let mine = (0..kept.sizes.len()).filter(|i| has_any(&kept.sizes[*i]));
    mine.partition(|i| plan.tolerated.contains(i))
}

/// Where the size as written lies between its limits, when that is not in the middle.
fn limits(name: &str, value: f64, t: Tolerance, unit: &str) -> Option<String> {
    let [upper, lower] = [t.upper, t.lower].map(|n| format!("{} {unit}", tidy(value + n, 9)));
    let same = |a: f64, b: f64| (a - b).abs() <= 1e-9 * a.abs().max(b.abs());
    Some(if t.upper == t.lower {
        if t.upper == 0.0 {
            return None;
        }
        format!("{name} is not at its limit {upper}")
    } else if t.upper == 0.0 {
        format!("{name} is at its upper limit, the lower one is {lower}")
    } else if t.lower == 0.0 {
        format!("{name} is at its lower limit, the upper one is {upper}")
    } else if t.upper < 0.0 || t.lower > 0.0 {
        format!("{name} is outside of its limits {lower} and {upper}")
    } else if same(t.upper, -t.lower) {
        return None;
    } else {
        format!("{name} is not in the middle of its limits {lower} and {upper}")
    })
}

/// Which size the part has: always the one that is written.
fn as_written(kept: &Kept, plan: &Plan, rows: &[Row]) -> String {
    let mine = plan.sizes.iter().filter_map(|i| {
        let size = kept.sizes.get(*i)?;
        let unit = size.unit?.sign();
        limits(&called(rows, *i), size.value?, numbers(size)?, unit)
    });
    let mine: Vec<String> = mine.collect();
    let some = |i: &usize| kept.sizes.get(*i).is_some_and(|s| numbers(s).is_some());
    if mine.is_empty() && !plan.sizes.iter().any(some) {
        return String::new();
    }
    let text = " The part has each size as it is written, not the middle of its limits";
    if mine.is_empty() {
        return format!("{text}.");
    }
    format!("{text}: {}.", short(&mine.join("; "), 500))
}

/// The line before the part is built; empty when no size has one.
pub fn before(kept: &Kept, plan: &Plan, rows: &[Row]) -> String {
    let (set, notes) = sorted(kept, plan);
    let mut out = String::new();
    if !set.is_empty() {
        out += &format!(
            " On the dimensions in the sketches: {}.",
            names(kept, rows, &set)
        );
    }
    let (left_off, notes): (Vec<usize>, Vec<usize>) =
        notes.iter().partition(|i| plan.left_off.contains(i));
    for (all, why) in [
        (notes, "no dimension of a sketch carries it"),
        (
            left_off,
            "with it on a dimension too the plan would be too long",
        ),
    ] {
        if !all.is_empty() {
            out += &format!(
                " Only in the comment of the parameter, because {why}: {}.",
                names(kept, rows, &all)
            );
        }
    }
    out += &without(kept, plan, rows);
    if out.is_empty() {
        return out;
    }
    format!("Tolerances.{out}{}", as_written(kept, plan, rows))
}

/// The part of the result about them: how many are set, and how many are only notes.
pub fn after(kept: &Kept, plan: &Plan, rows: &[Row]) -> String {
    let (set, notes) = sorted(kept, plan);
    let none = without(kept, plan, rows);
    if set.is_empty() && notes.is_empty() && none.is_empty() {
        return String::new();
    }
    let mut out = format!(
        " Tolerances: {} set on dimensions in the sketches",
        set.len()
    );
    if !set.is_empty() {
        out += &format!(" ({})", names(kept, rows, &set));
    }
    out += &format!(", {} only in the comments of the parameters", notes.len());
    if !notes.is_empty() {
        out += &format!(" ({})", names(kept, rows, &notes));
    }
    out + "." + &none + &as_written(kept, plan, rows)
}

/// After parameters were changed: the dimensions of a part from before keep the tolerance that they got. `before`:
/// the design as it was, because a tolerance or a fit can also be gone now.
pub fn old_parts(calls: &[Call], before: &[Parameter]) -> &'static str {
    let speaks = |comment: &str| comment.contains("tolerance") || comment.contains(" beside it");
    let changed = |c: &Call| {
        let old = before.iter().find(|p| c.args["name"] == p.name.as_str());
        c.command == "parameters.change"
            && (speaks(c.args["comment"].as_str().unwrap_or(""))
                || old.is_some_and(|p| speaks(p.comment())))
    };
    if calls.iter().any(changed) {
        " A part that was built before keeps the tolerances that its dimensions got then. If they are others now, build it again."
    } else {
        ""
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn of_two_limits_it_says_which_one_the_part_has() {
        let said = |value, upper, lower| limits("d", value, Tolerance { upper, lower }, "in");
        assert_eq!(
            said(0.625, 0.0, -0.003).unwrap(),
            "d is at its upper limit, the lower one is 0.622 in"
        );
        assert_eq!(
            said(0.622, 0.003, 0.0).unwrap(),
            "d is at its lower limit, the upper one is 0.625 in"
        );
        assert_eq!(
            said(10.0, 0.2, 0.1).unwrap(),
            "d is outside of its limits 10.1 in and 10.2 in"
        );
        assert_eq!(
            said(10.0, 0.2, -0.1).unwrap(),
            "d is not in the middle of its limits 9.9 in and 10.2 in"
        );
        assert_eq!(said(10.0, 0.1, -0.1), None);
        assert_eq!(said(10.0, 0.0, 0.0), None);
    }
}
