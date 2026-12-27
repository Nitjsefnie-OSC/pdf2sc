//! A round that has only a size for reference.
//! Provenance: original code.

use super::given::Sizes;
use super::page::{P, circle, dist, near};
use super::unplaced::is_round;
use super::{Res, stop};

/// A round that has no other size than one for reference is made with that one. `turned`: diameters stand beside each other
/// along one axis. Takes them out of those that were set aside.
pub fn only_for_reference(sizes: &mut Sizes, turned: bool) -> Res<Vec<String>> {
    let mut told = Vec::new();
    for (s, usable) in std::mem::take(&mut sizes.aside) {
        let has_other = |(c, r): (P, f64)| {
            sizes.used.iter().filter(|o| is_round(o)).any(|o| {
                let there = circle(&o.points).filter(|(_, own)| near(*own, r, 0.6));
                let same = |(m, _): (P, f64)| {
                    turned && near(m[1], c[1], 1.0) || o.count > 1 || o.typical || dist(m, c) < 1.0
                };
                there.is_some_and(same)
            })
        };
        if !is_round(&s) || circle(&s.points).is_none_or(has_other) {
            sizes.aside.push((s, usable));
            continue;
        }
        if !usable {
            return Err(stop("a size that nobody has confirmed", &s.name()));
        }
        told.push(format!(
            "{} is for reference only, and it is taken because this round has no other size",
            s.name()
        ));
        sizes.used.push(s);
    }
    Ok(told)
}
