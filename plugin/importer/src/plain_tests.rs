//! Home drawings (#301): the simplest parts that a person at home draws become a part. tests/plain/seven has one plate, 1 x 1 x 1/4
//! inch with a hole of 6 mm in its middle, drawn in seven ways, and two more whose hole is not in the middle. What SolidCraft
//! makes of them, with the hole at its place: ci/test_plain.py.
//! Provenance: original code.

use crate::part::Why;
use crate::sizes::{Source, read};
use crate::tried::{AT_FIRST, Answers, Tried, tried};
use pdf2sc_reader::Drawing;
use std::f64::consts::PI;

const INCH: f64 = 25.4;
pub const IN_THE_MIDDLE: [&str; 7] = [
    "a-inch-marks-and-6mm",
    "b-decimals-inches-stated",
    "c-no-scale-given",
    "d-no-units-at-all",
    "e-drill-in-words",
    "f-mm-sheet-inch-plate",
    "g-no-units-no-scale",
];
pub const ELSEWHERE: [&str; 2] = [
    "h-hole-off-center-no-position",
    "i-hole-off-center-both-ways",
];

pub fn sheet(name: &str) -> Vec<u8> {
    let folder = env!("CARGO_MANIFEST_DIR");
    let path = format!("{folder}/../../tests/plain/seven/{name}.pdf");
    std::fs::read(path).expect("the drawing")
}

/// As `open` of lib.rs does it, without SolidCraft.
pub fn made(bytes: Vec<u8>) -> Result<Tried, Why> {
    let drawing = Drawing::open(bytes).map_err(|e| Why::new(e.to_string()))?;
    let (mut page, _) = drawing
        .read_upright(0)
        .map_err(|e| Why::new(e.to_string()))?;
    let sizes = page.sizes_in(None).map_err(|e| Why::new(e.to_string()))?;
    page.thin_by_color(&sizes);
    let asides = page.asides(&sizes);
    let source = Source {
        name: "x.pdf",
        sha256: &"a".repeat(64),
        pages: 1,
        kind: "pdf",
    };
    let answers = Answers {
        thickness: None,
        doubt: AT_FIRST,
    };
    let read = read(&page, &sizes, &source, None, answers.doubt)?;
    tried(read, answers, &asides).1
}

/// The plate with its hole, and that something says "check this".
fn is_the_plate(name: &str, tried: &Tried) {
    let volume = INCH * INCH * INCH / 4.0 - PI * 9.0 * INCH / 4.0;
    let built = &tried.built;
    let got = built.solid.volume();
    assert!((got / volume - 1.0).abs() < 1e-4, "{name}: {got}");
    let [low, high] = built.solid.ends;
    let mut box_of = [0, 1, 2].map(|k| high[k] - low[k]);
    box_of.sort_by(f64::total_cmp);
    let right = [INCH / 4.0, INCH, INCH];
    let is_box = (0..3).all(|k| (box_of[k] - right[k]).abs() < 1e-6);
    assert!(is_box, "{name}: {box_of:?}");
    let title = tried.guesses.title(built, Some(name));
    assert!(title.starts_with("CHECK: "), "{name}: {title:?}");
}

#[test]
fn the_plate_with_a_hole_in_its_middle_is_built_and_marked_in_each_of_seven_ways() {
    let mut wrong = Vec::new();
    for name in IN_THE_MIDDLE {
        match made(sheet(name)) {
            Ok(tried) => {
                is_the_plate(name, &tried);
                // No sheet says where the hole is.
                assert!(tried.guesses.middle > 0, "{name}: {:?}", tried.guesses);
            }
            Err(why) => wrong.push(format!("{name}: {}: {}", why.rule, why.about)),
        }
    }
    assert!(wrong.is_empty(), "no part:\n{}", wrong.join("\n"));
}

#[test]
fn a_hole_that_is_not_drawn_in_the_middle_is_measured_and_never_put_there() {
    for name in ELSEWHERE {
        let tried = made(sheet(name)).unwrap_or_else(|why| panic!("{name}: {}", why.rule));
        is_the_plate(name, &tried);
        let its = &tried.guesses;
        assert!(its.middle == 0 && its.measured > 0, "{name}: {its:?}");
    }
}

/// For a person who wants to see what the sheets of a folder give, and why one stops:
/// `PLAIN_SHEETS=<folder> cargo test -p pdf2sc-importer what_a_folder -- --ignored --nocapture`
#[test]
#[ignore = "prints what each PDF of the folder PLAIN_SHEETS gives"]
fn what_a_folder_of_sheets_gives() {
    let Ok(folder) = std::env::var("PLAIN_SHEETS") else {
        return;
    };
    let all = std::fs::read_dir(&folder).expect("a folder").flatten();
    let mut all: Vec<_> = all.map(|e| e.path()).collect();
    all.sort();
    let is_pdf = |p: &&std::path::PathBuf| p.extension().is_some_and(|e| e == "pdf");
    for path in all.iter().filter(is_pdf) {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        match std::fs::read(path)
            .map_err(|e| Why::new(e.to_string()))
            .and_then(made)
        {
            Ok(t) => {
                let [low, high] = t.built.solid.ends;
                let box_of = [0, 1, 2].map(|k| high[k] - low[k]);
                let volume = t.built.solid.volume();
                println!("{name}: PART {volume:.3} mm3, {box_of:?}; {:?}", t.guesses);
            }
            Err(why) => println!("{name}: NO PART: {}: {}", why.rule, why.about),
        }
    }
}
