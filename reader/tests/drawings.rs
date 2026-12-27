//! What is found on the test drawings of this repository. Whether it is the same as what the web page finds, on all of
//! them, is the test web/tests/readers.mjs. Original code.

mod common;

use common::with;
use pdf2sc_reader::{Drawing, Page};

fn read(name: &str) -> Page {
    let path = format!("{}/../tests/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(path).expect("the drawing");
    Drawing::open(bytes)
        .and_then(|d| d.read(0))
        .unwrap_or_else(|why| panic!("{name}: {why}"))
}

#[test]
fn a_shop_sheet() {
    let page = read("drawings/15-shop-sheet.pdf");
    let found = (page.texts.len(), page.lines.len(), page.arcs.len());
    assert_eq!(found, (42, 196, 13));
    assert!(page.texts.iter().any(|t| t.text == "RIBBED BASE"));
    assert!(page.texts.iter().all(|t| !t.unsure));
    assert_eq!((page.unseen, page.font_missing), (0, false));
}

#[test]
fn a_public_drawing_of_nist() {
    let page = read("public/nist-ring.pdf");
    assert!(page.lines.len() > 100 && !page.texts.is_empty());
}

#[test]
fn a_circle_is_one_arc_and_a_thin_box_is_a_line() {
    let k = 0.552_28 * 50.0;
    let (l, r) = (100.0 - k, 100.0 + k);
    let round = format!(
        "150 100 m 150 {r} {r} 150 100 150 c {l} 150 50 {r} 50 100 c 50 {l} {l} 50 100 50 c {r} 50 150 {l} 150 100 c S\n"
    );
    let page = with(&format!("{round}300 100 80 0.5 re f\n"))
        .read()
        .expect("a drawing");
    let (arc, _) = &page.arcs[0];
    assert_eq!(page.arcs.len(), 1);
    assert!(
        (arc.radius - 50.0).abs() < 0.05 && arc.sweep > 6.27,
        "{arc:?}"
    );
    assert!((arc.centre[1] - 300.0).abs() < 0.05, "y runs down: {arc:?}");
    assert_eq!(page.lines.len(), 2);
}

#[test]
fn a_dashed_line_and_a_chain_line() {
    let page = with("[3 2] 0 d 10 50 m 90 50 l S [9 2 1 2] 0 d 10 60 m 90 60 l S\n")
        .read()
        .expect("a drawing");
    let dashes: Vec<_> = page
        .lines
        .iter()
        .map(|(_, p)| p.as_ref().map(|p| p.dash))
        .collect();
    assert_eq!(dashes, [Some("none"), Some("dash"), Some("chain")]);
}
