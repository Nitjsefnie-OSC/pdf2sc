//! Several parts on one sheet (#102), and a picture of the part beside its views (#103): the person chooses the views of one
//! part, a picture is left out by itself, and what is left out is named. All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down};
use common::{set, size};
use pdf2sc_plugin::file::read;
use pdf2sc_plugin::kept::Kept;
use pdf2sc_plugin::part;
use pdf2sc_plugin::table;
use serde_json::{Value, json};

fn told_for(file: &Value, views: &[usize]) -> String {
    let mut read = read(file.to_string().as_bytes()).ok().unwrap();
    read.picked = views.to_vec();
    let mut kept = Kept::new(read, None);
    table::start(&mut kept, &[]);
    let rows = table::rows(&kept, &[]);
    part::lines(&kept, &rows).join("\n")
}

const X: f64 = 100.0;
const Y: f64 = 150.0;

/// An angle bar of 80 x 40 x 10 mm in two views, 3 points for a mm.
fn bar() -> Drawing {
    let corner = |x: f64, y: f64| {
        [
            [x, y, x + 30.0, y],
            [x + 30.0, y, x + 30.0, y + 90.0],
            [x + 30.0, y + 90.0, x + 240.0, y + 90.0],
            [x + 240.0, y + 90.0, x + 240.0, y + 120.0],
            [x + 240.0, y + 120.0, x, y + 120.0],
            [x, y + 120.0, x, y],
        ]
    };
    let mut d = Drawing::new();
    d.solid.extend(corner(X, Y));
    d.solid.extend(box_of(440.0, Y, 500.0, Y + 120.0));
    d.solid.push([440.0, Y + 90.0, 500.0, Y + 90.0]);
    d.sizes.extend([
        across(80.0, X, X + 240.0, 300.0),
        down(40.0, Y, Y + 120.0, 60.0),
        across(10.0, X, X + 30.0, 130.0),
        down(10.0, Y + 90.0, Y + 120.0, 370.0),
        across(20.0, 440.0, 500.0, 300.0),
    ]);
    d
}

/// The same, and below it a pin of 6 x 40 mm, from its side and from its end.
fn with_pin() -> Value {
    let mut d = bar();
    d.solid.extend(box_of(200.0, 400.0, 320.0, 418.0));
    d.arcs.push([449.0, 409.0, 9.0, 0.0, std::f64::consts::TAU]);
    d.sizes.push(across(40.0, 200.0, 320.0, 450.0));
    let mut file = d.file();
    let round = [[458.0, 409.0], [449.0, 418.0], [440.0, 409.0]];
    size(&mut file, "diameter", 6.0, &round, None);
    file
}

#[test]
fn one_part_alone_needs_no_choice() {
    let text = told_for(&bar().file(), &[]);
    assert!(text.starts_with("Will be built: "), "{text}");
}

#[test]
fn several_parts_are_numbered_and_the_person_is_asked() {
    let text = told_for(&with_pin(), &[]);
    assert!(text.starts_with("The part cannot be built: "), "{text}");
    for words in [
        "view 1 in the upper left, about 80 mm wide and about 40 mm high",
        "view 2 at the left, about 40 mm wide",
        "views 1 and 3 line up",
        "views 2 and 4 line up",
        "Which views",
    ] {
        assert!(text.contains(words), "{words}: {text}");
    }
}

#[test]
fn the_chosen_part_is_built_and_the_other_one_is_named() {
    let text = told_for(&with_pin(), &[1, 3]);
    assert!(
        text.starts_with("Will be built: a stepped block of"),
        "{text}"
    );
    assert!(
        text.contains("view 2 at the left, about 40 mm wide"),
        "{text}"
    );
    assert!(text.contains("with 2 of the sizes"), "{text}");
    let text = told_for(&with_pin(), &[2, 4]);
    assert!(text.starts_with("Will be built: a turned part"), "{text}");
    assert!(text.contains("with 5 of the sizes"), "{text}");
}

#[test]
fn what_stops_the_other_part_does_not_stop_this_one() {
    // A size of the pin that nobody has confirmed, and an angle at it.
    let mut file = with_pin();
    let n = file["dimensions"].as_array().unwrap().len();
    set(&mut file["dimensions"][n - 1], json!({"confirmed": false}));
    let corner = [[200.0, 418.0], [240.0, 418.0], [230.0, 440.0]];
    let angle = size(&mut file, "angle", 30.0, &corner, None);
    set(&mut file["dimensions"][angle], json!({"unit": "degree"}));
    assert!(told_for(&file, &[1, 3]).starts_with("Will be built: "));
    assert!(told_for(&file, &[2, 4]).starts_with("The part cannot be built: "));
}

#[test]
fn a_size_without_a_place_is_not_taken_when_a_part_is_chosen() {
    // Nobody can say which of the parts it is for.
    let mut file = with_pin();
    size(&mut file, "diameter", 6.0, &[], None);
    let text = told_for(&file, &[2, 4]);
    assert!(text.contains("have no place on the drawing"), "{text}");
}

