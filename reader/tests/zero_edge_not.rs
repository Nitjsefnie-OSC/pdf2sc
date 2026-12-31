//! What only looks like a row of sizes from a zero edge (#370), and has to stay as it is: a table of numbers beside a view, a scale
//! bar, sizes with arrows in a chain, a tolerance with a 0, a 0 in a note. Original code.

mod common;

use common::drawn::length;
use common::text;
use common::zero::{LEFT, LOW, plate, read_in, row, side};
use pdf2sc_reader::sizes::{Sizes, Unit, Why};

fn view() -> String {
    plate(LEFT, LOW, 200.0, 100.0)
}

/// No size came from a zero, and no 0 was taken for one.
fn no_zero(all: &Sizes) {
    assert!(all.sizes.iter().all(|s| !s.from_zero), "{all:#?}");
    assert!(all.left.iter().all(|l| l.why != Why::Nil), "{all:#?}");
}

#[test]
fn a_table_of_numbers_beside_a_view() {
    for (unit, numbers) in [
        (Unit::Mm, ["0", "10", "20", "30"]),
        (Unit::Inch, ["0", ".100", ".200", ".300"]),
    ] {
        let mut more = view();
        for i in 0..=4 {
            let y = LOW + 20.0 * f64::from(i);
            more += &format!("400 {y} m 520 {y} l S\n");
        }
        for x in [400, 440, 520] {
            more += &format!("{x} {LOW} m {x} {} l S\n", LOW + 80.0);
        }
        for (i, n) in numbers.iter().enumerate() {
            let y = LOW + 20.0 * i as f64 + 6.0;
            more += &(text(["A", "B", "C", "D"][i], 416.0, y) + &text(n, 465.0, y));
        }
        no_zero(&read_in(unit, &more));
    }
}

#[test]
fn a_scale_bar() {
    // Its steps are as long as its numbers say, so that the length alone does not tell it from a row.
    for (unit, numbers) in [
        (Unit::Mm, ["0", "10", "20", "30", "40"]),
        (Unit::Inch, ["0", ".2", ".4", ".6", ".8"]),
    ] {
        let mut more = view() + "380 150 m 460 150 l S\n";
        for (i, n) in numbers.iter().enumerate() {
            let x = 380.0 + 20.0 * i as f64;
            let half = 2.8 * n.len() as f64;
            more += &format!("{x} 150 m {x} 158 l S\n");
            more += &text(n, x - half, 161.0);
        }
        no_zero(&read_in(unit, &more));
    }
}

#[test]
fn sizes_with_arrows_in_a_chain() {
    let more = view()
        + &length("30", LEFT, 250.0, 60.0)
        + &length("70", LEFT + 60.0, 250.0, 140.0)
        + &length("100", LEFT, 280.0, 200.0);
    let all = read_in(Unit::Mm, &more);
    no_zero(&all);
    assert_eq!(all.sizes.len(), 3, "{all:#?}");
    assert!(all.sizes.iter().all(|s| s.sure()), "{all:#?}");
}

#[test]
fn a_tolerance_with_a_zero() {
    let x = LEFT + 100.0;
    let more = view()
        + &length("", LEFT, 250.0, 200.0)
        + &text("100", x - 10.0, 254.0)
        + &text("+0.1", x + 8.0, 259.0)
        + &text("0", x + 13.0, 249.0);
    no_zero(&read_in(Unit::Mm, &more));
}

#[test]
fn a_zero_in_a_note() {
    let more = view()
        + &length("100", LEFT, 250.0, 200.0)
        + &text("BACKLASH 0 TO 0.2", 380.0, 160.0)
        + &text("0", 380.0, 140.0);
    no_zero(&read_in(Unit::Mm, &more));
}

#[test]
fn sizes_with_arrows_beside_a_row_stay_as_they_are() {
    let more = view()
        + &row(&[("0", 0.0), ("35", 70.0), ("100", 200.0)])
        + &side(&[("0", 0.0), ("50", 100.0)])
        + &length("40", LEFT + 220.0, 300.0, 80.0);
    let all = read_in(Unit::Mm, &more);
    let arrows = all.sizes.iter().filter(|s| !s.from_zero);
    let arrows: Vec<&str> = arrows.map(|s| s.text.as_str()).collect();
    assert_eq!(arrows, ["40"], "{all:#?}");
    assert!(all.sizes.iter().all(|s| s.sure()), "{all:#?}");
}
