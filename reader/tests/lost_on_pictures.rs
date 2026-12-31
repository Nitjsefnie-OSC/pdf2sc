//! What the reader of pictures takes out of a picture before it reads it can be a part of the drawing (#163): the 1 of a number, or a
//! pale line at a watermark. Then the size or the page says so. The sheets are tests/made-pictures, changed here. Original code.

use pdf2sc_reader::Page;
use pdf2sc_reader::scan::Shot;
use pdf2sc_reader::sizes::{Doubt, Size, Unit};
use std::path::Path;

/// A made-up sheet in grey, to be changed.
struct Sheet {
    w: usize,
    h: usize,
    grey: Vec<u8>,
}

impl Sheet {
    fn of(name: &str) -> Self {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/made-pictures");
        let shot = Shot::open(&std::fs::read(path.join(name)).unwrap()).unwrap();
        let ([w, h], grey) = shot.picture();
        let grey = grey.to_vec();
        Self { w, h, grey }
    }

    /// Copies a box, [left, top, right, bottom], so that its left side stands at `to`, in the same rows.
    fn copy(&mut self, [x0, y0, x1, y1]: [usize; 4], to: usize) {
        for y in y0..=y1 {
            let row = y * self.w;
            self.grey.copy_within(row + x0..=row + x1, row + to);
        }
    }

    fn read(&self) -> Page {
        let mut out = Vec::new();
        let mut encoder = png::Encoder::new(&mut out, self.w as u32, self.h as u32);
        encoder.set_color(png::ColorType::Grayscale);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&self.grey).unwrap();
        writer.finish().unwrap();
        Shot::open(&out).unwrap().read().unwrap()
    }
}

/// The 2 of 1.250 stands over the first 1 of 1.125 in the same row: 2.125, on a sheet that takes each 1 of a size for a line. What is
/// left of it is 2. and 25, or 2.25 where a plain 1 stands closer. None of it is a size without a
/// doubt at that place.
#[test]
fn a_one_that_is_lost_behind_the_point_leaves_a_doubt() {
    for close in [false, true] {
        let mut sheet = Sheet::of("shaft-watermark-2.png");
        sheet.copy([683, 722, 701, 750], 895);
        if close {
            sheet.copy([928, 722, 932, 750], 922);
            sheet.copy([938, 722, 980, 750], 926);
        }
        let page = sheet.read();
        let sizes = page.sizes_in(Some(Unit::Inch)).unwrap().sizes;
        let right = [0.875, 1.25, 2.125, 1.125, 4.5, 1.5, 0.75];
        let is_right = |s: &&Size| s.value.is_some_and(|v| right.contains(&v));
        for size in sizes.iter().filter(|s| !is_right(s)) {
            let own = size.doubts.iter().filter(|d| **d != Doubt::Picture);
            assert!(own.count() > 0, "{size:?}");
        }
        // The other marks of these come from their neighbours. This one is at the sign beside the gap.
        let part = if close { "2.25" } else { "2." };
        let size = sizes.iter().find(|s| s.text == part).expect(part);
        let is_sign = |d: &Doubt| matches!(d, Doubt::Sign('.' | '2', None));
        assert!(size.doubts.iter().any(is_sign), "{size:?}");
    }
}
