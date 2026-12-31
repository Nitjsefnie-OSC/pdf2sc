//! Fault-catching tests for slice 7 (ties, #328). Every drawing is made up and its right answer is worked out by hand.
//! Provenance: original code.

mod common;

use common::page::{dim, one, scaled, text};
use pdf2sc_reader::sizes::Doubt;

/// `assign.rs`: a number near two parallel dimension lines of different lengths — one it fits (40 mm on 80 pt at 0.5 mm/pt)
/// and one unlabelled line it does not fit (30 mm on 60 pt).
///
/// Hand-worked answer:
/// - When "40" is slightly closer to the 40 mm line (2 pt away, score 0.4) than to the unlabelled 30 mm line (4 pt away,
///   score 0.6 < 0.4 + 0.25), it still belongs to the 40 mm line (`fits == Some(true)`), AND must carry `Doubt::OnlyFits`
///   because the unlabelled line beside it is nearly as near (it must NOT drop its mark and become `sure()`).
/// - When "40" is closer to the unlabelled 30 mm line (2 pt away) than to the 40 mm line (4 pt away), it must still be given
///   to the 40 mm line it fits (`points` at y = 195, `fits == Some(true)`), marked with `Doubt::OnlyFits`.
#[test]
fn number_near_unlabelled_misfitting_line_keeps_its_only_fits_mark() {
    for (y_text, case) in [
        (192.0, "closer to fitting line"),
        (190.0, "closer to misfitting line"),
    ] {
        let mut page = scaled();
        // Unlabelled 30 mm line (60 pt) at y = 180; 40 mm line (80 pt) at y = 195.
        dim(&mut page, None, 100.0, 180.0, 60.0);
        dim(&mut page, None, 100.0, 195.0, 80.0);
        text(&mut page, "40", [124.0, y_text], 10.0);

        let sizes = page.sizes().unwrap();
        let size = one(&sizes, "40");
        assert_eq!(size.fits, Some(true), "{case}: {size:?}");
        assert!(
            size.points.iter().all(|p| (p[1] - 195.0).abs() < 0.1),
            "{case}: expected 40 mm line at y=195, got {:?}",
            size.points
        );
        assert!(
            size.doubts.contains(&Doubt::OnlyFits),
            "{case}: dropped OnlyFits mark: {:?}",
            size.doubts
        );
        assert!(!size.sure(), "{case}: must not be sure");
    }
}
