//! What the sheets that name their unit would say without that word (#187): never the other unit. And how many
//! signs name a unit that this library does not have. Original code.

mod common;

use common::drawn::{length, sizes_of};
use common::{text, with};
use pdf2sc_reader::Drawing;
use pdf2sc_reader::sizes::{Says, Size, Sure, Unit, sheet_facts, unit_that_fits};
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

/// #46: a note that gives a film in mm is not the unit of a sheet that has a word for inches too, and a general tolerance in inches
/// is against each word for mm.
#[test]
fn what_speaks_for_the_other_unit_takes_the_word_its_certainty() {
    let unit = |notes: &[&str]| {
        // At 1:2, one inch is 36 points.
        let rows = [("4.50", 162.0), ("2.50", 90.0), ("1.25", 45.0)];
        let rows = rows.iter().enumerate();
        let rows = rows.map(|(i, (n, long))| length(n, 60.0, 340.0 - 60.0 * i as f64, *long));
        let notes = notes.iter().enumerate();
        let notes = notes.map(|(i, n)| text(n, 60.0, 80.0 - 12.0 * i as f64));
        let page = with(&rows.chain(notes).collect::<String>()).read().unwrap();
        let sizes = page.sizes().unwrap();
        let fits = unit_that_fits(&page, &sizes).and_then(|f| f.value);
        let sure = sheet_facts(&page, &sizes).unit.sure;
        (sizes.units.clone(), sure, fits.map(|v| v.unit))
    };
    const FILM: &str = "FILM THICKNESS IN MM: 0.02 TO 0.05";
    const GENERAL: &str = "TOLERANCES \\2610.005 INCHES";
    for notes in [
        [GENERAL, FILM],
        [GENERAL, "ALL DIMENSIONS IN MM"],
        ["TOLERANCES \\2610.005 IN", FILM],
        ["PLATING THICKNESS 0.0002 INCHES", FILM],
        ["TIGHTEN SCREWS TO 25 POUND-INCHES", FILM],
        ["FOR 2 INCHES PIPE", FILM],
    ] {
        let both = vec![Unit::Mm, Unit::Inch];
        let wanted = (both, Sure::Asked, Some(Unit::Inch));
        assert_eq!(unit(&notes), wanted, "{notes:?}");
    }
    // What is said for the whole sheet is not in doubt by an amount.
    for notes in [
        ["ALL DIMENSIONS IN INCHES", "PLATING 0.005 MILLIMETERS"],
        ["INCHES UNLESS NOTED", "PLATING 0.005 MILLIMETERS"],
        ["ALL DIMENSIONS IN INCHES", GENERAL],
        ["DIMENSIONS ARE IN INCHES", "TOLERANCES \\2610.1 MM"],
    ] {
        let (units, sure, _) = unit(&notes);
        assert_eq!((units, sure), (vec![Unit::Inch], Sure::Sure), "{notes:?}");
    }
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
