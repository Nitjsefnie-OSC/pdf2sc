//! One note about a chamfer where more edges are drawn that large (#188, docs/decisions/201-assumed.md). All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down};
use pdf2sc_plugin::assume::assume;
use pdf2sc_plugin::build::plan::{Which, plan_with};
use pdf2sc_plugin::comment::mark;
use pdf2sc_plugin::file::{File, read};
use pdf2sc_plugin::kept::Kept;
use serde_json::{Value, json};

const X: [f64; 2] = [100.0, 370.0];
const Y: [f64; 2] = [140.0, 320.0];

/// A shelf of 90 x 60 x 12 mm, 3 points for a mm, whose corners are cut off by so many mm, in three views.
fn shelf(cut: [f64; 4], note: &'static str) -> Drawing {
    let mut d = Drawing::new();
    let ([left, right], [top, low]) = (X, Y);
    let [a, b, c, e] = cut.map(|mm| 3.0 * mm);
    d.solid.extend([
        [left + a, top, right - b, top],
        [right - b, top, right, top + b],
        [right, top + b, right, low - c],
        [right, low - c, right - c, low],
        [right - c, low, left + e, low],
        [left + e, low, left, low - e],
        [left, low - e, left, top + a],
        [left, top + a, left + a, top],
    ]);
    d.solid.extend(box_of(440.0, top, 476.0, low));
    d.solid
        .extend([top + b, low - c].map(|y| [440.0, y, 476.0, y]));
    d.solid.extend(box_of(left, 60.0, right, 96.0));
    d.solid
        .extend([left + a, right - b].map(|x| [x, 60.0, x, 96.0]));
    d.sizes.extend([
        across(90.0, left, right, 350.0),
        down(60.0, top, low, 60.0),
        across(12.0, 440.0, 476.0, 350.0),
    ]);
    d.notes.push((note, "other", [left + 8.0, top + 8.0]));
    d
}

/// The file as the importer has it: it has seen all of the sheet.
fn seen(json: &Value) -> File {
    let mut file = read(json.to_string().as_bytes()).ok().unwrap();
    file.unread = Some(Vec::new());
    file
}

fn even(note: &'static str) -> Value {
    shelf([4.0; 4], note).file()
}

/// Why it was not taken. The file is as it was then.
fn question(mut file: File) -> String {
    let before: Vec<f64> = file.dimensions.iter().map(|d| d.count).collect();
    let why = assume(&mut file, true).err().expect("a question");
    let after: Vec<f64> = file.dimensions.iter().map(|d| d.count).collect();
    assert_eq!(before, after);
    format!("{}: {}", why.rule, why.about)
}

#[test]
fn one_note_is_taken_for_all_edges_drawn_that_large() {
    for note in ["4 X 45°", "4 X 45° CHAMFER", "C4"] {
        let mut file = seen(&even(note));
        assert!(plan_with(&file, Which::None).is_err());
        let all = assume(&mut file, true).unwrap();
        assert_eq!((all.len(), all[0].size), (1, 3), "{note}");
        assert_eq!(
            all[0].ask,
            "is it for all 4 chamfers that are drawn this large?"
        );
        assert!(!all[0].is_new());
        let plan = plan_with(&file, Which::None).unwrap();
        assert!(plan.sizes.contains(&3));
        let kept = Kept::new(file, None);
        let comment = mark(&kept.sizes[3], &kept);
        assert!(
            comment.contains("on the drawing \"4\", 4 times"),
            "{comment}"
        );
    }
}

#[test]
fn an_edge_drawn_in_another_size_is_no_such_chamfer() {
    // Three edges have it, and the fourth has no size.
    let mut file = seen(&shelf([4.0, 4.0, 4.0, 8.0], "4 X 45°").file());
    let (all, _) = pdf2sc_plugin::assume::take_all(&mut file, true);
    assert_eq!(
        all[0].ask,
        "is it for all 3 chamfers that are drawn this large?"
    );
}

#[test]
fn a_count_on_the_sheet_is_never_changed() {
    for note in ["1X 4 X 45°", "2X 4 X 45°", "4 X 45° 3 PLACES"] {
        let why = question(seen(&even(note)));
        assert!(why.contains("and the views show 4"), "{note}: {why}");
    }
    // The reader saw it in a text beside the note.
    let mut file = seen(&even("4 X 45°"));
    file.counted.insert(3);
    let why = question(file);
    assert!(why.contains("stands how often it is there"), "{why}");
    // The person has said it.
    let mut json = even("4 X 45°");
    json["dimensions"][3]["count"] = json!(3);
    let why = question(seen(&json));
    assert!(why.contains("and the views show 4"), "{why}");
}

#[test]
fn what_speaks_against_the_lines_speaks_against_this() {
    let mut file = seen(&even("4 X 45°"));
    file.texts.push("NOT TO SCALE".into());
    let why = question(file);
    assert!(why.contains("\"NOT TO SCALE\""), "{why}");

    let mut file = seen(&even("4 X 45°"));
    file.unread = None;
    let why = question(file);
    assert!(why.contains("does not say what else stands"), "{why}");

    // A view that is stretched along its height.
    let mut d = shelf([4.0; 4], "4 X 45°");
    d.sizes[1].value = 65.0;
    let why = question(seen(&d.file()));
    assert!(why.contains("are not drawn in one scale"), "{why}");
}

#[test]
fn a_text_about_the_same_angle_that_nobody_understood_speaks_against_it() {
    for text in ["2 x 45° both ends", "45 deg this side only"] {
        let mut file = seen(&even("4 X 45°"));
        file.texts.push(text.into());
        let why = question(file);
        assert!(why.contains("was not understood"), "{why}");
    }
    let mut d = shelf([4.0; 4], "4 X 45°");
    d.notes.push(("4 X 45° BOTTOM", "other", [200.0, 200.0]));
    let why = question(seen(&d.file()));
    assert!(why.contains("\"4 X 45° BOTTOM\""), "{why}");
    // The note itself is among the texts of the sheet, and an angle with its own lines says nothing about it.
    let mut file = seen(&even("4 X 45°"));
    file.texts.push("4 X 45°".into());
    assert_eq!(assume(&mut file, true).unwrap().len(), 1);
}
