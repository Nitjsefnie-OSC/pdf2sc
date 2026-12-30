//! A text together with its line: what is taken, and what a person reads about it.
//! Provenance: original; the sizes are made up here.

use pdf2sc_measured::{Read, Unit, Verdict, number, text_note, with_text};

#[test]
fn a_text_is_a_number_or_none() {
    assert_eq!(number("12.5"), Some(12.5));
    assert_eq!(number(".375"), Some(0.375));
    assert_eq!(number("1 3/8"), Some(1.375));
    assert_eq!(number("3/8"), Some(0.375));
    assert_eq!(number("Ø6"), Some(6.0));
    assert_eq!(number("R2.5"), Some(2.5));
    assert_eq!(number("V40"), None);
    assert_eq!(number("8/3"), None);
    assert_eq!(number(""), None);
}

/// Sizes of one sheet, drawn at 0.97, each with the text that was read. `exact`: the PDF gives the text itself.
fn reads(exact: bool, texts: &[(&str, f64)]) -> Vec<Read> {
    let read = |&(text, real): &(&str, f64)| Read {
        text: text.to_string(),
        exact,
        long: real * 0.97,
        err: 0.05,
    };
    texts.iter().map(read).collect()
}

/// The near reading that was taken in the place of the text.
fn taken(verdict: &Verdict) -> Option<f64> {
    match *verdict {
        Verdict::Slip { taken, .. } => Some(taken),
        _ => None,
    }
}

/// The number that stays as it was read, against its line.
fn stays(verdict: &Verdict) -> Option<f64> {
    match *verdict {
        Verdict::Against { read, .. } => Some(read),
        _ => None,
    }
}

const MIXED: [(&str, f64); 10] = [
    ("60", 60.0),
    ("45", 45.0),
    ("80", 30.0),
    ("V40", 40.0),
    ("125", 12.5),
    ("", 20.0),
    ("77", 31.3),
    ("25", 25.0),
    ("8", 8.0),
    ("110", 110.0),
];

#[test]
fn a_number_from_a_picture_that_does_not_fit_its_line_can_be_a_slip_and_the_line_says_which() {
    let all = reads(false, &MIXED);
    let (k, verdicts) = with_text(&all, Unit::Mm, None);
    assert!((k.unwrap() - 0.97).abs() < 1e-3);
    assert_eq!(verdicts[0], Verdict::Agrees(60.0));
    assert_eq!(taken(&verdicts[2]), Some(30.0), "80 for 30");
    assert_eq!(taken(&verdicts[3]), Some(40.0), "a sign for a letter");
    assert_eq!(taken(&verdicts[4]), Some(12.5), "a lost point");
    assert_eq!(verdicts[5], Verdict::Measured(20.0), "nothing was read");
    assert_eq!(stays(&verdicts[6]), Some(77.0), "no near reading fits");
    // Each that is not as it was read has a row, and the row names what was read, what was taken and the line.
    let note = |n: usize| text_note(&all[n], &verdicts[n], Unit::Mm);
    assert_eq!(note(0), None);
    assert_eq!(
        note(2).unwrap(),
        "check this: \"80\" was read, and its line measures 30 mm. 30 mm was taken."
    );
    assert_eq!(
        note(6).unwrap(),
        "check this: 77 mm was taken as it was read, and its line measures 31.3 mm."
    );
    assert!(note(5).unwrap().starts_with("measured, check this: 20 mm"));
}

#[test]
fn the_exact_text_of_a_pdf_is_never_replaced() {
    // The same texts, and "80" and "125" have a near reading that fits. The size that the drawing gives wins.
    let all = reads(true, &MIXED);
    let (k, verdicts) = with_text(&all, Unit::Mm, None);
    assert!((k.unwrap() - 0.97).abs() < 1e-3);
    assert_eq!(verdicts[0], Verdict::Agrees(60.0));
    for (n, given) in [(2, 80.0), (4, 125.0), (6, 77.0)] {
        assert_eq!(stays(&verdicts[n]), Some(given), "{:?}", verdicts[n]);
    }
    assert_eq!(verdicts[3], Verdict::Ask, "no number, and none is made up");
    assert_eq!(
        text_note(&all[2], &verdicts[2], Unit::Mm).unwrap(),
        "check this: 80 mm was taken as the drawing gives it, and its line measures 30 mm."
    );
    let ask = text_note(&all[3], &verdicts[3], Unit::Mm).unwrap();
    assert!(ask.starts_with("\"V40\" was read") && ask.ends_with("Type this size."));
}

#[test]
fn with_two_near_readings_that_fit_a_number_stays_as_it_was_read() {
    // The line of 62.5 is known to 1 mm only: 60 and 65 fit it, and each is one digit away from 66.
    let mut all = reads(
        false,
        &[("60", 60.0), ("45", 45.0), ("110", 110.0), ("66", 62.5)],
    );
    all[3].err = 1.0;
    let (_, verdicts) = with_text(&all, Unit::Mm, None);
    assert_eq!(stays(&verdicts[3]), Some(66.0), "{:?}", verdicts[3]);
}

#[test]
fn a_length_is_made_round_only_inside_its_own_error() {
    // At 0.97 with an error of 0.05 mm on the paper a length can be 0.13 mm of the part off.
    let all = reads(false, &[("60", 60.0), ("45", 45.0), ("", 20.1), ("", 20.3)]);
    let (_, verdicts) = with_text(&all, Unit::Mm, None);
    assert_eq!(verdicts[2], Verdict::Measured(20.0));
    assert_eq!(verdicts[3], Verdict::Ask);
}

#[test]
fn without_a_factor_a_number_is_taken_as_it_was_read() {
    // Two sizes that do not agree with each other give no factor.
    let all = reads(false, &[("60", 60.0), ("80", 30.0), ("#", 20.0)]);
    let (k, verdicts) = with_text(&all, Unit::Mm, None);
    assert_eq!(k, None);
    assert_eq!(
        verdicts,
        vec![
            Verdict::Unchecked(60.0),
            Verdict::Unchecked(80.0),
            Verdict::Ask
        ]
    );
    // The factor of the lines alone, when it is sure, checks them.
    let (_, verdicts) = with_text(&all, Unit::Mm, Some(0.97));
    assert_eq!(verdicts[0], Verdict::Agrees(60.0));
    assert_eq!(taken(&verdicts[1]), Some(30.0));
    assert_eq!(verdicts[2], Verdict::Measured(20.0));
}
