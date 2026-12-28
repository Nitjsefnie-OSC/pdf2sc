//! What is taken when a size is missing, and what speaks against it (#201, docs/decisions/201-assumed.md). All drawings are made
//! up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down, round};
use pdf2sc_plugin::assume::{Taken, assume};
use pdf2sc_plugin::build::Stop;
use pdf2sc_plugin::build::plan::{Which, plan_with};
use pdf2sc_plugin::comment::mark;
use pdf2sc_plugin::file::{File, read};
use pdf2sc_plugin::kept::Kept;
use serde_json::{Value, json};

const X: f64 = 100.0;
const Y: f64 = 150.0;
const ALL: [f64; 3] = [0.3, 2.4, 4.5];
const WHOLE: f64 = std::f64::consts::TAU;

/// A plate of 80 x 40 x 10 mm, 3 points for a mm, with a hole of 6 mm at each of these places. Only the first hole has its
/// size, and none has a place.
fn plate(holes: &[[f64; 2]]) -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(X, Y, X + 240.0, Y + 120.0));
    d.solid.extend(box_of(440.0, Y, 470.0, Y + 120.0));
    for [x, y] in holes {
        d.arcs.push([X + x, Y + y, 9.0, 0.0, WHOLE]);
        for wall in [y - 9.0, y + 9.0] {
            d.dashed.push([440.0, Y + wall, 470.0, Y + wall]);
        }
    }
    let [x, y] = holes[0];
    d.sizes.extend([
        across(80.0, X, X + 240.0, 300.0),
        down(40.0, Y, Y + 120.0, 60.0),
        across(10.0, 440.0, 470.0, 300.0),
        round("diameter", 6.0, [X + x, Y + y], 9.0, ALL),
    ]);
    d
}

/// The same with two holes and their places: only for how many of them the one size is stands nowhere.
fn pair() -> Drawing {
    let mut d = plate(&[[60.0, 60.0], [180.0, 60.0]]);
    d.sizes.extend([
        across(20.0, X, X + 60.0, 130.0),
        across(60.0, X, X + 180.0, 120.0),
        down(20.0, Y, Y + 60.0, 370.0),
    ]);
    d
}

fn one() -> Drawing {
    plate(&[[120.0, 60.0]])
}

/// The file as the importer has it: it has seen all of the sheet.
fn seen(json: &Value) -> File {
    let mut file = read(json.to_string().as_bytes()).ok().unwrap();
    file.unread = Some(Vec::new());
    file
}

fn taken(d: &Drawing) -> (File, Vec<Taken>) {
    let mut file = seen(&d.file());
    let taken = assume(&mut file, true).unwrap();
    assert!(plan_with(&file, Which::None).is_ok());
    (file, taken)
}

/// Why nothing was taken. The file is as it was then.
fn question(mut file: File) -> Stop {
    let before = file.dimensions.len();
    let counts: Vec<f64> = file.dimensions.iter().map(|d| d.count).collect();
    let why = assume(&mut file, true).err().expect("a question");
    assert_eq!(file.dimensions.len(), before);
    assert!(file.dimensions.iter().map(|d| d.count).eq(counts));
    assert!(file.dimensions.iter().all(|d| d.words.is_none()));
    why
}

fn says(file: File, words: &str) {
    let about = question(file).about;
    let not = "it was not taken from the lines, because";
    assert!(about.contains(not) && about.contains(words), "{about}");
}

fn comment(file: File, size: usize) -> String {
    let kept = Kept::new(file, None);
    mark(&kept.sizes[size], &kept)
}

#[test]
fn a_sheet_that_is_not_to_scale_is_a_question() {
    for d in [one(), pair()] {
        let mut note = seen(&d.file());
        note.texts.push("DO NOT SCALE DRAWING".into());
        says(note, "\"DO NOT SCALE DRAWING\"");
        let mut json = d.file();
        json["drawing"]["title_block"]["scale"] = json!("N.T.S.");
        says(seen(&json), "\"N.T.S.\"");
    }
}

