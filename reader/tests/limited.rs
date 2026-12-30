//! What limits a general tolerance (#73): a text near it that is not understood is a doubt, so its value is said at no size; the usual
//! title blocks and notes are none. Original code.

mod common;

use common::drawn::{others_are_sure, read};
use pdf2sc_reader::sizes::{General, Open};

/// Words at a place, in letters so many points high.
type At<'a> = (&'a str, f64, f64, f64);

fn put((words, x, y, size): At) -> String {
    let words: String = words
        .chars()
        .map(|c| match c {
            '±' => "\\261".into(),
            '°' => "\\260".into(),
            'Ø' => "\\330".into(),
            '(' | ')' => format!("\\{c}"),
            _ => c.to_string(),
        })
        .collect();
    format!("BT /F1 {size} Tf 1 0 0 1 {x} {y} Tm ({words}) Tj ET\n")
}

fn general(drawn: &str, texts: &[At]) -> General {
    let texts: String = texts.iter().map(|t| put(*t)).collect();
    let all = read(&(drawn.to_string() + &texts));
    // A size never changes by this.
    others_are_sure(&all);
    assert!(all.sizes.iter().all(|s| s.tolerance.is_none()));
    all.general
}

/// The doubt names the text that limits it.
fn is_limited(texts: &[At], by: &str) {
    let found = general("", texts);
    assert!(!found.sure(), "{texts:?}: {found:?}");
    let named = found.questions.iter().any(|q| q.text.contains(by));
    assert!(named, "{by}: {found:?}");
}

fn is_read(drawn: &str, texts: &[At]) {
    let found = general(drawn, texts);
    assert!(found.sure(), "{texts:?}: {found:?}");
}

const VALUE: &str = "GENERAL TOLERANCES ±0.5";

#[test]
fn a_tolerance_for_one_kind_limits_it_at_any_distance() {
    for by in [
        "HOLES ±0.1",
        "PINS ±0.1",
        "BORES: ±0.05",
        "TURNED DIAMETERS ±0.1",
    ] {
        for (x, y) in [(300.0, 191.0), (300.0, 180.0), (300.0, 160.0), (60.0, 90.0)] {
            is_limited(&[(VALUE, 300.0, 200.0, 7.0), (by, x, y, 7.0)], by);
        }
    }
    is_limited(
        &[
            ("GENERAL TOLERANCES ISO 2768-m", 300.0, 200.0, 7.0),
            ("HOLES ±0.1", 300.0, 150.0, 7.0),
        ],
        "HOLES ±0.1",
    );
}

#[test]
fn a_heading_in_larger_letters_limits_it() {
    for (heading, value) in [
        ("HOLES", "TOLERANCES ±0.1"),
        ("HOLES", "GENERAL TOLERANCES ±0.1"),
        ("TURNED PARTS", "GENERAL TOLERANCES ±0.1"),
    ] {
        for (size, up) in [(10.0, 12.0), (10.0, 16.0), (12.0, 20.0)] {
            let all = [
                (heading, 300.0, 200.0 + up, size),
                (value, 300.0, 200.0, 7.0),
            ];
            is_limited(&all, value);
        }
    }
}

/// No list has all of these.
#[test]
fn a_line_that_is_not_understood_limits_it() {
    for by in [
        "PINS",
        "TURNED PARTS",
        "CENTER DISTANCES",
        "VIEW A",
        "PART 2",
        "FLANGES",
        "ITEM 4",
        "SECTION A-A",
        "BOLT CIRCLE",
        "AFTER PLATING",
        "TYPE 3",
        "LEFT SIDE",
        "DIMENSIONS OF PINS",
        "DIMENSIONS IN VIEW A",
        "SIZES OF FLANGES",
        "SIZE OF PINS",
    ]
    .into_iter()
    .flat_map(|by| [by.to_string(), format!("{by}:")])
    {
        let by = by.as_str();
        is_limited(&[(VALUE, 300.0, 200.0, 7.0), (by, 300.0, 191.0, 7.0)], by);
        let above = [(by, 300.0, 209.0, 7.0), (VALUE, 300.0, 200.0, 7.0)];
        is_limited(&above, by);
        let standard = "GENERAL TOLERANCES ISO 2768-m";
        is_limited(
            &[(standard, 300.0, 200.0, 7.0), (by, 300.0, 191.0, 7.0)],
            by,
        );
        // Behind lines that say nothing else.
        let after = [
            (VALUE, 300.0, 200.0, 7.0),
            ("ALL DIMENSIONS IN MM", 300.0, 191.0, 7.0),
            (by, 300.0, 182.0, 7.0),
        ];
        is_limited(&after, by);
    }
}

