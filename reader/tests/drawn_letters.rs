//! A sheet whose letters are drawn as filled shapes gives the sizes that it gives with text (#492), each with a mark, and its lines are
//! those of the file. The two sheets are one pair of tests/sheets/pairs.py. Original code.

mod common;

use common::{text, with};
use pdf2sc_reader::sizes::{Doubt, Size};
use pdf2sc_reader::{Drawing, Page};

fn page(form: &str) -> Page {
    let here = env!("CARGO_MANIFEST_DIR");
    let path = format!("{here}/../tests/drawn-letters/032-slotted-tidy.{form}.pdf");
    let bytes = std::fs::read(path).expect("the sheet");
    Drawing::open(bytes)
        .expect("a PDF")
        .read(0)
        .expect("a page")
}

/// What a size says, and about where.
fn said(all: &[Size]) -> Vec<String> {
    let one = |s: &Size| format!("{:?} {:?} {}x", s.kind, s.value, s.count);
    let mut all: Vec<String> = all.iter().map(one).collect();
    all.sort();
    all
}

#[test]
fn drawn_letters_give_the_sizes_of_the_text_each_with_a_mark() {
    let [as_text, drawn] = ["text", "outlines"].map(|form| page(form).sizes().expect("sizes"));
    assert!(drawn.sizes.len() > 5);
    assert_eq!(said(&drawn.sizes), said(&as_text.sizes));
    for s in &drawn.sizes {
        assert!(s.doubts.contains(&Doubt::DrawnLetters), "{}", s.text);
    }
    let has = |s: &Size| s.doubts.contains(&Doubt::DrawnLetters);
    assert!(!as_text.sizes.iter().any(has));
}

#[test]
fn the_lines_stay_those_of_the_file() {
    let [as_text, drawn] = ["text", "outlines"].map(page);
    assert!(as_text.drawn_letters.is_none() && drawn.drawn_letters.is_some());
    let lines = |p: &Page| -> Vec<_> { p.lines.iter().map(|(line, _)| *line).collect() };
    assert_eq!(lines(&drawn), lines(&as_text));
    assert_eq!(drawn.arcs.len(), as_text.arcs.len());
    assert_eq!(drawn.fills, as_text.fills);
}

/// A filled ring, as an O or a 0 is, so many times in a row.
fn rings(count: u32) -> String {
    let one = |i: u32| {
        let x = 300 + 9 * i;
        format!(
            "{x} 200 m {} 200 l {} 210 l {x} 210 l h {} 202 m {} 202 l {} 208 l {} 208 l h f*\n",
            x + 6,
            x + 6,
            x + 2,
            x + 4,
            x + 4,
            x + 2
        )
    };
    (0..count).map(one).collect()
}

/// With numbers that are text at their lines, drawn letters stay as they are: no sheet with real text changes.
#[test]
fn a_sheet_with_real_text_is_left_as_it_is() {
    let size = |x: u32| {
        let end = x + 100;
        format!(
            "{x} 90 m {x} 120 l S {end} 90 m {end} 120 l S {x} 110 m {end} 110 l S\n\
             {x} 110 m {} 112 l {} 108 l h f {end} 110 m {} 112 l {} 108 l h f\n",
            x + 8,
            x + 8,
            end - 8,
            end - 8
        ) + &text("100", f64::from(x) + 42.0, 113.0)
    };
    let sheet: String = [40, 180, 320, 460].map(size).concat() + &rings(8);
    let page = with(&sheet).read().expect("a page");
    assert!(page.drawn_letters.is_none());
    assert_eq!(page.texts.len(), 4);
}