#[test]
fn sizes_that_disagree_with_the_lines_speak_against_it() {
    // A picture that is stretched along its height, and a view with a piece broken out of its length.
    for (size, value) in [(1, 42.0), (0, 200.0)] {
        for mut d in [one(), pair()] {
            d.sizes[size].value = value;
            says(
                seen(&d.file()),
                "are not drawn in one scale in the front view",
            );
        }
    }
}

#[test]
fn a_file_without_its_sheet_gets_nothing() {
    for d in [one(), pair()] {
        let mut file = seen(&d.file());
        file.unread = None;
        says(file, "does not say what else stands on the drawing");
    }
}

#[test]
fn a_hole_that_is_drawn_in_the_middle_is_put_there() {
    let (file, all) = taken(&one());
    assert_eq!((all.len(), all[0].size), (1, 3));
    assert_eq!(all[0].ask, "is it in the middle?");
    // The word is not on the drawing, and nothing says so.
    let comment = comment(file, 3);
    assert!(!comment.to_uppercase().contains("CENTERED"), "{comment}");
    let plan = plan_with(&seen(&one().file()), Which::None);
    assert!(plan.is_err());
}

#[test]
fn a_hole_beside_the_middle_is_not_put_there() {
    // A mm beside it.
    let d = plate(&[[123.0, 60.0]]);
    assert_eq!(question(seen(&d.file())).rule, "a place without a size");
    // The person has said that it is not meant so.
    assert!(assume(&mut seen(&one().file()), false).is_err());
}

#[test]
fn a_dimension_line_to_the_middle_whose_number_was_not_read_is_a_question() {
    let with = |line: [[f64; 2]; 2]| {
        let mut file = seen(&one().file());
        file.unread = Some(vec![line]);
        file
    };
    let words = "the number of a dimension line there could not be read";
    says(with([[X, 130.0], [X + 120.0, 130.0]]), words);
    says(with([[370.0, Y], [370.0, Y + 60.0]]), words);
    // One at another place is none.
    let mut file = with([[X, 130.0], [X + 200.0, 130.0]]);
    assert_eq!(assume(&mut file, true).unwrap().len(), 1);
}

#[test]
fn what_was_taken_before_the_question_is_not_kept() {
    // The size is taken for both, and nobody knows where they are.
    let mut file = seen(&plate(&[[60.0, 60.0], [180.0, 60.0]]).file());
    let (all, _) = pdf2sc_plugin::assume::take_all(&mut file, true);
    assert_eq!((all.len(), file.dimensions[3].count), (1, 2.0));
    pdf2sc_plugin::assume::undo(&mut file, all);
    assert_eq!(file.dimensions[3].count, 1.0);
    assert_eq!(question(file).rule, "a place without a size");
}

#[test]
fn equal_rounds_get_the_one_size() {
    let (file, all) = taken(&pair());
    assert_eq!((all.len(), all[0].size), (1, 3));
    assert_eq!(all[0].ask, "is it for all 2 equal rounds?");
    assert_eq!(file.dimensions[3].count, 2.0);
    // Its own words say for how many it is.
    let mut json = pair().file();
    json["dimensions"][3]["text"] = json!("1X \u{d8}6");
    says(seen(&json), "stands how often it is there");
    // Of three rounds one has the same size again: it is for the other two.
    let mut three = plate(&[[60.0, 60.0], [180.0, 60.0], [120.0, 60.0]]);
    let last = [X + 120.0, Y + 60.0];
    three.sizes.push(round("diameter", 6.0, last, 9.0, ALL));
    let mut file = seen(&three.file());
    let (all, _) = pdf2sc_plugin::assume::take_all(&mut file, true);
    assert_eq!(all[0].ask, "is it for all 2 equal rounds?");
    // Another one has another size.
    let mut d = pair();
    let at = [X + 180.0, Y + 60.0];
    d.sizes.push(round("diameter", 6.1, at, 9.0, ALL));
    let (_, none) = taken(&d);
    assert!(none.is_empty());
}
