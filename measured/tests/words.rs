//! What a person would read, and a text together with its line.
//! Provenance: original; the sizes are made up here.

use pdf2sc_measured::{
    Edges, Lines, Read, Round, Sheet, Unit, Verdict, Way, find, number, say, with_text, written,
};

fn lines(k: f64) -> Lines {
    Lines {
        edges: vec![
            Edges {
                way: Way::Across,
                at: [0.0, 80.0, 10.0, 70.0].map(|p| p * k).to_vec(),
            },
            Edges {
                way: Way::Up,
                at: [0.0, 50.0, 10.0, 40.0].map(|p| p * k).to_vec(),
            },
        ],
        rounds: vec![Round {
            wide: 6.0 * k,
            high: 6.0 * k,
            arc: false,
        }],
        error: 0.01,
        ..Lines::default()
    }
}

fn sheet(print: f64) -> Sheet {
    Sheet {
        unit: Some(Unit::Mm),
        scale: Some(1.0),
        paper: Some([297.0, 210.0]),
        frame: Some([267.0 * print, 190.0 * print]),
        ..Sheet::default()
    }
}

#[test]
fn a_sure_factor_gets_one_row_and_each_size_its_mark() {
    let sheet = sheet(0.97);
    let said = say(&find(&lines(0.97), &sheet).unwrap(), &sheet);
    assert_eq!(said.name_begins, "CHECK: ");
    assert_eq!(
        said.rows[0],
        "Measured from the lines: the sheet has no sizes. Factor 0.97: it was printed smaller. Scale 1:1 from the title block."
    );
    assert_eq!(said.question, None);
    assert!(
        said.sizes
            .iter()
            .all(|s| s.starts_with("measured, check this: "))
    );
    assert!(
        said.sizes
            .contains(&"measured, check this: 50 mm (the lines measure 50 ± 0.01 mm)".to_string())
    );
}

#[test]
fn a_factor_that_is_not_sure_gets_the_question_and_no_size() {
    let sheet = Sheet {
        scale: None,
        ..sheet(0.97)
    };
    let said = say(&find(&lines(0.97), &sheet).unwrap(), &sheet);
    assert_eq!(said.question, Some("Type one size that you know."));
    assert!(said.sizes.is_empty());
    assert!(
        said.rows[0].ends_with("it names no scale, and the double of each length is as round."),
        "{}",
        said.rows[0]
    );
}

#[test]
fn numbers_are_written_as_a_person_writes_them() {
    assert_eq!(written(12.5, Unit::Mm), "12.5 mm");
    assert_eq!(written(30.0, Unit::Mm), "30 mm");
    assert_eq!(written(1.375, Unit::Inch), "1 3/8 in");
    assert_eq!(written(0.4375, Unit::Inch), "7/16 in");
    assert_eq!(written(0.45, Unit::Inch), "0.45 in");
    assert_eq!(written(2.0, Unit::Inch), "2 in");
}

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

/// Sizes of one sheet, drawn at 0.97, each with the text that was read.
fn reads(texts: &[(&str, f64)]) -> Vec<Read> {
    let read = |&(text, real): &(&str, f64)| Read {
        text: text.to_string(),
        long: real * 0.97,
        err: 0.05,
    };
    texts.iter().map(read).collect()
}

#[test]
fn a_number_that_does_not_fit_its_line_is_a_slip_and_the_line_says_which() {
    let all = reads(&[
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
    ]);
    let (k, verdicts) = with_text(&all, Unit::Mm, None);
    assert!((k.unwrap() - 0.97).abs() < 1e-3);
    assert_eq!(verdicts[0], Verdict::Agrees(60.0));
    assert_eq!(
        verdicts[2],
        Verdict::Slip(30.0),
        "read as 80, and its line says 30.0"
    );
    assert_eq!(
        verdicts[3],
        Verdict::Slip(40.0),
        "a sign that was taken for a letter"
    );
    assert_eq!(verdicts[4], Verdict::Slip(12.5), "a lost point");
    assert_eq!(
        verdicts[5],
        Verdict::Measured(20.0),
        "nothing was read, and the line is 20.0"
    );
    assert_eq!(verdicts[6], Verdict::Ask, "no near reading fits");
}

#[test]
fn without_a_factor_a_number_is_taken_as_it_was_read() {
    // Two sizes that do not agree with each other give no factor.
    let all = reads(&[("60", 60.0), ("80", 30.0), ("#", 20.0)]);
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
    assert_eq!(
        verdicts,
        vec![
            Verdict::Agrees(60.0),
            Verdict::Slip(30.0),
            Verdict::Measured(20.0)
        ]
    );
}