#[test]
fn a_view_that_is_not_there_is_a_question() {
    let text = told_for(&with_pin(), &[1, 7]);
    assert!(
        text.contains("a view that is not on the sheet (view 7"),
        "{text}"
    );
}

/// A block seen at an angle.
fn picture(x: f64, y: f64) -> Vec<[f64; 4]> {
    let p = [
        [0.0, 15.0],
        [90.0, 45.0],
        [90.0, 95.0],
        [0.0, 65.0],
        [30.0, 0.0],
        [120.0, 30.0],
        [120.0, 80.0],
    ];
    let edges = [
        (0, 1),
        (1, 2),
        (2, 3),
        (3, 0),
        (0, 4),
        (4, 5),
        (5, 1),
        (5, 6),
        (6, 2),
    ];
    let line = |(a, b): (usize, usize)| [x + p[a][0], y + p[a][1], x + p[b][0], y + p[b][1]];
    edges.map(line).to_vec()
}

#[test]
fn a_picture_of_the_part_is_left_out_and_named() {
    let mut d = bar();
    d.solid.extend(picture(600.0, 400.0));
    let text = told_for(&d.file(), &[]);
    assert!(text.starts_with("Will be built: "), "{text}");
    assert!(
        text.contains("a picture of the part, seen aslant"),
        "{text}"
    );
    // A steel beside it is no size, though `C45` can be a chamfer too.
    d.notes.push(("C45", "material", [580.0, 440.0]));
    let text = told_for(&d.file(), &[]);
    assert!(text.starts_with("Will be built: "), "{text}");
}

#[test]
fn what_may_be_a_view_is_no_picture() {
    // A size belongs to it.
    let mut d = bar();
    d.solid.extend(picture(600.0, 400.0));
    d.sizes.push(down(16.0, 415.0, 465.0, 580.0));
    assert!(told_for(&d.file(), &[]).starts_with("The part cannot be built: "));
    // A view from aslant has its corners square, and a bar with six sides has two edges for each direction.
    let square = [
        [600.0, 400.0],
        [640.0, 440.0],
        [600.0, 480.0],
        [560.0, 440.0],
    ];
    let six = [
        [600.0, 400.0],
        [640.0, 423.0],
        [640.0, 469.0],
        [600.0, 492.0],
        [560.0, 469.0],
        [560.0, 423.0],
    ];
    for shape in [&square[..], &six[..]] {
        let mut d = bar();
        let next = |i: usize| shape[(i + 1) % shape.len()];
        let line = |(i, p): (usize, &[f64; 2])| [p[0], p[1], next(i)[0], next(i)[1]];
        d.solid.extend(shape.iter().enumerate().map(line));
        let text = told_for(&d.file(), &[]);
        assert!(text.starts_with("The part cannot be built: "), "{text}");
        // The person can still say it.
        assert!(told_for(&d.file(), &[1, 2]).starts_with("Will be built: "));
    }
}

/// A closed way through these places.
fn around(points: &[[f64; 2]]) -> Vec<[f64; 4]> {
    common::lines_of(points)
}

/// A regular one with six corners about (700, 500).
fn six(r: f64) -> Vec<[f64; 2]> {
    let at = |n: usize| (30.0 + 60.0 * n as f64).to_radians();
    (0..6)
        .map(|n| [700.0 + r * at(n).cos(), 500.0 + r * at(n).sin()])
        .collect()
}

#[test]
fn the_end_of_a_bar_with_six_sides_is_no_picture() {
    let (out, inner) = (six(40.0), six(20.0));
    let to = |from: &[[f64; 2]], to: &[[f64; 2]]| -> Vec<[f64; 4]> {
        let line = |(p, q): (&[f64; 2], &[f64; 2])| [p[0], p[1], q[0], q[1]];
        from.iter().zip(to).map(line).collect()
    };
    let socket = [around(&out), around(&inner)].concat();
    // The inner one is the end of a chamfer, and a point in the middle.
    let chamfer = [socket.clone(), to(&out, &inner)].concat();
    let point = [around(&out), to(&out, &[[700.0, 500.0]; 6])].concat();
    let nut = [
        around(&out),
        around(&inner),
        around(&six(30.0)),
        around(&six(10.0)),
    ]
    .concat();
    for shape in [socket, chamfer, point, nut] {
        let mut d = bar();
        d.solid.extend(shape);
        let text = told_for(&d.file(), &[]);
        assert!(text.starts_with("The part cannot be built: "), "{text}");
        assert!(text.contains("on the sheet are 3: "), "{text}");
        let text = told_for(&d.file(), &[1, 2]);
        assert!(text.starts_with("Will be built: "), "{text}");
        assert!(text.contains("what you did not choose: view 3"), "{text}");
    }
}

