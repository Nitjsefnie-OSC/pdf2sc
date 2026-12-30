//! A number across a round part without a sign for a diameter, when the reader already said something about it (#301): it stays one
//! guess, with the mark and the question that the builder's own guess has (#188). The sheet is made up. Original code.

use crate::answers_tests::common::post::{ABOVE, AT, standing, with_signs, without_signs};
use crate::answers_tests::common::sheet::angle;
use crate::ask::Question;
use crate::no_sign::EITHER;
use crate::sizes::{Source, read};
use crate::stands_tests::tried_from;
use crate::tests::sheet;
use crate::tried::Doubt::{self, Build, Stop};
use pdf2sc_plugin::file::Kind;
use pdf2sc_reader::Drawing;
use pdf2sc_reader::sizes::AsDiameter;
use pdf2sc_reader::sizes::Doubt::{AsDiameter as Taken, LengthOrDiameter};
use pdf2sc_reader::sizes::Kind::Length;
use pdf2sc_reader::sizes::Size;

const WHY: &str = "a round just as wide is drawn in line with it";

fn as_diameter() -> pdf2sc_reader::sizes::Doubt {
    Taken(AsDiameter {
        why: WHY.into(),
        ends: [[0.0, 0.0], [60.0, 0.0]],
    })
}

/// The two sizes across the part, each with the reader's doubt. `read`: it reads them as diameters, else as lengths.
fn asked(read: bool, doubt: Doubt) -> Result<(String, String, Vec<String>), String> {
    let part = standing(AT, ABOVE);
    let before = part.sizes.len();
    let part = if read { with_signs } else { without_signs }(part, AT);
    let tried = tried_from(&part, doubt, &|file| {
        let own = before..file.dimensions.len();
        let kind = if read { Kind::Diameter } else { Kind::Length };
        assert!(own.clone().all(|i| file.dimensions[i].kind == kind));
        let doubt = if read {
            as_diameter()
        } else {
            LengthOrDiameter
        };
        own.map(|i| (i, vec![Question::from(&doubt)])).collect()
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

/// The person sees at the size, in SolidCraft, why it was taken as a diameter.
#[test]
fn a_size_that_is_read_as_a_diameter_says_why() {
    let part = with_signs(standing(AT, ABOVE), AT);
    let tried = tried_from(&part, Build, &|file| {
        let last = file.dimensions.len() - 1;
        [(last, vec![Question::from(&as_diameter())])].into()
    });
    let made = tried.map_err(|why| why.rule).expect("a part");
    let params = made.built.params.all.iter();
    let marks = params.filter_map(|p| p["comment"].as_str().filter(|c| c.contains(WHY)));
    let marks: Vec<&str> = marks.collect();
    assert!(
        matches!(marks[..], [one] if one.starts_with("?? check this: ")),
        "{marks:?}"
    );
}

/// A length that can also be a diameter, on a part that is not round: "Build it" takes the length, which is the likelier one, and marks
/// it. "Stop and tell me" asks.
#[test]
fn a_length_that_can_be_a_diameter_never_stops_build_it() {
    let part = angle(false, &[], &[]);
    let tried = |doubt| {
        tried_from(&part, doubt, &|_| {
            [(0, vec![Question::from(&LengthOrDiameter)])].into()
        })
    };
    let made = tried(Build).map_err(|why| why.rule).expect("a part");
    let name = made.guesses.title(&made.built, Some("a.pdf"));
    assert!(name.starts_with("CHECK: "), "{name}");
    let asks = made.built.params.checks.iter().map(|c| c.ask.as_str());
    assert_eq!(asks.collect::<Vec<_>>(), [EITHER]);
    let why = tried(Stop).map(|_| ()).expect_err("no part");
    let rule = "numbers without a sign that can be lengths or diameters";
    assert_eq!(why.rule, rule);
    assert!(why.about.starts_with("No sign for a diameter at "));
    // Without the doubt nothing is asked.
    assert!(tried_from(&part, Stop, &|_| Default::default()).is_ok());
}

/// The question names the diameter itself. What else the number can be is asked beside it.
#[test]
fn only_the_reading_with_the_sign_is_left_out() {
    let drawing = Drawing::open(sheet()).expect("a PDF");
    let page = drawing.read(0).expect("a page");
    let mut sizes = page.sizes().map_err(|e| e.to_string()).expect("its sizes");
    let sure = |s: &&mut Size| s.kind == Length && s.sure() && s.others.is_empty();
    let size = sizes.sizes.iter_mut().find(sure).expect("a length");
    size.others = vec!["1 1/2".into(), format!("\u{d8}{}", size.text)];
    size.doubts.push(LengthOrDiameter);
    let source = Source {
        name: "a.pdf",
        sha256: &"a".repeat(64),
        pages: 1,
        kind: "pdf",
    };
    let read = read(&page, &sizes, &source, None, Build).map_err(|why| why.rule);
    let read = read.expect("the sizes");
    let mut asks = read.doubts.values().filter_map(|all| {
        let all: Vec<&str> = all.iter().map(|a| a.short.as_str()).collect();
        all.contains(&EITHER).then_some(all)
    });
    let asks = asks.next().expect("its questions");
    assert!(asks.contains(&"or is it 1 1/2?"), "{asks:?}");
}
