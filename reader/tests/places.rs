//! Fault-catching tests for slice 6 (places, #328). Every drawing is made up and its right answer is worked out by hand.
//! Provenance: original code.

mod common;

use common::page::{dim, head, line, one, scaled, text};
use pdf2sc_reader::sizes::Doubt;

/// `pairs.rs` (`Finder::shared`): two inside dimensions on one line separated by a narrow gap (16 pt = 8 mm at 0.5 mm/pt)
/// between their facing arrows, where the left dimension (60 pt = 30 mm) has either:
/// - a broken line with "30" in its gap (no outer extensions), or
/// - a continuous line extending past its left arrow only (one outer extension, no gap).
///
/// Hand-worked answer:
/// - The facing arrows at x = 160 and x = 176 form a shared outside pair (16 pt = 8 mm) whose tail reaches back along the
///   left dimension line. Because "30" stands at that tail, it fits the 30 mm pair (x = 100..160) only by scale and must
///   carry `Doubt::OnlyFits` (never silently drop its mark and become `sure()`).
#[test]
fn shared_arrow_between_dimensions_keeps_only_fits_mark() {
    // Case 1: broken dimension line with "30" in its gap (x = 124..136), no outer extensions.
    let mut gapped = scaled();
    line(&mut gapped, [100.0, 200.0], [120.0, 200.0]);
    line(&mut gapped, [140.0, 200.0], [160.0, 200.0]);
    for at in [100.0, 160.0] {
        line(&mut gapped, [at, 196.0], [at, 230.0]);
    }
    head(&mut gapped, [100.0, 200.0], [-1.0, 0.0]);
    head(&mut gapped, [160.0, 200.0], [1.0, 0.0]);
    text(&mut gapped, "30", [124.0, 203.5], 10.0);
    dim(&mut gapped, Some("40"), 176.0, 200.0, 80.0);

    let sizes = gapped.sizes().unwrap();
    let size = one(&sizes, "30");
    assert_eq!(size.fits, Some(true), "gapped: {size:?}");
    assert!(
        size.doubts.contains(&Doubt::OnlyFits),
        "gapped: dropped OnlyFits mark: {:?}",
        size.doubts
    );
    assert!(!size.sure(), "gapped: must not be sure");

    // Case 2: unbroken dimension line extending past its left arrow only (x = 70..160, no gap).
    let mut extended = scaled();
    line(&mut extended, [70.0, 200.0], [160.0, 200.0]);
    for at in [100.0, 160.0] {
        line(&mut extended, [at, 196.0], [at, 230.0]);
    }
    head(&mut extended, [100.0, 200.0], [-1.0, 0.0]);
    head(&mut extended, [160.0, 200.0], [1.0, 0.0]);
    text(&mut extended, "30", [124.0, 196.0], 10.0);
    dim(&mut extended, Some("40"), 176.0, 200.0, 80.0);

    let sizes = extended.sizes().unwrap();
    let size = one(&sizes, "30");
    assert_eq!(size.fits, Some(true), "extended: {size:?}");
    assert!(
        size.doubts.contains(&Doubt::OnlyFits),
        "extended: dropped OnlyFits mark: {:?}",
        size.doubts
    );
    assert!(!size.sure(), "extended: must not be sure");
}

/// `pairs.rs` (`Finder::shared`, `shares` for `!on`): two plain inside dimensions (30 mm at x = 100..160, 40 mm at
/// x = 176..256, no gap and no outer extensions) separated by a 16 pt (= 8 mm) gap between their facing arrows, with an
/// outside-the-frame number "99" (which does not fit 8 mm) placed right under that 16 pt gap.
///
/// Hand-worked answer:
/// - Because the narrow gap shares arrows with the taken dimensions on both sides (`beside`), it is NOT a free dimension
///   line: a non-fitting outside number "99" standing over it must NOT be turned into a size.
#[test]
fn non_fitting_outside_number_does_not_claim_gap_between_two_dimensions() {
    let mut page = common::page::blank();
    common::page::rect(&mut page, 20.0, 20.0, 580.0, 360.0);
    dim(&mut page, Some("100"), 60.0, 80.0, 200.0);
    dim(&mut page, Some("50"), 340.0, 80.0, 100.0);
    text(&mut page, "ALL DIMENSIONS IN MM", [60.0, 290.0], 10.0);
    text(&mut page, "TITLE: BLOCK", [420.0, 320.0], 10.0);
    text(&mut page, "DATE: 2026-01-01", [420.0, 340.0], 10.0);

    // Two plain inside dimensions (30 mm and 40 mm) near the bottom of the frame, with a 16 pt (= 8 mm) gap between
    // their facing arrows at x = 160..176.
    for (x, long, label) in [(100.0, 60.0, "30"), (176.0, 80.0, "40")] {
        let end = x + long;
        line(&mut page, [x, 358.0], [end, 358.0]);
        line(&mut page, [x, 325.0], [x, 360.0]);
        line(&mut page, [end, 325.0], [end, 360.0]);
        head(&mut page, [x, 358.0], [-1.0, 0.0]);
        head(&mut page, [end, 358.0], [1.0, 0.0]);
        text(&mut page, label, [x + long / 2.0 - 6.0, 354.0], 10.0);
    }

    // "99" stands outside the frame (y_middle = 364.5 > 360), 2 pt below the 16 pt (= 8 mm) gap x = 160..176 (score 0.3).
    text(&mut page, "99", [162.0, 368.0], 10.0);

    let sizes = page.sizes().unwrap();
    assert!(
        !sizes.sizes.iter().any(|s| s.text == "99"),
        "99 must not claim the narrow gap between 30 and 40: {:#?}",
        sizes.sizes
    );
    // And verify that "99" really was classified outside (not lost for another reason):
    assert!(
        sizes.left.iter().any(|l| l.text == "99"),
        "99 should remain in left: {:#?}",
        sizes.left
    );
}
