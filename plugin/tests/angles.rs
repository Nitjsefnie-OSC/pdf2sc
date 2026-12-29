//! An angle that only repeats what the lengths say does not stop the part, and one that says something else does (#148).
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, P, Said, across, down, pin, round};
use common::{asked, built, set, size};
use pdf2sc_plugin::answers::{Missing, missing, thick};
use pdf2sc_plugin::assume::{assume, is_measured};
use pdf2sc_plugin::build::plan::{Plan, plan};
use pdf2sc_plugin::file::{File, read};
use serde_json::{Value, json};

fn opened(file: &Value) -> File {
    read(file.to_string().as_bytes()).ok().unwrap()
}

fn angle(value: f64, corner: P, to: [P; 2]) -> Said {
    let mut one = across(value, 0.0, 0.0, 0.0);
    (one.kind, one.points) = ("angle", vec![corner, to[0], to[1]]);
    one
}

/// A plate of 100 x 60, 4 points for a mm, whose upper right corner is cut off by 20 x 15, with a hole of 10. The angle stands
/// between the upper edge, gone on, and the slope: 36.87 degrees.
fn bevel(value: f64) -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend([
        [100.0, 100.0, 420.0, 100.0],
        [420.0, 100.0, 500.0, 160.0],
        [500.0, 160.0, 500.0, 340.0],
        [500.0, 340.0, 100.0, 340.0],
        [100.0, 340.0, 100.0, 100.0],
    ]);
    let hole = [180.0, 260.0];
    d.arcs
        .push([hole[0], hole[1], 20.0, 0.0, std::f64::consts::TAU]);
    d.chain.push([154.0, 260.0, 206.0, 260.0]);
    let corner = [420.0, 100.0];
    d.sizes.extend([
        across(100.0, 100.0, 500.0, 380.0),
        down(60.0, 100.0, 340.0, 60.0),
        across(20.0, 420.0, 500.0, 60.0),
        down(15.0, 100.0, 160.0, 540.0),
        round("diameter", 10.0, hole, 20.0, [0.3, 2.4, 4.5]).words("THRU"),
        across(20.0, 100.0, 180.0, 360.0),
        down(20.0, 260.0, 340.0, 80.0),
        angle(value, corner, [[470.0, 100.0], [460.0, 130.0]]),
    ]);
    // The edge gone on.
    d.thin.push([420.0, 100.0, 480.0, 100.0]);
    d
}

fn planned(sheet: &Value) -> Plan {
    let mut file = opened(sheet);
    thick(&mut file, 3.0);
    plan(&file).unwrap_or_else(|why| panic!("{why:?}"))
}

/// What the issue asks for: one view, a typed thickness, and a bevel with its angle.
#[test]
fn a_bevel_with_its_angle_builds() {
    let sheet = bevel(36.87).file();
    let mut file = opened(&sheet);
    let only = Missing {
        thickness: true,
        middle: Vec::new(),
    };
    assert_eq!(missing(&mut file).unwrap(), only);
    let plan = planned(&sheet);
    let told = "the angle {7} is not used: the lengths say the same";
    assert!(plan.not.iter().any(|t| t == told), "{:?}", plan.not);
    let is_parameter = plan.sizes.contains(&7);
    assert!(!is_parameter, "a change of it would change nothing");
    assert!(plan.over.is_empty(), "no edges: {:?}", plan.over);
}

/// The drawing rounds its numbers, and an angle can be meant the long way round.
#[test]
fn an_angle_may_be_rounded() {
    for value in [37.0, 36.9, 323.13] {
        planned(&bevel(value).file());
    }
}

/// Each angle goes by its own decimals: a second one, at another place of the sheet, has more of them.
#[test]
fn an_angle_goes_by_its_own_decimals() {
    // The lengths are so exact that they leave the angle no room of their own.
    let exact = |mut file: Value| {
        file["dimensions"][0]["text"] = json!("100.00");
        file
    };
    let sheet = |value: f64| {
        let mut d = bevel(value);
        d.sizes.push(angle(
            22.5,
            [300.0, 200.0],
            [[350.0, 200.0], [330.0, 212.4]],
        ));
        exact(d.file())
    };
    let told = "the angle {7} is not used: the lengths say the same";
    let whole = planned(&sheet(37.0));
    assert!(whole.not.iter().any(|t| t == told), "{:?}", whole.not);
    let refused = |sheet: &Value| {
        let mut file = opened(sheet);
        thick(&mut file, 3.0);
        plan(&file).err().unwrap().rule
    };
    assert_eq!(refused(&sheet(37.1)), "sizes that do not add up");
    // Minutes are as exact as they are written: 36.87 degrees are 36° 52'.
    let minutes = |text: &str, value: f64| {
        let mut file = exact(bevel(value).file());
        file["dimensions"][7]["text"] = json!(text);
        file
    };
    planned(&minutes("36° 52'", 36.0 + 52.0 / 60.0));
    let other = minutes("36° 40'", 36.0 + 40.0 / 60.0);
    assert_eq!(refused(&other), "sizes that do not add up");
}