/// Which of two texts is nearer does not depend on their letters: a field in large letters behind a range does not hide it.
#[test]
fn a_range_before_a_larger_field_limits_it() {
    for field in ["MATERIAL", "FINISH: ZINC", "SCALE 1:2"] {
        let all = [
            (field, 300.0, 222.0, 14.0),
            ("OVER 100 MM", 300.0, 214.0, 7.0),
            (VALUE, 300.0, 200.0, 7.0),
        ];
        is_limited(&all, "OVER 100 MM");
    }
}

/// No label reaches across the line of the tolerance, and one that has its value takes no second one.
#[test]
fn a_note_above_it_takes_no_word_below_it() {
    let notes = [
        "MATERIAL: STEEL",
        "DO NOT SCALE DRAWING",
        "BREAK SHARP EDGES",
    ];
    for above in notes {
        let word_first = [
            (above, 300.0, 209.0, 7.0),
            ("PINS", 300.0, 200.0, 7.0),
            (VALUE, 300.0, 191.0, 7.0),
        ];
        is_limited(&word_first, "PINS");
    }
    for above in notes.into_iter().chain(["MATERIAL"]) {
        let value_first = [
            (above, 300.0, 209.0, 7.0),
            (VALUE, 300.0, 200.0, 7.0),
            ("PINS", 300.0, 191.0, 7.0),
        ];
        is_limited(&value_first, "PINS");
    }
}

#[test]
fn a_word_behind_the_number_of_a_standard_is_no_class() {
    for text in [
        "ISO 2768-constructor",
        "ISO 2768-medium",
        "ISO 13920-Better",
    ] {
        let found = general("", &[(text, 300.0, 200.0, 7.0)]);
        assert!(!found.sure() && found.standard.is_none(), "{found:?}");
        assert_eq!(found.questions[0].why, Open::Words, "{found:?}");
    }
}

#[test]
fn what_says_nothing_about_a_length_is_no_limit() {
    for by in [
        "BREAK SHARP EDGES",
        "DEBURR ALL EDGES",
        "REMOVE ALL BURRS",
        "SEE DETAIL 100",
        "MATERIAL: STEEL",
        "FINISH: ZINC PLATED",
        "SURFACE FINISH 125",
        "ANODIZE CLEAR",
        "DO NOT SCALE DRAWING",
        "THIRD ANGLE PROJECTION",
        "UNITS: MM",
        "DRAWN BY J. DOE",
        "2. PACK EACH PART ALONE",
        "INTERPRET GEOMETRIC TOLERANCING PER ASME Y14.5",
        "ALL DIMENSIONS IN MM",
    ] {
        is_read("", &[(VALUE, 300.0, 200.0, 7.0), (by, 300.0, 191.0, 7.0)]);
    }
    for heading in ["NOTES:", "GENERAL NOTES", "1. PACK EACH PART ALONE"] {
        let all = [
            (heading, 300.0, 209.0, 7.0),
            ("2. GENERAL TOLERANCES ±0.5", 300.0, 200.0, 7.0),
        ];
        is_read("", &all);
    }
    // Not near it.
    for by in ["PINS", "PART 2", "VIEW A"] {
        is_read("", &[(VALUE, 300.0, 200.0, 7.0), (by, 300.0, 165.0, 7.0)]);
        is_read("", &[(VALUE, 300.0, 200.0, 7.0), (by, 150.0, 191.0, 7.0)]);
    }
}

/// Level lines from x 330 to 590 and upright ones.
fn ruled(level: &[f64], upright: &[f64]) -> String {
    let (low, high) = (level[0], level[level.len() - 1]);
    let across = level.iter().map(|y| format!("330 {y} m 590 {y} l S\n"));
    let up = upright
        .iter()
        .map(|x| format!("{x} {low} m {x} {high} l S\n"));
    across.chain(up).collect()
}