#[test]
fn a_picture_of_a_block_with_a_step_is_one() {
    // The same step as in the views, seen from above, from the left and in front: across is (90, 30), back (30, -15), up (0, -50).
    let at = |x: f64, y: f64, z: f64| {
        [
            600.0 + 90.0 * x + 30.0 * z,
            400.0 + 30.0 * x - 15.0 * z - 50.0 * y,
        ]
    };
    let front = [
        [0.0, 0.0],
        [1.0, 0.0],
        [1.0, 0.4],
        [0.3, 0.4],
        [0.3, 1.0],
        [0.0, 1.0],
    ];
    let mut lines = around(&front.map(|[x, y]| at(x, y, 0.0)));
    let edge = |a: [f64; 3], b: [f64; 3]| {
        let (p, q) = (at(a[0], a[1], a[2]), at(b[0], b[1], b[2]));
        [p[0], p[1], q[0], q[1]]
    };
    lines.extend([
        edge([0.0, 1.0, 0.0], [0.0, 1.0, 1.0]),
        edge([0.3, 1.0, 0.0], [0.3, 1.0, 1.0]),
        edge([0.0, 1.0, 1.0], [0.3, 1.0, 1.0]),
        edge([0.3, 0.4, 0.0], [0.3, 0.4, 1.0]),
        edge([0.3, 0.4, 1.0], [0.3, 1.0, 1.0]),
        edge([0.3, 0.4, 1.0], [1.0, 0.4, 1.0]),
        edge([1.0, 0.4, 0.0], [1.0, 0.4, 1.0]),
        edge([1.0, 0.0, 0.0], [1.0, 0.0, 1.0]),
        edge([1.0, 0.0, 1.0], [1.0, 0.4, 1.0]),
    ]);
    let mut d = bar();
    d.solid.extend(lines);
    let text = told_for(&d.file(), &[]);
    assert!(text.starts_with("Will be built: "), "{text}");
    assert!(
        text.contains("a picture of the part, seen aslant"),
        "{text}"
    );
}

#[test]
fn views_of_two_parts_that_line_up_are_named_in_pairs() {
    // Two bars of one width and one thickness, one below the other: each view lines up with two others.
    let mut d = bar();
    let below = bar();
    let lower = |l: &[f64; 4]| [l[0], l[1] + 200.0, l[2], l[3] + 200.0];
    d.solid.extend(below.solid.iter().map(lower));
    for mut s in below.sizes {
        s.points.iter_mut().for_each(|p| p[1] += 200.0);
        d.sizes.push(s);
    }
    let file = d.file();
    let pairs = "views 1, 2, 3 and 4 are not those of one part, though these line up: 1 and 2, 1 and 3, 2 and 4, 3 and 4 (views of two parts can line up too)";
    for views in [&[][..], &[1, 2, 3, 4]] {
        let text = told_for(&file, views);
        assert!(text.starts_with("The part cannot be built: "), "{text}");
        assert!(text.contains(pairs), "{text}");
    }
    for views in [[1, 3], [2, 4]] {
        let text = told_for(&file, &views);
        assert!(text.starts_with("Will be built: "), "{text}");
        assert!(text.contains("with 5 of the sizes"), "{text}");
    }
}

#[test]
fn the_lines_of_a_size_that_was_not_chosen_belong_to_a_size() {
    // The dimension line of the length of the pin, and its two extension lines.
    let mut file = with_pin();
    let lines = [
        [200.0, 450.0, 320.0, 450.0],
        [200.0, 421.0, 200.0, 456.0],
        [320.0, 421.0, 320.0, 456.0],
    ];
    common::draw(&mut file, 0.5, "none", &lines, &[]);
    for views in [[1, 3], [2, 4]] {
        let text = told_for(&file, &views);
        assert!(text.starts_with("Will be built: "), "{text}");
        assert!(!text.contains("belong to no size"), "{text}");
    }
    // A line that is at no size is still counted.
    common::draw(&mut file, 0.5, "none", &[[700.0, 500.0, 760.0, 530.0]], &[]);
    let text = told_for(&file, &[1, 3]);
    assert!(
        text.contains("1 line in other kinds of lines beside the views"),
        "{text}"
    );
}

#[test]
fn a_view_in_another_width_beside_the_chosen_part_is_still_a_question() {
    // An end view of the bar, thinner than the other lines, with an edge from its corner to its side (#78).
    let mut file = with_pin();
    let end = [
        [600.0, 150.0],
        [630.0, 150.0],
        [630.0, 240.0],
        [660.0, 240.0],
        [660.0, 270.0],
        [600.0, 270.0],
    ];
    let mut lines = around(&end);
    lines.push([630.0, 240.0, 600.0, 240.0]);
    common::draw(&mut file, 0.7, "none", &lines, &[]);
    let text = told_for(&file, &[1, 3]);
    assert!(text.contains("a view in another kind of line"), "{text}");
    // It is no matter of the pin, and it is named there.
    let text = told_for(&file, &[2, 4]);
    assert!(text.starts_with("Will be built: "), "{text}");
    assert!(
        text.contains("1 closed shape in another kind of line"),
        "{text}"
    );
}
