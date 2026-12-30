//! Slice 7 (#314): what fits one way is sure, and what fits two ways is handed on with both. Each test draws a small made-up
//! view at 2 points for one unit.
//! Provenance: original code.

mod common;

use common::{Pad, doubts, plate};
use pdf2sc_sheet::{Claim, Margin, Shows, Sort};
use pdf2sc_ties::{Doubt, Pen, STEPS, Solved, solve};

#[test]
fn each_size_of_a_plate_is_sure_and_its_scale_is_found() {
    let (pad, numbers) = plate();
    let solved = solve(&pad.sheet, STEPS).unwrap();
    assert_eq!(solved.ties.len(), 4);
    for n in numbers {
        let tie = &solved.ties[n];
        assert!(tie.is_sure(), "{n}: {:?}", doubts(tie));
        assert_eq!((tie.value().stands, tie.value().fits), (true, Some(true)));
    }
    // The row of two and the size over both lie between the right tips.
    let place = |n: usize| &solved.places[solved.ties[n].value().span.unwrap()];
    assert_eq!(place(numbers[1]).tips.map(|t| t[0]), [150.0, 220.0]);
    assert_eq!(place(numbers[2]).tips.map(|t| t[0]), [100.0, 220.0]);
    // One unit of the numbers is 2 points, so one point is half a unit.
    let scale = &solved.scales[0];
    assert!(scale.is_sure() && (scale.value().unwrap() - 0.5).abs() < 1e-3);
    assert!(solved.bare.is_empty() && solved.proven);
}

#[test]
fn a_number_between_two_lines_takes_the_one_that_it_fits() {
    // Two dimension lines close under each other. The number of each stands nearer to the other line than to its own, as
    // on a crowded sheet: one by one, each would take the wrong line.
    let mut pad = Pad::new();
    pad.view([100.0, 100.0, 300.0, 180.0], &[]);
    for (from, to, y) in [(100.0, 200.0, 200.0), (100.0, 300.0, 214.0)] {
        pad.line([from, 182.0], [from, y + 4.0], pdf2sc_ties::Pen::Thin);
        pad.line([to, 182.0], [to, y + 4.0], pdf2sc_ties::Pen::Thin);
        pad.line([from, y], [to, y], pdf2sc_ties::Pen::Thin);
        pad.arrow([from, y], [-1.0, 0.0]);
        pad.arrow([to, y], [1.0, 0.0]);
    }
    let long = pad.just_number([150.0, 205.0], "100", 100.0);
    let short = pad.just_number([170.0, 209.0], "50", 50.0);
    let high = pad.size(1, [100.0, 180.0], 100.0, 80.0, "40", 40.0);
    let solved = solve(&pad.sheet, STEPS).unwrap();
    let far = |n: usize| {
        let p = &solved.places[solved.ties[n].value().span.unwrap()];
        (p.tips[1][0] - p.tips[0][0]).abs()
    };
    assert_eq!((far(short), far(long)), (100.0, 200.0));
    for n in [long, short, high] {
        assert!(
            solved.ties[n].is_sure(),
            "{n}: {:?}",
            doubts(&solved.ties[n])
        );
        assert_eq!(
            solved.ties[n].margin(),
            if n == high {
                Margin::Only
            } else {
                Margin::Clear
            }
        );
    }
}

#[test]
fn a_number_that_fits_two_places_is_handed_on_with_both() {
    // Two lines of the same length under each other, and one number between them.
    let mut pad = Pad::new();
    pad.view([100.0, 100.0, 220.0, 180.0], &[]);
    for y in [200.0, 214.0] {
        pad.line([100.0, 182.0], [100.0, y + 4.0], pdf2sc_ties::Pen::Thin);
        pad.line([220.0, 182.0], [220.0, y + 4.0], pdf2sc_ties::Pen::Thin);
        pad.line([100.0, y], [220.0, y], pdf2sc_ties::Pen::Thin);
        pad.arrow([100.0, y], [-1.0, 0.0]);
        pad.arrow([220.0, y], [1.0, 0.0]);
    }
    let between = pad.just_number([160.0, 207.0], "60", 60.0);
    pad.size(1, [100.0, 180.0], 100.0, 80.0, "40", 40.0);
    let solved = solve(&pad.sheet, STEPS).unwrap();
    let tie = &solved.ties[between];
    assert_eq!(tie.margin(), Margin::Narrow);
    assert!(doubts(tie).contains(&"as-good") && !tie.is_sure());
    let (first, second) = (tie.value().span.unwrap(), tie.others()[0].span.unwrap());
    assert_ne!(
        solved.places[first].tips[0][1],
        solved.places[second].tips[0][1]
    );
}

