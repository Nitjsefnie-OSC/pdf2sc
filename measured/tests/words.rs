//! What a person would read, and a text together with its line.
//! Provenance: original; the sizes are made up here.

use pdf2sc_measured::{
    Edges, Known, Lines, Lone, Read, Round, Sheet, Unit, Verdict, Way, find, number, say,
    with_text, written,
};

const MARK: &str = "measured, check this: ";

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
    assert!(said.sizes.iter().all(|s| s.starts_with(MARK)));
    assert!(
        said.sizes
            .contains(&"measured, check this: 50 mm (the lines measure 50 ± 0.04 mm)".to_string())
    );
}

#[test]
fn without_a_scale_each_size_is_given_with_its_mark_and_the_offer_to_type_one() {
    let sheet = Sheet {
        scale: None,
        ..sheet(0.97)
    };
    let said = say(&find(&lines(0.97), &sheet).unwrap(), &sheet);
    assert_eq!(said.question, Some("Type one size that you know."));
    assert_eq!(said.name_begins, "CHECK: ");
    // 50 mm at 0.97, measured on the paper as it is.
    let note = "measured, check this: 48.5 ± 0.04 mm, and no round number is near".to_string();
    assert!(said.sizes.contains(&note), "{:?}", said.sizes);
    assert!(said.sizes.iter().all(|s| s.starts_with(MARK)));
    let end =
        "it names no scale, and the double of each length is as round. The scale 1:1 was taken.";
    assert!(said.rows[0].ends_with(end), "{}", said.rows[0]);
}

#[test]
fn a_stated_scale_without_a_second_witness_gives_the_sizes_and_the_first_row_names_it() {
    for (print, end) in [
        (1.0, "was taken."),
        (0.97, "was taken, on a page that was printed at 0.97."),
    ] {
        let sheet = Sheet {
            frame: None,
            ..sheet(print)
        };
        let said = say(&find(&lines(print), &sheet).unwrap(), &sheet);
        let row = &said.rows[0];
        let end = format!("The scale 1:1 from the title block {end}");
        assert!(row.ends_with(&end), "{row}");
        let note = "measured, check this: 50 mm (the lines measure 50 ± 0.04 mm)".to_string();
        assert!(said.sizes.contains(&note), "{:?}", said.sizes);
        assert!(said.sizes.iter().all(|s| s.starts_with(MARK)));
        assert_eq!(said.question, Some("Type one size that you know."));
    }
}

#[test]
fn a_scale_that_the_lines_speak_against_is_not_said_to_be_taken() {
    // Drawn 1:1, and the title block says 2:1: 25, 15 and 7 would be 12.5, 7.5 and 3.5.
    let lines = Lines {
        edges: vec![Edges {
            way: Way::Across,
            at: vec![0.0, 25.0, 40.0, 47.0, 82.0],
        }],
        lone: [15.0, 7.0, 21.0]
            .map(|long| Lone { way: Way::Up, long })
            .to_vec(),
        error: 0.01,
        ..Lines::default()
    };
    let sheet = Sheet {
        scale: Some(2.0),
        ..sheet(1.0)
    };
    let said = say(&find(&lines, &sheet).unwrap(), &sheet);
    let end = "the scale 2:1 with this frame does not fit the lengths, which are round at another size. Factor 1 was taken, at which the lengths are round.";
    assert!(said.rows[0].ends_with(end), "{}", said.rows[0]);
}

#[test]
fn who_has_typed_a_size_is_not_asked_again_when_nothing_shows_whether_the_page_is_level() {
    let mut lines = lines(0.97);
    lines.rounds.clear();
    let known = Known {
        long: 80.0 * 0.97,
        is: 80.0,
        unit: Unit::Mm,
    };
    let sheet = Sheet {
        known: Some(known),
        ..Sheet::default()
    };
    let found = find(&lines, &sheet).unwrap();
    assert!(!found.is_sure());
    let said = say(&found, &sheet);
    assert_eq!(said.question, None);
    let end = "All sizes go by the one size that you typed.";
    assert!(said.rows[0].ends_with(end), "{}", said.rows[0]);
    assert!(!said.sizes.is_empty() && said.sizes.iter().all(|s| s.starts_with(MARK)));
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
fn a_length_is_made_round_only_inside_its_own_error() {
    // At 0.97 with an error of 0.05 mm on the paper a length can be 0.13 mm of the part off.
    let all = reads(&[("60", 60.0), ("45", 45.0), ("", 20.1), ("", 20.3)]);
    let (_, verdicts) = with_text(&all, Unit::Mm, None);
    assert_eq!(verdicts[2], Verdict::Measured(20.0));
    assert_eq!(verdicts[3], Verdict::Ask);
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