/// One field in each row, its label and its value in cells of their own: the value of the field two rows up is no limit.
#[test]
fn a_block_of_rows_asks_nothing() {
    for material in ["STEEL", "CAST IRON", "PLYWOOD"] {
        let rows = [
            ("MATERIAL", material),
            ("UNITS", "DIMENSIONS IN MM"),
            ("TOLERANCES", "±0.2"),
            ("PROJECTION", "THIRD ANGLE"),
            ("DRAWN", "BY A SCRIPT"),
        ];
        let level: Vec<f64> = (0..=5).map(|i| 20.0 + 15.0 * f64::from(i)).collect();
        let mut all: Vec<At> = Vec::new();
        for (i, (label, value)) in rows.into_iter().enumerate() {
            let y = 84.5 - 15.0 * i as f64;
            all.push((label, 334.0, y, 8.0));
            all.push((value, 419.0, y, 8.0));
        }
        is_read(&ruled(&level, &[330.0, 415.0, 590.0]), &all);
        is_read("", &all);
    }
}

/// The tolerances of the usual title blocks, in a cell of 6-point letters, with their neighbours.
#[test]
fn a_tidy_title_block_asks_nothing() {
    let inch = [
        "UNLESS OTHERWISE SPECIFIED:",
        "DIMENSIONS ARE IN MM",
        "TOLERANCES:",
        "FRACTIONS ±1/64",
        "ANGLES ±1°",
        ".X ±.1",
        ".XX ±.01",
        ".XXX ±.005",
    ];
    let words = [
        "UNLESS OTHERWISE SPECIFIED:",
        "TOLERANCES:",
        "FRACTIONAL ±1/64",
        "ANGULAR: MACH ±1° BEND ±1°",
        "TWO PLACE DECIMAL ±.01",
        "THREE PLACE DECIMAL ±.005",
        "INTERPRET GEOMETRIC",
        "TOLERANCING PER:",
    ];
    let iso = ["GENERAL TOLERANCES", "ISO 2768-mK"];
    let one = ["ALL DIMENSIONS IN MM", "GENERAL TOLERANCES ±0.2"];
    let forms: [&[&str]; 4] = [&inch, &words, &iso, &one];
    let beside = [
        "MATERIAL",
        "6061-T6 ALUMINUM",
        "FINISH",
        "BLACK ANODIZE",
        "BREAK SHARP EDGES",
        "DO NOT SCALE DRAWING",
    ];
    let lines = ruled(&[20.0, 45.0, 120.0, 140.0], &[330.0, 460.0, 590.0]);
    for form in forms {
        let mut all: Vec<At> = Vec::new();
        for (i, words) in form.iter().enumerate() {
            all.push((words, 334.0, 112.0 - 8.5 * i as f64, 6.0));
        }
        for (i, words) in beside.iter().enumerate() {
            all.push((words, 464.0, 112.0 - 11.0 * i as f64, 6.0));
        }
        // Another field right above the cell and right below it, whose value nobody understands.
        all.push(("ACME MACHINE WORKS", 334.0, 127.0, 6.0));
        all.push(("COVER PLATE", 334.0, 36.0, 6.0));
        is_read(&lines, &all);
    }
    // The same without the lines: a value stands at its label.
    let open = [
        ("TITLE", 334.0, 80.0, 6.0),
        ("COVER PLATE", 400.0, 80.0, 6.0),
        ("TOLERANCES", 334.0, 71.0, 6.0),
        ("±0.2", 400.0, 71.0, 6.0),
        ("MATERIAL", 334.0, 53.0, 6.0),
        ("BRONZE", 400.0, 53.0, 6.0),
    ];
    is_read("", &open);
}

#[test]
fn a_material_that_is_none_is_no_material() {
    for none in ["NONE", "N/A", "n/a", "NOT APPLICABLE", "KEINER"] {
        let label = format!("MATERIAL: {none}");
        let all = read(&(put((&label, 330.0, 60.0, 8.0)) + &put(("REV: B", 330.0, 45.0, 8.0))));
        let field = &all.title.material;
        assert_eq!(field.text, None, "{none}");
        assert_eq!(field.others.len(), 0, "{none}: {field:?}");
        assert_eq!(all.title.revision.text.as_deref(), Some("B"));
    }
    let all = read(&put(("MATERIAL: NON-FERROUS ALLOY", 330.0, 60.0, 8.0)));
    let field = &all.title.material;
    assert_eq!(field.text.as_deref(), Some("NON-FERROUS ALLOY"));
}
