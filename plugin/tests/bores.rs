//! Turned parts as shops draw them: a bore that only dashed lines show, a thread in it, a note about a chamfer (#104), and two
//! diameters that are drawn equally large (#107). And the frame of a sheet that ends far from the edge of its page. All
//! drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down, pin, ring, round};
use common::{after, open, set, told};
use pdf2sc_plugin::build::sheet::Marked;
use serde_json::json;
use std::f64::consts::TAU;

const M: f64 = 210.0;
const ALL: [f64; 3] = [0.3, 2.4, 4.5];

fn circles(d: &mut Drawing, radii: &[f64]) {
    d.arcs
        .extend(radii.iter().map(|r| [440.0, M, *r, 0.0, TAU]));
}

/// A diameter with its dimension line at `x`, and its two extension lines from there to `to`.
fn diameter(d: &mut Drawing, value: f64, r: f64, x: f64, to: f64) {
    d.sizes.push(round("diameter", value, [x, M], r, ALL));
    let way = (to - x).signum();
    d.thin
        .extend([M - r, M + r].map(|y| [x - 6.0 * way, y, to - 3.0 * way, y]));
}

#[test]
fn a_note_about_a_chamfer_gives_both_of_its_lengths() {
    let file = pin(Some("2 X 45°")).file();
    let text = told(&file);
    assert!(text.starts_with("Will be built: a turned part"), "{text}");
    assert!(
        text.contains("diameter_1 (Ø30 mm) - 2 * chamfer (2 mm)"),
        "{text}"
    );
    // It is a parameter like every other size.
    let (_, rows) = open(&file, &[]);
    assert!(rows.iter().any(|r| r.name == "chamfer" && r.size == "2 mm"));
    // Its length has no place on the page, but it is not the thickness of the part.
    let read = pdf2sc_plugin::file::read(file.to_string().as_bytes())
        .ok()
        .unwrap();
    let plan = pdf2sc_plugin::build::plan::plan(&read).unwrap();
    let thick = |m: &Marked| matches!(m, Marked::Thick(..));
    assert!(!plan.sheet.sizes.iter().any(thick));
    let text = told(&pin(None).file());
    assert!(text.contains("without a size"), "{text}");
}

/// A plate of 80 x 40 x 10 mm with one corner cut off by 5 mm, in three views.
fn cut_corner(note: &'static str) -> Drawing {
    let mut d = cut_corners(note);
    let (x, y, right, low) = (100.0, 150.0, 340.0, 270.0);
    d.solid.splice(
        0..6,
        [
            [x + 15.0, y, right, y],
            [right, y, right, low],
            [right, low, x, low],
            [x, low, x, y + 15.0],
            [x, y + 15.0, x + 15.0, y],
        ],
    );
    d.solid
        .retain(|l| *l != [right - 15.0, 60.0, right - 15.0, 90.0]);
    d
}

#[test]
fn a_note_that_is_used_for_one_edge_is_said_too() {
    for d in [
        cut_corner("5 X 45°"),
        cut_corner("5x45°"),
        cut_corner("C5"),
        cut_corner("5 X 5"),
        pin(Some("2 X 45°")),
        pin(Some("C 2")),
    ] {
        let text = told(&d.file());
        assert!(text.starts_with("Will be built: "), "{text}");
        let assumed = after(&text, "Assumed: ");
        assert!(
            assumed.contains("is both lengths of the one slanted edge that is drawn this large"),
            "{text}"
        );
    }
}

#[test]
fn a_number_that_can_be_a_length_or_a_count_is_a_question() {
    for d in [
        cut_corner("5X 45°"),
        cut_corners("5X 45° TYP"),
        cut_corner("5X 5"),
        pin(Some("2X 45°")),
    ] {
        let text = told(&d.file());
        assert!(text.starts_with("The part cannot be built: "), "{text}");
        assert!(
            text.contains("how long it is or how many there are"),
            "{text}"
        );
        assert!(text.contains("2X 1 X 45° for two edges"), "{text}");
    }
    // Where no edge is drawn that large it stays a note, and the edge has no size.
    let text = told(&pin(Some("3X 45°")).file());
    assert!(text.contains("without a size"), "{text}");
}

