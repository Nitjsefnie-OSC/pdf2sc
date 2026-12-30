//! A file with more pages than the one that was read says so in a row, and that row makes the name of the part begin with CHECK
//! (#311). One page whose texts count more sheets is in the hunt (tests/hunt, `one-of-two`). Original code.

use crate::more_sheets::row;
use crate::points::ROW;
use crate::unit_tests::{read_in, sheet};
use pdf2sc_reader::Drawing;

#[test]
fn pages_that_were_not_read_are_named() {
    let drawing = Drawing::open(sheet("mm-by-title")).expect("a PDF");
    let page = drawing.read(0).expect("a page");
    let sizes = page.sizes().expect("its sizes");
    assert_eq!(row(&page, &sizes, 1), None);
    let two = row(&page, &sizes, 2).expect("a row");
    assert_eq!(two[0], "Check the part: page 2 of this PDF was not read");
    let many = row(&page, &sizes, 12).expect("a row");
    assert_eq!(
        many[0],
        "Check the part: pages 2 to 12 of this PDF were not read"
    );
    assert!(many[0].chars().count() <= ROW && two[1].contains("not in the part"));
}

#[test]
fn a_file_of_one_page_that_counts_no_other_sheet_has_no_such_row() {
    let read = read_in("mm-by-title", None).expect("read");
    assert!(read.about.iter().all(|a| !a[0].contains("sheet")));
}
