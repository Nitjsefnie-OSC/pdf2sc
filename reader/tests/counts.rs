//! What a count, a letter, a circled number and a high bracket beside a size can still mean (#88): then the size asks. Original code.

mod common;

use common::drawn::{length, one, others_are_sure, read, round};
use common::text;

/// Ten times 60, at a line of 120 points, with this on the sheet.
fn ten(more: &str) -> bool {
    let all = read(&(length("10X 60", 60.0, 250.0, 120.0) + more));
    others_are_sure(&all);
    let size = one(&all, "60");
    assert_eq!(size.count, 10, "{size:?}");
    size.sure()
}

#[test]
fn a_filled_shape_or_a_picture_can_be_the_slot_of_a_count() {
    assert!(ten(""), "nothing shows a slot");
    assert!(!ten("60 180 120 20 re f\n"), "a filled slot of 60 by 10");
    assert!(ten("60 180 120 30 re f\n"), "a filled one of 60 by 15");
    let picture = |x: f64, y: f64, wide: f64, high: f64| {
        format!("q {wide} 0 0 {high} {x} {y} cm BI /W 1 /H 1 /CS /G /BPC 8 ID Z\nEI Q\n")
    };
    assert!(!ten(&picture(40.0, 120.0, 180.0, 90.0)), "a view");
    assert!(ten(&picture(60.0, 180.0, 120.0, 12.0)), "one too low");
    assert!(ten(&picture(200.0, 120.0, 100.0, 90.0)), "one beside it");
    let bands: String = (0..6)
        .map(|i| picture(40.0, 120.0 + 12.0 * f64::from(i), 180.0, 12.0))
        .collect();
    assert!(!ten(&bands), "a view in bands");
}

/// The arrow touches a stroke that ends in the air at both sides, as a leading line does.
#[test]
fn a_hidden_notch_in_single_strokes_is_seen_around_its_dimension_line() {
    let mut notch = String::new();
    for i in 0..20 {
        let x = 60.0 + 6.0 * f64::from(i);
        notch += &format!("{x} 240 m {} 240 l S\n", x + 4.0);
    }
    for x in [60, 180] {
        for y in [240, 246] {
            notch += &format!("{x} {y} m {x} {} l S\n", y + 4);
        }
    }
    let level = "60 246 m 180 246 l S\n60 246 m 67 247.2 l 67 244.8 l f\n180 246 m 173 247.2 l 173 244.8 l f\n";
    let count = |number: &str| {
        let all = read(&(notch.clone() + level + &text(number, 105.0, 249.0)));
        one(&all, "60").sure()
    };
    // The notch is 60 by 6, and the arrows stand at the beginning of its second stroke.
    assert!(!count("6X 60"));
    assert!(count("40X 60"));
}

#[test]
fn a_letter_that_a_note_names_is_not_only_that_of_the_view() {
    let sheet = |note: &str| {
        let size = length("30", 60.0, 250.0, 60.0) + &text("C", 86.0, 266.0);
        let all = read(&(size + &text("VIEW C", 300.0, 150.0) + &text(note, 300.0, 120.0)));
        one(&all, "30").sure()
    };
    for note in ["SEE VIEW C", "C-1045 STEEL"] {
        assert!(sheet(note), "{note}");
    }
    for note in ["C = GROUND", "SURFACE C", "DEBURR C"] {
        assert!(!sheet(note), "{note}");
    }
}

#[test]
fn a_note_in_another_form_takes_the_inspection_plan_away() {
    let plan = |note: &str| {
        let numbers = ["1", "2", "3"].into_iter().zip([180.0, 320.0, 460.0]);
        let one = |(n, x): (&str, f64)| round(x, 250.0, 8.0) + &text(n, x - 2.8, 246.5);
        read(&(numbers.map(one).collect::<String>() + &text(note, 300.0, 120.0))).plan
    };
    for note in ["BREAK AT 2 PLACES", "KEYWAY", "HOLES AT 1 1/4 PCD"] {
        assert_eq!(plan(note), Some(3), "{note}");
    }
    let named = ["NOTE1", "HARDEN AT 1", "KEY 1 GROUND", "ANMERKUNG 1"];
    let items = [
        "ITEM 1 HOLES REAMED",
        "FLAG 2 EDGES GROUND",
        "ITEM 1 1/4-20 UNC",
    ];
    for note in named.into_iter().chain(items) {
        assert_eq!(plan(note), None, "{note}");
    }
}

#[test]
fn brackets_much_higher_than_the_number_ask() {
    let sure = |high: f64, sides: &[f64]| {
        let (low, top) = (256.5 - high / 2.0, 256.5 + high / 2.0);
        let bow = |side: &f64| {
            let x = 90.0 + 10.0 * side;
            let out = x + side * high / 6.0;
            format!("{x} {low} m {out} {low} {out} {top} {x} {top} c S\n")
        };
        let bows: String = sides.iter().map(bow).collect();
        let all = read(&(length("30", 60.0, 250.0, 60.0) + &bows));
        one(&all, "30").sure()
    };
    for high in [30.0, 45.0] {
        assert!(!sure(high, &[-1.0, 1.0]), "two of {high}");
        assert!(sure(high, &[-1.0]) && sure(high, &[1.0]), "one of {high}");
    }
}
