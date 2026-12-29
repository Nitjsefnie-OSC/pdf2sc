//! What the sheets that name their unit would say without that word (#187): never the other unit. Original code.

use pdf2sc_reader::Drawing;
use pdf2sc_reader::sizes::{Says, Unit};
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
