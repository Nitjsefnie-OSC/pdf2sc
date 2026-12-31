//! What the sheets that name their unit would say without that word (#187): never the other unit. And how many
//! signs name a unit that this library does not have. Original code.

mod common;

use common::drawn::{length, sizes_of};
use common::with;
use pdf2sc_reader::Drawing;
use pdf2sc_reader::sizes::{Says, Size, Unit};
use std::path::{Path, PathBuf};

fn pdfs(folder: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).expect("a folder") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            pdfs(&path, out);
        } else if path.extension().is_some_and(|e| e == "pdf") {
            out.push(path);
        }
    }
}

#[test]
fn no_sheet_speaks_for_the_other_unit() {
    let mut all = Vec::new();
    pdfs(Path::new("../tests"), &mut all);
    let (mut right, mut open) = (0, 0);
    for path in all {
        let drawing = Drawing::open(std::fs::read(&path).expect("a file")).expect("a PDF");
        let page = drawing.read(0).expect("a page");
        let Ok(mut sizes) = page.sizes() else {
            continue;
        };
        let Some(unit) = sizes.unit else {
            continue;
        };
        // Without what names the unit.
        sizes.marks = Default::default();
        sizes.general.unit = None;
        let says = page.unit_signs(&sizes).says();
        let other = match unit {
            Unit::Mm => Unit::Inch,
            Unit::Inch => Unit::Mm,
        };
        assert_ne!(says, Says::Likely(other), "{}", path.display());
        if says == Says::Likely(unit) {
            right += 1;
        } else {
            open += 1;
        }
    }
    println!("right {right}, too few or not agreed {open}, wrong 0");
    assert!(right > 5, "{right}");
}

/// #46: one foot mark among many sizes can be a slip of the pen or the minutes of an angle.
#[test]
fn one_foot_mark_among_many_sizes_is_not_the_unit() {
    let sheet = |numbers: &[&str]| {
        let row = |(i, n): (usize, &&str)| length(n, 60.0, 100.0 + 50.0 * i as f64, 200.0);
        let rows: String = numbers.iter().enumerate().map(row).collect();
        sizes_of(&with(&rows))
    };
    let many = sheet(&["100", "110", "120", "130", "5'"]);
    assert_eq!((many.foreign, many.unit), (None, None));
    let of_feet: Vec<_> = many.sizes.iter().filter(|s| s.text.contains('5')).collect();
    let is_open = |s: &&Size| s.value.is_none() || !s.doubts.is_empty();
    assert!(of_feet.iter().all(is_open), "{of_feet:#?}");
    let is_said = many.left.iter().any(|l| l.text.contains("5'"));
    assert!(!of_feet.is_empty() || is_said, "{many:#?}");
    let enough: [&[&str]; 2] = [&["100", "110", "5'"], &["5'", "6'", "100", "110", "120"]];
    for numbers in enough {
        assert_eq!(sheet(numbers).foreign, Some("feet"), "{numbers:?}");
    }
}