#[test]
fn a_note_that_does_not_fit_the_drawn_edge_gives_nothing() {
    for (note, words) in [
        ("3 X 45°", "without a size"),
        ("2 X 30°", "without a size"),
        ("2X 2 X 45°", "counts more or fewer edges"),
        ("2 X 45° MAX", "without a size"),
        ("C3", "without a size"),
        ("2 X 3", "without a size"),
        ("2X C2", "counts more or fewer edges"),
        ("2X 2 X 2", "without a size"),
    ] {
        let text = told(&pin(Some(note)).file());
        assert!(
            text.starts_with("The part cannot be built: "),
            "{note}: {text}"
        );
        assert!(text.contains(words), "{note}: {text}");
    }
    let mut file = pin(Some("2 X 45°")).file();
    let last = file["dimensions"].as_array().unwrap().len() - 1;
    set(&mut file["dimensions"][last], json!({"confirmed": false}));
    let text = told(&file);
    assert!(text.contains("nobody has confirmed"), "{text}");
}

/// `2 X 2` can be an undercut or a pocket. The part is built without it when it does not fit, or when the edge has its size already.
#[test]
fn a_note_with_two_equal_numbers_about_something_else_stays_a_note() {
    let undercut = ("2 X 2", "other", [150.0, M - 45.0]);
    let mut after_it = pin(Some("2 X 45°"));
    after_it.notes.push(undercut);
    let mut before_it = pin(None);
    before_it.notes.push(undercut);
    before_it.notes.extend(pin(Some("2 X 45°")).notes);
    let mut pockets = pin(Some("4X 2 X 2"));
    pockets.sizes.push(across(2.0, 214.0, 220.0, 320.0));
    pockets
        .sizes
        .push(round("diameter", 26.0, [440.0, M], 39.0, ALL));
    for (d, note) in [
        (after_it, "\"2 X 2\""),
        (before_it, "\"2 X 2\""),
        (pockets, "\"4X 2 X 2\""),
    ] {
        let text = told(&d.file());
        assert!(text.starts_with("Will be built: "), "{text}");
        assert!(after(&text, "Not built: ").contains(note), "{text}");
    }
}

/// A plate of 80 x 40 x 10 mm with two corners cut off by 5 mm, in three views.
fn cut_corners(note: &'static str) -> Drawing {
    let mut d = Drawing::new();
    let (x, y, right, low) = (100.0, 150.0, 340.0, 270.0);
    d.solid.extend([
        [x + 15.0, y, right - 15.0, y],
        [right - 15.0, y, right, y + 15.0],
        [right, y + 15.0, right, low],
        [right, low, x, low],
        [x, low, x, y + 15.0],
        [x, y + 15.0, x + 15.0, y],
    ]);
    d.solid.extend(box_of(440.0, y, 470.0, low));
    d.solid.push([440.0, y + 15.0, 470.0, y + 15.0]);
    d.solid.extend(box_of(x, 60.0, right, 90.0));
    d.solid
        .extend([x + 15.0, right - 15.0].map(|at| [at, 60.0, at, 90.0]));
    d.sizes.extend([
        across(80.0, x, right, 300.0),
        down(40.0, y, low, 60.0),
        across(10.0, 440.0, 470.0, 300.0),
    ]);
    d.notes.push((note, "other", [x + 7.0, y + 7.0]));
    d
}

#[test]
fn one_note_counts_for_equal_corners_only_when_it_says_so() {
    for note in ["5 X 45° TYP", "2X 5 X 45°", "C5 TYP", "2X 5 X 5"] {
        let text = told(&cut_corners(note).file());
        assert!(text.starts_with("Will be built: "), "{note}: {text}");
        let assumed = after(&text, "Assumed: ");
        assert!(assumed.contains("counts for the 2 slanted edges"), "{text}");
    }
    let text = told(&cut_corners("5 X 45°").file());
    assert!(text.contains("counts more or fewer edges"), "{text}");
    assert!(text.contains("1, and the views show 2"), "{text}");
}