/// One length of the bevel stands nowhere and is measured from the lines.
#[test]
fn an_angle_against_a_measured_length_is_a_question_too() {
    let sheet = |value: f64| {
        let mut d = bevel(value);
        d.sizes.remove(3);
        let mut file = opened(&d.file());
        file.unread = Some(Vec::new());
        thick(&mut file, 3.0);
        file
    };
    for value in [36.87, 37.0, 36.6] {
        let mut file = sheet(value);
        let taken = assume(&mut file, true).unwrap_or_else(|why| panic!("{why:?}"));
        assert_eq!(taken.len(), 1);
        assert!(is_measured(&file.dimensions[taken[0].size]));
        let plan = plan(&file).unwrap_or_else(|why| panic!("{why:?}"));
        let told = "the angle {6} is not used: the lengths say the same";
        assert!(plan.not.iter().any(|t| t == told), "{:?}", plan.not);
    }
    for value in [45.0, 35.0] {
        let why = assume(&mut sheet(value), true).err().unwrap();
        assert_eq!(why.rule, "sizes that do not add up");
        assert!(why.about.starts_with("{6} is "), "{}", why.about);
    }
}

/// Measured inside the part, between the upper edge itself and the slope: 143.13 degrees.
#[test]
fn an_angle_may_stand_on_the_inside_of_the_corner() {
    let sheet = |value: f64| {
        let mut d = bevel(36.87);
        let last = d.sizes.len() - 1;
        d.sizes[last] = angle(value, [420.0, 100.0], [[370.0, 100.0], [460.0, 130.0]]);
        d.file()
    };
    let told = "the angle {7} is not used: the lengths say the same";
    for value in [143.13, 143.0] {
        let plan = planned(&sheet(value));
        assert!(plan.not.iter().any(|t| t == told), "{:?}", plan.not);
    }
    let mut file = opened(&sheet(140.0));
    thick(&mut file, 3.0);
    let why = plan(&file).err().unwrap();
    assert_eq!(why.rule, "sizes that do not add up");
}

#[test]
fn an_angle_that_says_something_else_is_a_question() {
    for (value, off) in [(38.5, "1.63"), (53.13, "16.26"), (45.0, "8.13")] {
        let mut file = opened(&bevel(value).file());
        thick(&mut file, 3.0);
        let why = plan(&file).err().unwrap();
        assert_eq!(why.rule, "sizes that do not add up");
        let about = format!("{} is {off} degrees off from what the others say", "{7}");
        assert_eq!(why.about, about);
    }
}

/// No edge runs along one of its sides.
#[test]
fn an_angle_at_no_edge_is_named() {
    let mut d = bevel(36.87);
    let last = d.sizes.len() - 1;
    d.sizes[last] = angle(50.0, [300.0, 200.0], [[350.0, 200.0], [330.0, 240.0]]);
    let plan = planned(&d.file());
    let is = |t: &&String| t.starts_with("the angle {7} is not compared: ");
    assert_eq!(plan.not.iter().filter(is).count(), 1, "{:?}", plan.not);
}

#[test]
fn an_angle_that_nobody_has_confirmed_is_asked_for() {
    let mut sheet = bevel(36.87).file();
    sheet["dimensions"][7]["confirmed"] = json!(false);
    let mut file = opened(&sheet);
    thick(&mut file, 3.0);
    assert!(plan(&file).is_err_and(|why| why.rule.contains("nobody has confirmed")));
}

/// The end of a pin: its chamfer of 2 mm has 45 degrees, above the middle and below it.
#[test]
fn an_angle_on_a_turned_part_is_compared_too() {
    let sheet = |value: f64, up: f64| {
        let mut file = pin(Some("2 X 45°")).file();
        let at = |y: f64| 210.0 - up * y;
        let points = [[214.0, at(45.0)], [230.0, at(45.0)], [222.0, at(37.0)]];
        let n = size(&mut file, "angle", value, &points, None);
        set(&mut file["dimensions"][n], json!({"unit": "degree"}));
        file
    };
    for up in [1.0, -1.0] {
        let plan = plan(&opened(&sheet(45.0, up))).unwrap_or_else(|why| panic!("{why:?}"));
        let is = |t: &String| t.ends_with("the lengths say the same");
        assert!(plan.not.iter().any(is), "{:?}", plan.not);
        asked(&sheet(40.0, up), "do not add up");
    }
    built(&sheet(45.0, 1.0), "a turned part");
}
