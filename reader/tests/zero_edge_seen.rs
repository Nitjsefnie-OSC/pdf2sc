//! Sizes from one zero edge (#370) on a picture of a sheet, in mm and in inch. A ring that stands alone on a picture is a hole more
//! often than a 0, so the 0 of a row is not read there: three numbers or more place it, and each says so. Original code.

use pdf2sc_reader::scan::Shot;
use pdf2sc_reader::sizes::{Doubt, Sizes};
use std::path::Path;

fn read(name: &str) -> Sizes {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/made-pictures");
    let bytes = std::fs::read(path.join(name)).unwrap();
    let page = Shot::open(&bytes).unwrap().read().unwrap();
    page.sizes().unwrap()
}

/// The row that was read is this one, and each of its numbers has a mark.
fn is_marked(all: &Sizes, want: &[f64]) {
    let row = all.sizes.iter().filter(|s| s.from_zero);
    let mut values: Vec<f64> = row.clone().filter_map(|s| s.value).collect();
    values.sort_by(f64::total_cmp);
    assert_eq!(values, want, "{:#?}", all.sizes);
    for size in row {
        assert!(size.doubts.contains(&Doubt::ZeroPlaced), "{size:?}");
        assert!(size.fits == Some(true) && !size.sure(), "{size:?}");
    }
}

/// `python3 -I tests/sheets/make.py cover zero-edge-seen --seed 2`
#[test]
fn a_row_on_a_picture_in_mm() {
    is_marked(
        &read("cover-zero-edge-seen-2.png"),
        &[9.0, 40.0, 87.0, 96.0],
    );
}

/// `python3 -I tests/sheets/make.py plate zero-edge-seen --seed 1`
#[test]
fn a_row_on_a_picture_in_inch() {
    is_marked(&read("plate-zero-edge-seen-1.png"), &[0.5, 1.75, 4.0, 4.5]);
}
