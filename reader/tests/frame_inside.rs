//! A sheet that fills only a part of its page, as on a film: its frame stands far from the edge of the page, and the title block
//! is joined to it. Frame and block were one group of lines, so the whole drawing was the title block and gave no size (#163).
//! Now four long lines that meet at their ends, with the texts inside, are the frame of the sheet. Original code.

mod common;

use common::drawn::{leader, length};
use common::{text, with};
use pdf2sc_reader::sizes::{Kind, Sizes, Topic, Why};

/// A frame of 340 by 280 on a page of 600 by 400, with a title block of three rows in its lower right corner.
fn frame() -> String {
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
    out
}

fn sheet(more: &str) -> Sizes {
    with(&(frame() + more)).read().unwrap().sizes().unwrap()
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
    assert_eq!(beside.map(|l| l.why), Some(Why::Outside));
}

/// What the frame leaves out is named to the person, however short it is and also when it is the head of a list. Two letters were
/// passed over, as if they were the zones of a border.
#[test]
fn each_text_outside_of_the_frame_is_said() {
    let texts = [("B", 230.0), ("NOTES:", 260.0)];
    let more: String = texts.iter().map(|(t, y)| text(t, 520.0, *y)).collect();
    let page = with(&(frame() + &more)).read().unwrap();
    let all = page.sizes().unwrap();
    let said = page.asides(&all);
    let notes = said.iter().find(|a| a.topic == Topic::Notes);
    let each = &notes.expect("they are said").each;
    for (t, _) in texts {
        let one = [t.to_string(), Why::Outside.said().to_string()];
        assert!(each.contains(&one), "{t}: {each:?}");
    }
}

/// A name on the margin of a film says nothing about the drawing. Inside of the frame it is a sign of several parts.
#[test]
fn a_name_outside_of_the_frame_is_no_sign_of_several_parts() {
    let name = |x: f64| sheet(&text("PUMP ASSEMBLY", x, 230.0));
    let outside = name(500.0);
    let its = outside.left.iter().find(|l| l.text == "PUMP ASSEMBLY");
    assert_eq!(its.map(|l| l.why), Some(Why::Outside));
    assert!(outside.assembly.is_empty(), "{:?}", outside.assembly);
    assert_eq!(name(300.0).assembly.len(), 1);
}

/// A sheet without a border: a plate of 340 by 260 on a page of 600 by 400, with 15 lengths inside of it.
fn plate(more: &str) -> Sizes {
    let mut out = String::from("120 70 m 460 70 l 460 330 l 120 330 l 120 70 l S\n");
    for k in 0..5 {
        let y = 300.0 - 50.0 * f64::from(k);
        let (a, b, c) = (40 + k, 60 + k, 30 + k);
        out += &length(&a.to_string(), 140.0, y, f64::from(a));
        out += &length(&b.to_string(), 260.0, y, f64::from(b));
        out += &length(&c.to_string(), 350.0, y, f64::from(c));
    }
    with(&(out + more)).read().unwrap().sizes().unwrap()
}

/// The outline of the plate was taken for the frame of the sheet, and what stands outside for texts of its margin.
#[test]
fn a_large_plate_without_a_border_keeps_the_sizes_outside_of_it() {
    let thread = leader("M6", 430.0, 200.0, 6.0);
    let more = length("340", 120.0, 365.0, 340.0) + &thread + &text("8 THK", 30.0, 200.0);
    let all = plate(&more);
    assert_eq!(all.sizes.len(), 16, "{:?}", read(&all));
    let whole = all.sizes.iter().find(|s| s.text == "340");
    let whole = whole.expect("the overall length");
    assert_eq!((whole.kind, whole.points.len()), (Kind::Length, 2));
    assert!(all.notes.iter().any(|n| n.text == "M6"), "{:?}", all.notes);
    // A thickness has no line: the builder looks for it among the notes.
    let thick = all.left.iter().find(|l| l.text == "8 THK");
    assert_eq!(thick.map(|l| l.why), Some(Why::Note), "{:?}", all.left);
}

/// The same with the words of a title block inside of the plate, and one of the three outside at a time.
#[test]
fn one_size_outside_is_enough_to_say_that_it_is_a_plate() {
    let words = text("MATERIAL STEEL", 340.0, 90.0) + &text("SCALE 1:1", 340.0, 78.0);
    let is_left = |all: Sizes| all.left.iter().any(|l| l.why == Why::Outside);
    let outside = [
        length("340", 120.0, 365.0, 340.0),
        leader("17", 430.0, 200.0, 6.0),
        text("8 THK", 30.0, 200.0),
    ];
    for more in outside {
        assert!(!is_left(plate(&(words.clone() + &more))), "{more}");
    }
    // With nothing of a drawing outside it is a frame.
    assert!(is_left(plate(&(words + &text("35", 30.0, 200.0)))));
}