#[test]
fn two_numbers_that_say_the_same_may_change_places() {
    // A row of two equal steps: whichever 30 stands at whichever step, the part is the same.
    let mut pad = Pad::new();
    pad.view([100.0, 100.0, 220.0, 180.0], &[]);
    let a = pad.size(0, [100.0, 160.0], 180.0, 200.0, "30", 30.0);
    let b = pad.size(0, [160.0, 220.0], 180.0, 200.0, "30", 30.0);
    let solved = solve(&pad.sheet, STEPS).unwrap();
    assert!(solved.ties[a].is_sure() && solved.ties[b].is_sure());
}

#[test]
fn a_counterbore_note_gives_each_round_its_number_and_the_depth_its_round() {
    let mut pad = Pad::new();
    pad.view([100.0, 100.0, 300.0, 240.0], &[]);
    pad.ring([200.0, 170.0], 10.0, pdf2sc_ties::Pen::Thick);
    pad.ring([200.0, 170.0], 18.0, pdf2sc_ties::Pen::Thick);
    // The arrow ends at the wide round, on the way to the middle.
    let tip = [200.0 + 18.0 * 0.6, 170.0 - 18.0 * 0.8];
    let rows: [&[(&str, Sort, Option<f64>)]; 2] = [
        &[("Ø10 THRU", Sort::Diameter, Some(10.0))],
        &[
            ("⌴ Ø18", Sort::Diameter, Some(18.0)),
            ("↧ 6", Sort::Depth, Some(6.0)),
        ],
    ];
    let note = pad.leader(tip, [245.0, 80.0], &rows);
    pad.size(0, [100.0, 300.0], 240.0, 262.0, "100", 100.0);
    pad.size(1, [100.0, 240.0], 100.0, 80.0, "70", 70.0);
    let solved = solve(&pad.sheet, STEPS).unwrap();
    let radius = |n: usize| match solved.places[solved.ties[n].value().span.unwrap()]
        .span
        .shows
    {
        pdf2sc_sheet::Shows::Round { radius, .. } => radius,
        _ => 0.0,
    };
    assert_eq!(
        [radius(note[0]), radius(note[1]), radius(note[2])],
        [10.0, 18.0, 18.0]
    );
    for n in &note {
        assert!(
            solved.ties[*n].is_sure(),
            "{n}: {:?}",
            doubts(&solved.ties[*n])
        );
    }
    // The depth is not drawn in this view: it stands there, and nothing checks its number.
    assert_eq!(solved.ties[note[2]].value().fits, None);
}

#[test]
fn a_number_far_from_every_line_has_no_place_and_says_so() {
    let (mut pad, _) = plate();
    let alone = pad.just_number([400.0, 400.0], "12", 12.0);
    let solved = solve(&pad.sheet, STEPS).unwrap();
    assert_eq!(solved.ties[alone].value().span, None);
    assert_eq!(doubts(&solved.ties[alone]), ["no-place"]);
}

/// The middle of the round that a tie is at.
fn hole(solved: &Solved<Doubt>, span: Option<usize>) -> Option<[f64; 2]> {
    match solved.places[span?].span.shows {
        Shows::Round { middle, .. } => Some(middle),
        _ => None,
    }
}

#[test]
fn a_thread_under_the_note_of_another_hole_is_not_sure_to_be_of_that_hole() {
    // Two notes with one left edge, so close that they look like one. Each has a leader of its own to a hole of its own.
    let mut pad = Pad::new();
    pad.view([100.0, 100.0, 300.0, 240.0], &[]);
    let holes = [[160.0, 170.0], [240.0, 170.0]];
    for (middle, r) in holes.iter().zip([10.0, 5.0]) {
        pad.ring(*middle, r, Pen::Thick);
    }
    let above: [&[(&str, Sort, Option<f64>)]; 1] = [&[("Ø10 THRU", Sort::Diameter, Some(10.0))]];
    let below: [&[(&str, Sort, Option<f64>)]; 1] = [&[
        ("M6", Sort::Thread, None),
        ("↧ 12", Sort::Depth, Some(12.0)),
    ]];
    let first = pad.leader([166.0, 162.0], [320.0, 60.0], &above);
    let second = pad.leader([243.0, 166.0], [320.0, 74.0], &below);
    pad.size(0, [100.0, 300.0], 240.0, 262.0, "100", 100.0);
    pad.size(1, [100.0, 240.0], 100.0, 80.0, "70", 70.0);
    let solved = solve(&pad.sheet, STEPS).unwrap();
    let at = |n: usize| hole(&solved, solved.ties[n].value().span);
    assert_eq!(at(first[0]), Some(holes[0]));
    // The thread and the depth behind it stand at the leader of the second hole. That is taken, and both are handed on.
    for n in second {
        let tie = &solved.ties[n];
        assert_eq!(at(n), Some(holes[1]), "{n}: {:?}", doubts(tie));
        assert_eq!(hole(&solved, tie.others()[0].span), Some(holes[0]));
        assert!(!tie.is_sure() && doubts(tie).contains(&"as-good"));
    }
}

