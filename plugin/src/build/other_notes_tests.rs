//! What the numbers of a note are surely about, kind by kind, and beside each what only looks like it (#383).
//! Provenance: original code.

use super::other_notes::is_about_something_else;

fn all(is: bool, texts: &[&str]) {
    for text in texts {
        assert_eq!(is_about_something_else(text), is, "{text}");
    }
}

#[test]
fn a_thread() {
    all(
        true,
        &[
            "M6",
            "4X M6 THRU",
            "M10X1.5 \u{21a7}12",
            "1/4-20 UNC-2B THRU",
            "#10-32",
            "5/16-18 UNC-2B \u{21a7}.5 \u{d8}.257 \u{21a7}.625",
            "2X 1/4-20 UNC 2B",
        ],
    );
    all(false, &["62-14", "M6 62.14", "M6 \u{d8}62.14 B.C."]);
}

#[test]
fn a_count() {
    all(
        true,
        &[
            "4X",
            "4 PLACES",
            "6 HOLES EQUALLY SPACED",
            "QTY 4",
            "ITEM 2",
            "2 REQ'D",
            "(2X)",
        ],
    );
    all(
        false,
        &[
            "2 X 62.14",
            "5X20",
            "HOLES 62",
            "4.5 PLACES",
            "X 62",
            "HOLE X 62",
            "62 OFF",
        ],
    );
}

#[test]
fn a_scale() {
    all(
        true,
        &[
            "SCALE 1:2",
            "1:1",
            "SCALE: 2:1",
            "SCALE 1/2",
            "4 TIMES SIZE",
            "DETAIL A 2:1",
            "SECTION A-A SCALE 1:2",
        ],
    );
    all(false, &["SCALE 1:2, 62.14", "62.14"]);
}

#[test]
fn a_material_and_its_thickness() {
    all(
        true,
        &[
            "1018 STEEL",
            "6061 ALUMINUM",
            "6061-T6",
            "STEEL S235JR",
            "MATERIAL: 304 STAINLESS STEEL",
            "12 THK",
            "THK .250",
            "16 GA",
            "3MM THK",
            "T=12",
            "MAKE FROM 8 MM PLATE",
            ".375 STOCK",
            "MACHINE FROM .75 PLATE",
            "1/4 STEEL PLATE",
            "WERKSTOFF 1.4301",
        ],
    );
    all(
        false,
        &["STEEL PLATE 62.14", "PLATE 62", "THK 12 62.14", "1.5625"],
    );
}

#[test]
fn a_general_tolerance() {
    all(
        true,
        &[
            "\u{b1}0.2",
            ".XXX \u{b1}.005",
            "TOLERANCES UNLESS OTHERWISE SPECIFIED \u{b1}0.1",
            "ANGLES \u{b1}1\u{b0}",
            "+0.1/-0.05",
            "2 PLACE DECIMALS \u{b1}.01",
            "ISO 2768-M",
            "ISO 2768-mK",
            "ASME Y14.5-2018",
            "INTERPRET PER ASME Y14.5M-1994",
            "DIN 332",
        ],
    );
    all(
        false,
        &[
            "62.14 \u{b1}0.2",
            "62.14\u{b1}0.2",
            "62.14 -0.1",
            "62.14 +0.1/-0.1",
            "+62.14",
            "-62.14",
            "ISO 2768-M 62.14",
        ],
    );
}

#[test]
fn a_finish() {
    all(
        true,
        &[
            "3. FINISH 125 RMS ALL OVER",
            "Ra 1.6",
            "ALL SURFACES Ra3.2",
            "HARDEN TO 58-62 HRC",
            "HARDNESS 250 HB",
            "WEIGHT: 1.2 KG",
        ],
    );
    all(
        false,
        &["FINISH 62.14", "62.14 Ra 1.6", "HARDEN 62.14 TO 58 HRC"],
    );
}

#[test]
fn a_broken_or_rounded_edge() {
    all(
        true,
        &[
            "1. BREAK SHARP EDGES 0.5 MAX",
            "BREAK ALL EDGES .015",
            "DEBURR ALL EDGES",
            "REMOVE ALL BURRS AND BREAK SHARP EDGES 0.3",
            "ALLE KANTEN GEBROCHEN 0.5",
            "2 X 45\u{b0}",
            "ALL CHAMFERS 1 X 45\u{b0}",
            "ALL FILLETS R3",
            "R2 ALL CORNERS",
        ],
    );
    all(
        false,
        &["BREAK EDGES 62.14", "2 X 45", "EDGE 62.14", "30\u{b0}"],
    );
}

#[test]
fn a_date() {
    all(
        true,
        &[
            "2026-05-17",
            "12/29/26",
            "29.12.2026",
            "DATE: 2026-12-29",
            "29 DEC 2026",
            "8-14-37",
        ],
    );
    all(false, &["40-50-60", "1.2.3", "20 20 20", "MARK 12 26"]);
}

#[test]
fn a_number_of_a_sheet_or_a_part() {
    all(
        true,
        &[
            "SHEET 1 OF 2",
            "1 OF 1",
            "REV 3",
            "DWG NO 12345",
            "H1234",
            "PART NO. 1234-5",
            "2.",
            "3) CLEAN AND DRY",
            "SIZE A3",
        ],
    );
    all(
        false,
        &[
            "X1234",
            "PART 62.14",
            "62.14",
            "62",
            "PART 62 LONG",
            "2. CENTER TO CENTER",
        ],
    );
}

#[test]
fn a_size_of_the_hole_itself() {
    all(
        true,
        &[
            "4X \u{d8}8 THRU",
            "8 DRILL",
            "DRILL 8 THRU",
            "\u{21a7}12",
            "12 DEEP",
            "1-1/2 DEEP",
            "REAM \u{d8}10 H7",
            "#7 DRILL THRU",
            "H7",
            ".25 DRILL C'BORE .5 X .2 DEEP",
            "4 HOLES 8 DIA THRU",
            "CSK 90\u{b0}",
        ],
    );
    // Each of them can be a circle on which holes lie, or the way from one to the other.
    all(
        false,
        &[
            "\u{d8}62",
            "4X \u{d8}8 ON \u{d8}62",
            "62 DIA BOLT CIRCLE",
            "4 HOLES 62",
            "DRILL 8, 62.14",
            "DRILL 8,62.14",
            "CSK HOLES 62.14",
        ],
    );
}