/// A bush of 40 x 30 mm: a bore of 10 mm, and at its left end one of 20 mm, 10 mm deep. Only dashed lines show them.
fn bush() -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, M - 60.0, 190.0, M + 60.0));
    d.dashed.extend([
        [100.0, M - 30.0, 130.0, M - 30.0],
        [100.0, M + 30.0, 130.0, M + 30.0],
        [130.0, M - 30.0, 130.0, M + 30.0],
        [130.0, M - 15.0, 190.0, M - 15.0],
        [130.0, M + 15.0, 190.0, M + 15.0],
    ]);
    circles(&mut d, &[60.0, 15.0]);
    d.dashed_arcs.push([440.0, M, 30.0, 0.0, TAU]);
    d.sizes.push(across(30.0, 100.0, 190.0, 300.0));
    d.sizes.push(across(10.0, 100.0, 130.0, 285.0));
    diameter(&mut d, 40.0, 60.0, 60.0, 100.0);
    diameter(&mut d, 20.0, 30.0, 80.0, 100.0);
    d
}

fn with_bore(mut d: Drawing) -> Drawing {
    diameter(&mut d, 10.0, 15.0, 215.0, 190.0);
    d
}

#[test]
fn dashed_lines_are_a_bore_when_an_end_view_shows_it_round() {
    let text = told(&with_bore(bush()).file());
    assert!(text.starts_with("Will be built: a turned part"), "{text}");
    assert!(
        text.contains(
            "a bore from end to end, with the diameters diameter_2 (Ø20 mm), diameter_3 (Ø10 mm)"
        ),
        "{text}"
    );
    // Without the end view they can be anything.
    let mut alone = with_bore(bush());
    alone.arcs.clear();
    alone.dashed_arcs.clear();
    let text = told(&alone.file());
    assert!(text.starts_with("The part cannot be built: "), "{text}");
}

#[test]
fn a_thread_in_a_bore_is_its_drill() {
    // M12: the outside at 18 points, the drill of 10.2 mm at 15.3.
    let mut d = bush();
    for l in &mut d.dashed[3..5] {
        let up = if l[1] < M { -1.0 } else { 1.0 };
        (l[1], l[3]) = (M + up * 15.3, M + up * 15.3);
    }
    d.dashed.extend([
        [130.0, M - 18.0, 190.0, M - 18.0],
        [130.0, M + 18.0, 190.0, M + 18.0],
    ]);
    d.arcs[1][2] = 15.3;
    d.dashed_arcs.push([440.0, M, 18.0, 0.0, TAU]);
    d.notes.push(("M12 THRU", "thread", [460.0, M - 60.0]));
    let text = told(&d.file());
    assert!(text.starts_with("Will be built: a turned part"), "{text}");
    assert!(text.contains("drilled for the thread M12x1.75"), "{text}");
    assert!(after(&text, "Assumed: ").contains("the drill of the thread"));
}

/// A turned part in three steps of 20 mm; both ends are drawn 20 mm wide, and the left one says 20.2. `ends`: where the
/// extension lines of the two end.
fn close(ends: [f64; 2]) -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, M - 30.0, 160.0, M + 30.0));
    d.solid.extend(box_of(160.0, M - 45.0, 220.0, M + 45.0));
    d.solid.extend(box_of(220.0, M - 30.0, 280.0, M + 30.0));
    circles(&mut d, &[45.0, 30.0]);
    d.sizes.extend([
        across(60.0, 100.0, 280.0, 330.0),
        across(20.0, 100.0, 160.0, 300.0),
        across(40.0, 100.0, 220.0, 315.0),
        round("diameter", 30.0, [190.0, M], 45.0, ALL),
    ]);
    diameter(&mut d, 20.2, 30.0, 70.0, ends[0]);
    diameter(&mut d, 20.0, 30.0, 310.0, ends[1]);
    d
}

#[test]
fn two_diameters_that_are_drawn_alike_go_by_their_extension_lines() {
    let text = told(&close([100.0, 280.0]).file());
    assert!(text.starts_with("Will be built: a turned part"), "{text}");
    let wide = "diameter_2 (Ø20.2 mm), diameter_1 (Ø30 mm), diameter_3 (Ø20 mm) from left to right";
    assert!(text.contains(wide), "{text}");
}

#[test]
fn without_a_clear_place_two_close_diameters_stay_a_question() {
    let mut none = close([100.0, 280.0]);
    none.thin.clear();
    let mut one = close([100.0, 280.0]);
    one.thin.truncate(2);
    for d in [none, one] {
        let text = told(&d.file());
        assert!(
            text.contains("two diameters too close to tell apart"),
            "{text}"
        );
        assert!(text.contains("extension lines do not say"), "{text}");
    }
}

