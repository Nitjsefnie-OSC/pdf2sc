//! What one size of the reader is in a file of dimensions: its words, its kind, and whether it is doubtful.
//! Provenance: port of `propose` in `web/page/proposals.js`, of this repository; moved out of sizes.rs.

use crate::sheet::far;
use pdf2sc_plugin::build::not_to_scale::{only_it, without_it};
use pdf2sc_plugin::file;
use pdf2sc_plugin::short;
use pdf2sc_reader::sizes::{Doubt, Kind, Size, Sizes};
use std::collections::BTreeSet;

/// The numbers of the texts that call one size alone not to scale: the nearest such text at each size that has one near it.
pub fn not_to_scale_alone(sizes: &Sizes) -> BTreeSet<usize> {
    let is_its =
        |d: &Doubt| matches!(d, Doubt::Near(t) | Doubt::NearBoth(t) if without_it(t).is_some());
    let its = sizes.sizes.iter().filter(|s| s.doubts.iter().any(is_its));
    let nearest = |s: &Size| {
        let all = sizes.left.iter().enumerate();
        let all = all.filter(|(_, l)| only_it(&l.text));
        let apart = all.map(|(i, l)| (i, far([s.at, l.corners[0]]).min(far([s.at, l.corners[2]]))));
        apart.min_by(|a, b| a.1.total_cmp(&b.1)).map(|a| a.0)
    };
    its.filter_map(nearest).collect()
}

pub fn words(size: &Size) -> Option<String> {
    let reference = size.reference.then(|| "for reference".to_string());
    let all = reference.into_iter().chain(size.words.iter().cloned());
    let all: Vec<String> = all.collect();
    Some(short(&all.join(", "), 200)).filter(|w| !w.is_empty())
}

pub fn kind_of(kind: Kind) -> file::Kind {
    match kind {
        Kind::Length => file::Kind::Length,
        Kind::Diameter => file::Kind::Diameter,
        Kind::Radius => file::Kind::Radius,
        Kind::Angle => file::Kind::Angle,
    }
}

/// Whether its own number or its place is not sure. What is drawn beside it, as lines (#50, #366) or as a sign that nobody knows (#301),
/// says nothing against either.
pub fn is_doubtful(size: &Size) -> bool {
    let beside = |d: &Doubt| matches!(d, Doubt::DrawnText | Doubt::Beside | Doubt::UnreadSign);
    let own = !size.doubts.iter().all(beside);
    !size.others.is_empty() || own || size.fits == Some(false)
}
