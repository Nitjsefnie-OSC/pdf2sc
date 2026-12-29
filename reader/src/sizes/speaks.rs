//! Texts of one or two words that speak about the shape all the same (#186): how thick the plate is that the part is made from, and
//! what is done to its edges. The same words stand in `SPEAKS` in `web/page/unused.js`.
//! Provenance: original code.

use super::pattern::patterns;

patterns! {
    /// 12THK, 12MM STEEL, 1/4" STEEL, 16GA, THICKNESS 12, T=12, PL 12. Not 6061-T6 or PLATE 2.
    THICK = any_case(r#"\d ?(?:(?:MM|CM|IN|INCH(?:ES)?|THK|THICK|DICK|GA(?:UGE)?)\b|")|\b(?:THK|THICK(?:NESS)?|DICKE)\.? ?[:=]? ?\.?\d|\b(?:T ?=|PL) ?\.?\d"#);
    EDGES = any_case(r"\b(?:BREAK|DEBURR(?:ED|ING)?|BURRS?|EDGES|CORNERS|CHAMFER(?:S|ED)?|FILLETS?|THRU|ENTGRATE[NT]|GRATFREI|KANTEN|FASEN?)\b");
}

pub fn speaks_of_shape(text: &str) -> bool {
    THICK.is(text) || EDGES.is(text)
}
