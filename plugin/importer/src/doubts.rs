//! What may be missing or wrong because of the PDF itself, whatever it shows: one row for the person, and what stands behind it.
//! Provenance: original code.

use pdf2sc_reader::Page;

/// The code, the row and the rest of each doubt.
pub fn about(page: &Page) -> Vec<[&'static str; 3]> {
    let mut out = Vec::new();
    if page.font_missing {
        out.push([
            "font",
            "Some signs may be missing: compare the numbers with the PDF",
            "A font of this PDF could not be read.",
        ]);
    }
    if page.damaged {
        out.push([
            "damaged",
            "Lines or numbers may be missing: compare with the PDF",
            "The PDF is damaged at one place, or a piece of it is missing, and what is drawn there or after it could not be read.",
        ]);
    }
    if page.unsure > 0 {
        out.push([
            "unsure",
            "Some lines may not be on the drawing: compare with the picture",
            "The PDF may hide them, or gives them no place on the sheet.",
        ]);
    }
    out
}
