//! A round that is cut into the lip of a slot, seen from above; lines that a file draws twice; and a round at an edge that the
//! person says is in the middle (#201). All drawings are made up. The look at the built part: importer/src/bite_tests.rs.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, clamp, down, round};
use common::{asked, built, told};
use pdf2sc_plugin::answers::{centered, missing};
use pdf2sc_plugin::build::bites::{AS_THE_EDGE, NO_FLOOR, OTHER_DEPTH};
use pdf2sc_plugin::build::plan::plan;
use pdf2sc_plugin::file::read;

/// The place of a point of the front view of `clamp`, in mm from its upper left corner.
fn front(x: f64, y: f64) -> [f64; 2] {
    [100.0 + 3.0 * x, 400.0 + 3.0 * y]
}

fn line(a: [f64; 2], b: [f64; 2]) -> [f64; 4] {
    [a[0], a[1], b[0], b[1]]
}

#[test]
fn a_round_in_a_lip_goes_as_deep_as_the_lip() {
    let file = clamp(12.0, true).file();
    built(&file, "round cut 1 in the view from above: ");
    built(&file, AS_THE_EDGE);
    // Through a wider one the wall of the slot is seen, which lies behind the lip.
    built(&clamp(18.0, true).file(), AS_THE_EDGE);
}

#[test]
fn a_lip_with_a_step_on_it_does_not_say_how_deep_the_round_is() {
    // The left end of the part is 4 mm higher than the lip, and the step lies in the reach of the round.
    let mut d = clamp(12.0, true);
    let top = line(front(0.0, 0.0), front(40.0, 0.0));
    let at = d.solid.iter().position(|l| *l == top).unwrap();
    d.solid[at] = line(front(0.0, 0.0), front(32.0, 0.0));
    d.solid.extend([
        line(front(32.0, 0.0), front(32.0, 4.0)),
        line(front(32.0, 4.0), front(40.0, 4.0)),
    ]);
    let lip = line(front(40.0, 0.0), front(40.0, 10.0));
    let at = d.solid.iter().position(|l| *l == lip).unwrap();
    d.solid[at] = line(front(40.0, 4.0), front(40.0, 10.0));
    d.sizes.extend([
        down(4.0, front(0.0, 0.0)[1], front(0.0, 4.0)[1], 440.0),
        across(32.0, 100.0, 196.0, 380.0),
    ]);
    asked(&d.file(), NO_FLOOR);
}

#[test]
fn a_round_whose_other_half_would_cut_something_else_is_a_question() {
    // A post stands 6 mm beside the lip, as high as it, and the other half of the round would go into it.
    let mut d = clamp(12.0, true);
    let floor = line(front(25.0, 38.0), front(100.0, 38.0));
    let at = d.solid.iter().position(|l| *l == floor).unwrap();
    d.solid[at] = line(front(25.0, 38.0), front(46.0, 38.0));
    let post = [
        [46.0, 38.0],
        [46.0, 0.0],
        [60.0, 0.0],
        [60.0, 38.0],
        [100.0, 38.0],
    ];
    let post = post.map(|[x, y]| front(x, y));
    d.solid.extend(post.windows(2).map(|w| line(w[0], w[1])));
    d.solid.extend([46.0, 60.0].map(|x| {
        let [x, _] = front(x, 0.0);
        [x, 100.0, x, 280.0]
    }));
    d.sizes.extend([
        across(46.0, 100.0, 238.0, 380.0),
        across(60.0, 100.0, 280.0, 370.0),
    ]);
    asked(&d.file(), NO_FLOOR);
}

#[test]
fn a_line_that_is_drawn_twice_is_one_line() {
    let once = clamp(12.0, true);
    let mut twice = once.clone();
    let back = |l: &[f64; 4]| [l[2], l[3], l[0], l[1]];
    twice.solid.extend(once.solid.iter().map(back));
    twice.arcs.extend(once.arcs.iter().copied());
    assert_eq!(told(&twice.file()), told(&once.file()));
    // A second round that lies elsewhere is no second painting: which of the two has the size stays a question.
    let mut two = once.clone();
    two.solid.extend(box_of(320.0, 130.0, 380.0, 250.0));
    let c = [350.0, 190.0];
    two.arcs
        .extend([12.0, 12.0].map(|r| [c[0], c[1], r, 0.0, std::f64::consts::TAU]));
    two.sizes
        .push(round("diameter", 8.0, c, 12.0, [0.3, 2.4, 4.5]));
    assert!(told(&two.file()).starts_with("The part cannot be built"));
}

#[test]
fn a_round_at_an_edge_can_be_meant_in_the_middle() {
    // Nothing says how far from the front the round is. From left to right its middle is at the edge, which has its size.
    let file = clamp(12.0, false).file();
    asked(&file, "a place without a size");
    let mut file = read(file.to_string().as_bytes()).ok().unwrap();
    let lacks = missing(&mut file).unwrap();
    let last = file.dimensions.len() - 1;
    assert_eq!(
        (lacks.thickness, lacks.middle.as_slice()),
        (false, &[last][..])
    );
    centered(&mut file, &lacks.middle);
    let plan = plan(&file).ok().unwrap();
    let way = "its middle is that of the view from above, up and down";
    assert!(
        plan.assumed.iter().any(|t| t.ends_with(way)),
        "{:?}",
        plan.assumed
    );
}