#[test]
fn an_angle_at_the_line_of_a_length_is_asked() {
    let (mut pad, numbers) = plate();
    // The words at the line of the height are an angle, alone and beside a length.
    let mut angle = pad.sheet.numbers[numbers[3]].value().clone();
    angle.reading.sort = Sort::Angle;
    pad.sheet.numbers[numbers[3]] = Claim::only(angle);
    let beside = pad.number([206.0, 200.0], 0.0, Sort::Angle, Some(30.0), "30°");
    let solved = solve(&pad.sheet, STEPS).unwrap();
    for n in [numbers[3], beside] {
        assert_eq!(solved.ties[n].value().span, None);
        assert_eq!(doubts(&solved.ties[n]), ["no-place"]);
    }
}

/// Two equal holes with a note for each, `Ø10` with a depth. Both leaders end between the notes, so each note can stand at
/// either. Gives whether both diameters are sure.
fn two_notes(depths: [f64; 2], limits: [Option<[f64; 2]>; 2]) -> bool {
    let mut pad = Pad::new();
    pad.view([100.0, 100.0, 300.0, 240.0], &[]);
    let mut diameters = Vec::new();
    for i in 0..2 {
        let (x, down) = (160.0 + 80.0 * i as f64, i as f64);
        pad.ring([x, 170.0], 10.0, Pen::Thick);
        pad.leader([x + 6.0, 162.0], [320.0, 60.0 + 10.0 * down], &[]);
        let y = 56.0 + 18.0 * down;
        let n = pad.number([341.0, y], 0.0, Sort::Diameter, Some(10.0), "Ø10");
        let words = format!("↧{}", depths[i]);
        pad.number([358.0, y], 0.0, Sort::Depth, Some(depths[i]), &words);
        let mut number = pad.sheet.numbers[n].value().clone();
        number.reading.limits = limits[i];
        pad.sheet.numbers[n] = Claim::only(number);
        diameters.push(n);
    }
    pad.size(0, [100.0, 300.0], 240.0, 262.0, "100", 100.0);
    pad.size(1, [100.0, 240.0], 100.0, 80.0, "70", 70.0);
    let solved = solve(&pad.sheet, STEPS).unwrap();
    diameters.iter().all(|n| solved.ties[*n].is_sure())
}

#[test]
fn two_numbers_with_other_depths_or_limits_do_not_say_the_same() {
    let fine = Some([0.015, 0.0]);
    // The very same notes may change places, and nothing changes.
    assert!(two_notes([5.0, 5.0], [fine, fine]));
    assert!(!two_notes([5.0, 8.0], [None, None]));
    assert!(!two_notes([5.0, 5.0], [fine, None]));
}

#[test]
fn the_other_place_is_the_one_of_the_second_best_reading() {
    // 50 stands between three lines, 100, 130 and 200 points long; 40 between two, 80 and 160 long. At 2 points for one unit
    // the short lines fit, at 4 the long ones. So the other place of 50 is the long line, and not the one of 130.
    let mut pad = Pad::new();
    pad.view([100.0, 100.0, 500.0, 195.0], &[]);
    for (from, long, y) in [
        (100.0, 100.0, 200.0),
        (100.0, 130.0, 212.0),
        (100.0, 200.0, 218.0),
        (330.0, 80.0, 200.0),
        (330.0, 160.0, 212.0),
    ] {
        pad.line([from, y], [from + long, y], Pen::Thin);
        pad.arrow([from, y], [-1.0, 0.0]);
        pad.arrow([from + long, y], [1.0, 0.0]);
    }
    let fifty = pad.just_number([150.0, 206.0], "50", 50.0);
    pad.just_number([370.0, 206.0], "40", 40.0);
    let solved = solve(&pad.sheet, STEPS).unwrap();
    let tie = &solved.ties[fifty];
    let long = |span: Option<usize>| {
        let [a, b] = solved.places[span.unwrap()].tips;
        (b[0] - a[0]).abs()
    };
    assert!(doubts(tie).contains(&"other-scale"), "{:?}", doubts(tie));
    assert_eq!(
        (long(tie.value().span), long(tie.others()[0].span)),
        (100.0, 200.0)
    );
}
