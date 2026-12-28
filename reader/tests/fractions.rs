//! Fractions in small digits with a slanted line (#49), on sheets that are written here. Original code.

mod common;

use common::drawn::{arm, length, one, others_are_sure, read};
use common::text;
use pdf2sc_reader::sizes::{About, Doubt, Kind, Size, Sizes};

/// A fraction in small digits with a slanted line, from x on behind its whole number: the number above, the one below, and what
/// the same text goes on with.
fn small(x: f64, y: f64, up: &str, low: &str, behind: &str) -> String {
    sized(6.0, x, y, up, low, behind)
}

/// The same in digits of `em` points.
fn sized(em: f64, x: f64, y: f64, up: &str, low: &str, behind: &str) -> String {
    let (high, foot) = (y + 3.7, y - 0.2);
    let at = x + 0.556 * em * up.len() as f64;
    let line = format!("{} {} m {} {} l S\n", at - 1.3, y - 0.5, at + 3.2, y + 8.5);
    let above = format!("BT /F1 {em} Tf {x} {high} Td ({up}) Tj ET\n");
    let below = format!("BT /F1 {em} Tf {} {foot} Td ({low}) Tj", at + 1.6);
    above + &line + &below + &format!(" /F1 10 Tf ({behind}) Tj ET\n")
}

#[test]
fn a_fraction_in_small_digits_belongs_to_its_whole_number() {
    // 40 is 11.1 points wide.
    let whole = |number: &str| length("", 60.0, 200.0, 81.0) + &text(number, 85.0, 203.0);
    for behind in ["", " "] {
        let all = read(&(whole("40") + &small(96.2, 203.0, "1", "2", behind)));
        let size = one(&all, "40 1/2");
        let found = (size.kind, size.value, size.fits);
        assert_eq!(found, (Kind::Length, Some(40.5), Some(true)));
        assert!(size.sure(), "{:?}", size.doubts);
        assert_eq!(all.sizes.len(), 3, "{all:#?}");
        others_are_sure(&all);
    }
    // Another line through it: a person has to look.
    let through = "94 211 m 104 202 l S\n";
    let all = read(&(whole("40") + &small(96.2, 203.0, "1", "2", "") + through));
    let size = one(&all, "40 1/2");
    assert!(size.doubts.contains(&Doubt::CrossedBar) && !size.sure());
    // Nobody knows what a fraction behind 1.5 belongs to.
    let all = read(&(whole("1.5") + &small(98.9, 203.0, "1", "2", "")));
    let taken = |s: &Size| s.text.contains('/') || (s.text == "1.5" && s.sure());
    assert!(!all.sizes.iter().any(taken), "{all:#?}");
}

/// The lower number and the words behind it are one text in letters of two sizes: that is no reason to ask.
#[test]
fn a_thread_with_a_fraction_in_small_digits_is_one_note() {
    let callout = text("1", 164.0, 196.5) + &small(169.6, 196.5, "1", "4", " - 7 UNC 2B");
    let all = read(&(arm(100.0, 200.0, 21.0) + &callout));
    let said: Vec<_> = all.notes.iter().map(|n| (n.about, &n.text[..])).collect();
    assert_eq!(said, [(About::Thread, "1 1/4 - 7 UNC 2B")]);
    assert!(all.notes[0].doubts.is_empty(), "{:?}", all.notes[0].doubts);
    assert_eq!(all.sizes.len(), 2, "{all:#?}");
    others_are_sure(&all);
}

/// A thread at a round: `gap` points behind its 1 the fraction, in digits of `em` points.
fn thread(em: f64, gap: f64, more: &str) -> Sizes {
    let callout = text("1", 164.0, 196.5) + &sized(em, 169.6 + gap, 196.5, "1", "4", " - 7 UNC 2B");
    read(&(arm(100.0, 200.0, 21.0) + &callout + more))
}

/// A length of 40 1/2 in the same way.
fn long(em: f64, gap: f64) -> Sizes {
    let whole = length("", 60.0, 200.0, 81.0) + &text("40", 85.0, 203.0);
    read(&(whole + &sized(em, 96.2 + gap, 203.0, "1", "2", "")))
}

#[test]
fn the_digits_can_be_as_large_as_the_whole_number() {
    for em in [8.5, 10.0] {
        let all = thread(em, 0.0, "");
        let said: Vec<_> = all.notes.iter().map(|n| (n.about, &n.text[..])).collect();
        assert_eq!(said, [(About::Thread, "1 1/4 - 7 UNC 2B")]);
        assert!(all.notes[0].doubts.is_empty(), "{:?}", all.notes[0].doubts);
        let all = long(em, 0.0);
        let size = one(&all, "40 1/2");
        assert!(size.sure() && size.value == Some(40.5), "{size:?}");
    }
}

/// Whatever stands between them, 1 and 1/4 are never 11/4, and nothing is sure that has lost its 1.
#[test]
fn a_number_before_a_fraction_never_runs_into_it() {
    let right = |text: &str| ["1 1/4 - 7 UNC 2B", "40 1/2", "100", "50"].contains(&text);
    let run_in = |text: &str| text.contains("11/") || text.contains("401/");
    for em in [6.0, 8.5, 10.0] {
        for gap in [-4.0, -3.0, -2.0, 5.0, 6.0, 7.0, 8.0] {
            for all in [thread(em, gap, ""), long(em, gap)] {
                for n in &all.notes {
                    let good = !run_in(&n.text) && (right(&n.text) || !n.doubts.is_empty());
                    assert!(good, "{em}, {gap}: {n:?}");
                }
                for s in &all.sizes {
                    let good = !run_in(&s.text) && (right(&s.text) || !s.sure());
                    assert!(good, "{em}, {gap}: {s:?}");
                }
            }
        }
    }
}

#[test]
fn a_line_through_the_fraction_of_a_thread_makes_it_ask() {
    let asks = |all: &Sizes| {
        assert_eq!(all.notes.len(), 1, "{all:#?}");
        assert_eq!(all.notes[0].text, "1 1/4 - 7 UNC 2B");
        all.notes[0].doubts.contains(&Doubt::CrossedBar)
    };
    assert!(asks(&thread(6.0, 0.0, "168 204.5 m 178 195.5 l S\n")));
    // The same with a level bar.
    let small = |t: &str, y: f64| format!("BT /F1 6 Tf 171 {y} Td ({t}) Tj ET\n");
    let level = [
        arm(100.0, 200.0, 21.0),
        text("1", 164.0, 196.5),
        small("1", 201.0),
        small("4", 193.0),
        text("- 7 UNC 2B", 178.0, 196.5),
        "170 199.5 m 175.5 199.5 l S\n".into(),
    ];
    assert!(!asks(&read(&level.concat())));
    assert!(asks(&read(
        &(level.concat() + "172.7 210 m 172.7 188 l S\n")
    )));
}