#[test]
fn a_round_that_is_not_drawn_in_the_middle_is_not_put_there() {
    let mut d: Drawing = clamp(12.0, false);
    // 2 mm nearer to the front, with the edge and the marks of its size.
    for l in &mut d.solid {
        if l[0] == 220.0 && l[2] == 220.0 && l[1] < 300.0 {
            let end = usize::from(l[1] == 100.0) * 2 + 1;
            l[end] += 6.0;
        }
    }
    d.arcs[0][1] += 6.0;
    let last = d.sizes.len() - 1;
    d.sizes[last].points.iter_mut().for_each(|p| p[1] += 6.0);
    let file = d.file();
    let mut open = read(file.to_string().as_bytes()).ok().unwrap();
    assert_eq!(
        missing(&mut open).unwrap_err().rule,
        "a place without a size"
    );
    d.sizes[last].words = Some("CENTERED");
    asked(&d.file(), "the drawing does not show about which middle");
}

/// A plate of 100 x 60 x 10 mm, 3 points for a mm, with a window of 40 x 20 and a round of R8 cut into the lower side of the window.
/// The view from the right has the walls as hidden lines.
fn window() -> Drawing {
    let (x, y) = (100.0, 150.0);
    let mut d = Drawing::new();
    d.solid.extend(box_of(x, y, x + 300.0, y + 180.0));
    d.solid.extend(box_of(500.0, y, 530.0, y + 180.0));
    let (left, right, up, low) = (x + 90.0, x + 210.0, y + 60.0, y + 120.0);
    let (middle, r) = ([x + 150.0, low], 24.0);
    d.solid.extend([
        [left, up, right, up],
        [left, up, left, low],
        [right, up, right, low],
        [left, low, middle[0] - r, low],
        [middle[0] + r, low, right, low],
    ]);
    d.arcs.push([middle[0], low, r, 0.0, std::f64::consts::PI]);
    d.dashed
        .extend([up, low, low + r].map(|at| [500.0, at, 530.0, at]));
    d.sizes.extend([
        across(100.0, x, x + 300.0, 360.0),
        down(60.0, y, y + 180.0, 60.0),
        across(30.0, x, left, 130.0),
        across(40.0, left, right, 130.0),
        across(50.0, x, middle[0], 120.0),
        down(20.0, y, up, 80.0),
        down(20.0, up, low, 80.0),
        across(10.0, 500.0, 530.0, 360.0),
        round("radius", 8.0, middle, r, [0.6, 1.5, 2.4]),
    ]);
    d
}

#[test]
fn a_round_in_the_side_of_a_window_belongs_to_the_window() {
    built(&window().file(), "slot 1 in the front view, through");
    // With one view the person has said how thick it is, and that it is one flat plate.
    let mut one = window();
    one.solid.retain(|l| l[0] < 450.0);
    one.dashed.clear();
    one.sizes.remove(one.sizes.len() - 2);
    let mut file = one.file();
    let n = common::size(&mut file, "length", 10.0, &[], None);
    common::set(
        &mut file["dimensions"][n],
        serde_json::json!({"name": "thickness"}),
    );
    let mut file = read(file.to_string().as_bytes()).ok().unwrap();
    file.plate = Some([250.0, 240.0]);
    let plan = plan(&file).map_err(|why| why.rule).unwrap();
    let slot = |t: &String| t.starts_with("slot 1 in ") && t.ends_with(", through");
    assert!(plan.will.iter().any(slot), "{:?}", plan.will);
}

#[test]
fn a_depth_elsewhere_on_the_sheet_can_be_that_of_the_round() {
    let with = |d: &Drawing, text: &str| {
        let mut file = read(d.file().to_string().as_bytes()).ok().unwrap();
        file.texts.push(text.into());
        plan(&file).map(|_| ()).map_err(|why| (why.rule, why.about))
    };
    let d = clamp(12.0, true);
    let last = d.sizes.len() - 1;
    assert_eq!(with(&d, "BREAK ALL EDGES 0.5"), Ok(()));
    let about = format!("{{{last}}}; on the drawing stands \"8 DEEP\"");
    assert_eq!(with(&d, "8 DEEP"), Err((OTHER_DEPTH.into(), about)));
    let mut noted = d.clone();
    noted.notes.push(("8 DEEP", "other", [450.0, 60.0]));
    asked(&noted.file(), OTHER_DEPTH);
    // A counterbore is no plain round.
    let mut bored = d.clone();
    bored.sizes[last].words = Some("C'BORE");
    assert!(told(&bored.file()).starts_with("The part cannot be built"));
}
