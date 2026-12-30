//! A drawing that names its sizes by letters has their numbers in a table. Such a table is not read yet (#163): the sheet says
//! that it has one, so that the person takes these sizes from it. A table of holes that was read says no such thing. Original code.

mod common;

use common::drawn::two;
use common::holes::{HEADS, ROWS, sheet};
use common::{text, with};
use pdf2sc_reader::sizes::{Aside, Topic};

/// A table of four columns and these rows at the right of the sheet, with a line around each cell.
fn table(rows: &[[&str; 4]]) -> String {
    let (left, top, wide, high) = (380.0, 300.0, 45.0, 16.0);
    let bottom = top - high * rows.len() as f64;
    let mut out = String::new();
    for i in 0..=4 {
        let x = left + wide * i as f64;
        out += &format!("{x} {top} m {x} {bottom} l S\n");
    }
    for (i, row) in rows.iter().enumerate() {
        let y = top - high * i as f64;
        out += &format!("{left} {y} m {} {y} l S\n", left + 4.0 * wide);
        for (k, said) in row.iter().enumerate() {
            out += &text(said, left + wide * k as f64 + 4.0, y - 12.0);
        }
    }
    out + &format!("{left} {bottom} m {} {bottom} l S\n", left + 4.0 * wide)
}

fn said(content: &str) -> Vec<Aside> {
    let page = with(content).read().unwrap();
    let sizes = page.sizes().unwrap();
    page.asides(&sizes)
}

#[test]
fn a_table_of_sizes_named_by_letters_is_said() {
    let rows = [
        ["PART", "A", "B", "C"],
        ["-1", "12.5", "30", "6"],
        ["-2", "16", "40", "8"],
        ["-3", "20", "50", "10"],
    ];
    let all = said(&(two() + &table(&rows)));
    let one = all.iter().find(|a| a.topic == Topic::Tables);
    let text = &one.expect("the sheet says it").text;
    assert!(
        text.starts_with("This sheet has a table of sizes")
            && text.ends_with("take it from the table."),
        "{text}"
    );
}

#[test]
fn other_tables_and_a_sheet_without_one_say_nothing_of_it() {
    let none = |all: Vec<Aside>| all.iter().all(|a| a.topic != Topic::Tables);
    assert!(none(said(&two())));
    // Words in the cells, and no letter that names a size.
    let rows = [
        ["ITEM", "QTY", "NAME", "STOCK"],
        ["1", "2", "PIN", "6"],
        ["2", "4", "SCREW", "8"],
        ["3", "1", "PLATE", "10"],
    ];
    assert!(none(said(&(two() + &table(&rows)))));
    // The table of holes is read: its X and Y name no size of the drawing.
    let page = sheet(HEADS, &ROWS).read().unwrap();
    let sizes = page.sizes().unwrap();
    assert!(none(page.asides(&sizes)));
}
