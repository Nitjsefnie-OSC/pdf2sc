//! What one size of the reader is in a file of dimensions: its words, its kind, and whether it is doubtful.
//! Provenance: port of `propose` in `web/page/proposals.js`, of this repository; moved out of sizes.rs.

use pdf2sc_plugin::file;
use pdf2sc_plugin::short;
use pdf2sc_reader::sizes::{Doubt, Kind, Size};

pub fn words(size: &Size) -> Option<String> {
    let reference = size.reference.then(|| "for reference".to_string());
    // "2X 20" in a row from a zero edge: two places at 20, and not two lengths of 20.
    let places = (size.from_zero && size.count > 1).then(|| format!("{} places", size.count));
    let all = reference.into_iter().chain(places);
    let all = all.chain(size.words.iter().cloned());
    let all: Vec<String> = all.collect();
    Some(short(&all.join(", "), 200)).filter(|w| !w.is_empty())
}

/// How many equal lengths it holds for.
pub fn count(size: &Size) -> u32 {
    if size.from_zero { 1 } else { size.count }
}

pub fn kind_of(kind: Kind) -> file::Kind {
    match kind {
        Kind::Length => file::Kind::Length,
        Kind::Diameter => file::Kind::Diameter,
        Kind::Radius => file::Kind::Radius,
        Kind::Angle => file::Kind::Angle,
    }
}

/// Whether its own number or its place is not sure. What is drawn beside it, as lines (#50) or as a sign that nobody knows (#301),
/// says nothing against either.
pub fn is_doubtful(size: &Size) -> bool {
    let beside = |d: &Doubt| matches!(d, Doubt::DrawnText | Doubt::Beside);
    let own = !size.doubts.iter().all(beside);
    !size.others.is_empty() || own || size.fits == Some(false)
}

#[cfg(test)]
mod tests {
    use super::{Kind, Size, count, words};
    use pdf2sc_reader::Drawing;

    /// "2X 20" in a row from a zero edge says that two places are at 20. It is no length that is there twice, and its words say what it is.
    #[test]
    fn a_count_in_a_row_from_a_zero_edge_counts_places() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/drawings/01-plate.pdf"
        );
        let drawing = Drawing::open(std::fs::read(path).expect("the drawing")).expect("a PDF");
        let sizes = drawing.read(0).expect("a page").sizes();
        let mut sizes = sizes.map_err(|e| e.to_string()).expect("its sizes").sizes;
        let one: &mut Size = sizes
            .iter_mut()
            .find(|s| s.kind == Kind::Length)
            .expect("a length");
        (one.count, one.from_zero) = (2, true);
        assert_eq!((count(one), words(one)), (1, Some("2 places".into())));
        one.from_zero = false;
        assert_eq!((count(one), words(one)), (2, None));
    }
}
