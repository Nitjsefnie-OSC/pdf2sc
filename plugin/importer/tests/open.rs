//! The design and the report that SolidCraft gets, without SolidCraft. Original code.

use pdf2sc_importer::open;
use pdf2sc_reader::Refusal;
use serde_json::Value;

fn drawing(name: &str) -> Vec<u8> {
    let path = format!("{}/../../tests/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(path).expect("the drawing")
}

#[test]
fn the_lines_and_the_picture_of_a_shop_sheet() {
    let opened = open(drawing("drawings/15-shop-sheet.pdf")).expect("opened");
    let design: Value = serde_json::from_str(&opened.design).expect("JSON");
    let sketch = &design["features"][0]["sketch"];
    let points = sketch["points"].as_array().expect("points");
    let curves = sketch["curves"].as_array().expect("curves");
    let count = |kind: &str| curves.iter().filter(|c| c["type"] == kind).count();
    assert_eq!((count("line"), count("arc"), count("circle")), (196, 7, 6));
    let canvas = &design["canvases"][0];
    let width = canvas["width"].as_f64().expect("a width");
    for curve in curves {
        assert_eq!(curve["construction"], true, "no profile for a part");
        for end in ["a", "b", "c"] {
            if let Some(i) = curve[end].as_u64() {
                assert!((i as usize) < points.len());
            }
        }
    }
    for point in points {
        let x = point["pos"][0].as_f64().expect("a place");
        assert!((0.0..=width).contains(&x), "on the sheet: {x}");
    }
    let png = canvas["data"].as_str().expect("a picture");
    assert!(png.starts_with("iVBORw0KGgo"), "the first bytes of a PNG");
    // Two pixels for each point of 1/72 inch.
    let pixels = canvas["pixels"][0].as_f64().expect("a size");
    assert!((pixels - width / 25.4 * 144.0).abs() <= 1.0);
}

/// Which file it was stays out of the design's own data: its name is what SolidCraft calls the design.
#[test]
fn nothing_but_the_sheet_is_in_the_design() {
    let opened = open(drawing("drawings/01-plate.pdf")).expect("opened");
    let design: Value = serde_json::from_str(&opened.design).expect("JSON");
    assert_eq!(design["name"], "");
    assert_eq!(design["params"], serde_json::json!([]), "no size is used");
    assert_eq!(design["features"].as_array().map(Vec::len), Some(1));
}

/// SolidCraft shows the report in a box after each import: one short line, in calm words.
#[test]
fn the_report_is_one_short_line() {
    for name in ["drawings/01-plate.pdf", "drawings/15-shop-sheet.pdf"] {
        let report = open(drawing(name)).expect("opened").report;
        assert_eq!(
            report["summary"],
            "The drawing is open. No part is built yet."
        );
        assert_eq!(report["items"], serde_json::json!([]));
    }
}

#[test]
fn a_picture_is_refused() {
    let why = open(drawing("scans/pivot.png"))
        .map(|_| ())
        .expect_err("no PDF");
    assert_eq!(why, Refusal::NoPdf);
}

#[test]
fn the_manifest_has_the_version_of_the_code() {
    let manifest: Value = serde_json::from_str(include_str!("../plugin.json")).expect("JSON");
    assert_eq!(manifest["version"], env!("CARGO_PKG_VERSION"));
    let runtime = &manifest["runtime"];
    assert_eq!(
        runtime["commands"],
        serde_json::json!([]),
        "it runs no command"
    );
    assert!(runtime["permissions"].is_null(), "and asks for no right");
}
