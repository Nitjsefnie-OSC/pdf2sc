//! A sheet that fills only a part of its page, as on a film: its frame stands far from the edge of the page, and the title block
//! is joined to it. Frame and block were one group of lines, so the whole drawing was the title block and gave no size (#163).
//! Now four long lines that meet at their ends, with the texts inside, are the frame of the sheet. Original code.

mod common;

use common::drawn::length;
use common::{text, with};
use pdf2sc_reader::sizes::{Sizes, Why};

/// A frame of 340 by 280 on a page of 600 by 400, with a title block of three rows in its lower right corner.
fn sheet(more: &str) -> Sizes {
    let mut out = String::from("130 60 m 470 60 l 470 340 l 130 340 l 130 60 l S\n");
    out += "290 60 m 290 105 l S 370 60 m 370 105 l S\n";
    let rows = [("TITLE", "PLATE"), ("DRAWING NO", "17"), ("REV", "A")];
    for (i, (label, said)) in rows.iter().enumerate() {
        let y = 60.0 + 15.0 * i as f64;
        out += &format!("290 {} m 470 {} l S\n", y + 15.0, y + 15.0);
        out += &(text(label, 294.0, y + 4.0) + &text(said, 374.0, y + 4.0));
    }
    out += &(length("40", 160.0, 280.0, 100.0) + &length("20", 160.0, 200.0, 50.0));
    // One number stands higher above its line than its own height: a number of the title block at such a place is none of a line.
    out += &(length("", 160.0, 130.0, 75.0) + &text("30", 192.0, 142.0));
    with(&(out + more)).read().unwrap().sizes().unwrap()
}

fn read(all: &Sizes) -> Vec<&str> {
    let mut texts: Vec<&str> = all.sizes.iter().map(|s| s.text.as_str()).collect();
    texts.sort();
    texts
}

#[test]
fn a_size_inside_of_a_frame_with_a_title_block_is_a_size() {
    let all = sheet("");
    assert_eq!(read(&all), ["20", "30", "40"]);
    // The two at their lines were sizes before too, as a number of a title block that stands exactly at a dimension line is
    // one. The third stands too high for that: it was a text of the block, and is a size now that asks for its line.
    let joined = all.sizes.iter().filter(|s| s.points.len() == 2);
    assert_eq!(joined.count(), 2);
    let third = all.sizes.iter().find(|s| s.text == "30").unwrap();
    assert!(!third.sure(), "{third:?}");
}

#[test]
fn the_title_block_of_such_a_sheet_still_gives_no_size() {
    let all = sheet("");
    let of_block = |t: &str| {
        let mut found = all.left.iter().filter(|l| l.text == t);
        found.next().map(|l| l.why)
    };
    assert_eq!(of_block("17"), Some(Why::Title));
    assert_eq!(of_block("PLATE"), Some(Why::Title));
    assert_eq!(all.title.drawing_number.text.as_deref(), Some("17"));
}

#[test]
fn a_number_outside_of_the_frame_is_no_size() {
    // The number of a film beside the sheet, with a stroke under it.
    let all = sheet(&(text("35", 520.0, 200.0) + "510 196 m 550 196 l S\n"));
    assert_eq!(read(&all), ["20", "30", "40"]);
    let beside = all.left.iter().find(|l| l.text == "35");
    assert_eq!(beside.map(|l| l.why), Some(Why::Zone));
}