#[test]
fn a_frame_that_ends_far_from_the_edge_of_the_page_is_no_part() {
    let mut d = pin(Some("2 X 45°"));
    // The page is 1190.551 x 841.89 points; a title stands above the frame and below it.
    d.solid.extend(box_of(20.0, 130.0, 1170.0, 640.0));
    let text = told(&d.file());
    assert!(text.starts_with("Will be built: "), "{text}");
    assert!(text.contains("4 lines of the sheet (its frame"), "{text}");
    // With a size at it, it is a part.
    d.sizes.push(across(383.0, 20.0, 1170.0, 700.0));
    let text = told(&d.file());
    assert!(text.contains("a shape as wide as the page"), "{text}");
}

#[test]
fn a_bore_that_only_the_end_shows_goes_through_and_says_so_when_nobody_did() {
    for (words, said) in [(None, true), (Some("THRU"), false)] {
        let text = told(&ring(words).file());
        assert!(text.starts_with("Will be built: a turned part"), "{text}");
        let bore = "a bore from end to end, with the diameter diameter_2 (Ø40 mm)";
        assert!(text.contains(bore), "{text}");
        let assumed = "the hole diameter_2 (Ø40 mm) goes through: nothing beside its size says so";
        assert_eq!(text.contains(assumed), said, "{text}");
    }
}

#[test]
fn a_diameter_beside_no_circle_of_its_size_or_with_other_lines_is_no_bore() {
    // Hidden lines somewhere: then they would show the bore too.
    let mut d = ring(Some("THRU"));
    d.dashed.push([100.0, M - 20.0, 124.0, M - 20.0]);
    let text = told(&d.file());
    assert!(text.starts_with("The part cannot be built: "), "{text}");
    // The end view has no circle that is as wide.
    let mut d = ring(Some("THRU"));
    d.arcs[1][2] = 50.0;
    let text = told(&d.file());
    assert!(text.starts_with("The part cannot be built: "), "{text}");
    // Its mark is neither above nor beside the end view.
    let mut d = ring(Some("THRU"));
    d.sizes[1] = round("diameter", 60.0, [600.0, M - 110.0], 90.0, ALL);
    let text = told(&d.file());
    assert!(text.contains("off the middle of a turned part"), "{text}");
}

/// A pin of 60 and 40 mm, 16 mm long, with a blind bore in its wide end: no one has said the projection. `radii`: the circles
/// of the view at its right.
fn no_projection(radii: &[f64]) -> String {
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, M - 90.0, 124.0, M + 90.0));
    d.solid.extend(box_of(124.0, M - 60.0, 148.0, M + 60.0));
    d.dashed.extend([
        [100.0, M - 30.0, 112.0, M - 30.0],
        [112.0, M - 30.0, 112.0, M + 30.0],
        [112.0, M + 30.0, 100.0, M + 30.0],
    ]);
    circles(&mut d, radii);
    d.sizes.push(across(16.0, 100.0, 148.0, 330.0));
    d.sizes.push(across(8.0, 100.0, 124.0, 320.0));
    d.sizes.push(across(4.0, 100.0, 112.0, 310.0));
    diameter(&mut d, 60.0, 90.0, 260.0, 124.0);
    diameter(&mut d, 20.0, 30.0, 80.0, 100.0);
    diameter(&mut d, 40.0, 60.0, 170.0, 148.0);
    let mut file = d.file();
    file["drawing"]["projection"] = json!(null);
    told(&file)
}

#[test]
fn the_end_view_of_a_turned_part_says_which_end_it_shows() {
    // From the right the step is seen, from the left the bore.
    for radii in [[90.0, 60.0], [90.0, 30.0]] {
        let text = no_projection(&radii);
        assert!(text.starts_with("Will be built: a turned part"), "{text}");
    }
    // This is what no end shows.
    let text = no_projection(&[90.0, 60.0, 30.0]);
    assert!(text.contains("does not name its projection"), "{text}");
    let text = no_projection(&[90.0]);
    assert!(text.contains("does not name its projection"), "{text}");
}
