//! A number across a round part without a sign for a diameter, when the reader already said something about it (#301): it stays one
//! guess, with the mark and the question that the builder's own guess has (#188). The sheet is made up. Original code.

use crate::answers_tests::common::post::{ABOVE, AT, standing, with_signs, without_signs};
use crate::ask::Question;
use crate::stands_tests::tried_from;
use crate::tried::Doubt::{self, Build, Stop};
use pdf2sc_plugin::file::Kind;
use pdf2sc_reader::sizes::Doubt::LengthOrDiameter;

/// The two sizes across the part, each with the reader's doubt. `read`: it reads them as diameters, else as lengths.
fn asked(read: bool, doubt: Doubt) -> Result<(String, String, Vec<String>), String> {
    let part = standing(AT, ABOVE);
    let before = part.sizes.len();
    let part = if read { with_signs } else { without_signs }(part, AT);
    let tried = tried_from(&part, doubt, &|file| {
        let own = before..file.dimensions.len();
        let kind = if read { Kind::Diameter } else { Kind::Length };
        assert!(own.clone().all(|i| file.dimensions[i].kind == kind));
        own.map(|i| (i, vec![Question::from(&LengthOrDiameter)]))
            .collect()
    });
    let made = tried.map_err(|why| why.rule)?;
    let name = made.guesses.title(&made.built, Some("a.pdf"));
    let line = made.guesses.line(None, 400).unwrap_or_default();
    let checks = made.built.params.checks.iter();
    Ok((name, line, checks.map(|c| c.ask.clone()).collect()))
}

#[test]
fn a_missing_sign_is_one_guess_and_one_question_whoever_takes_it() {
    for read in [true, false] {
        let (name, line, asks) = asked(read, Build).expect("a part");
        assert!(name.starts_with("CHECK: "), "{name}");
        let says = "Built, but 2 sizes without a sign are taken as diameters.";
        assert_eq!(line, says);
        assert_eq!(asks, ["is it a diameter?"; 2], "read as a diameter: {read}");
    }
}

#[test]
fn who_wants_to_be_asked_gets_no_part() {
    for read in [true, false] {
        let why = asked(read, Stop).expect_err("no part");
        let rule = "lengths across a round part, and no sign for a diameter";
        assert_eq!(why, rule);
    }
}
