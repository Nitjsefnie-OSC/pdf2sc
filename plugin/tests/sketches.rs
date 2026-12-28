//! The views of a drawing without a part, as sketches in true size (#201). The sheets are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down, one_view};
use common::{draw, set};
use pdf2sc_plugin::file::read;
use pdf2sc_plugin::sketches::{Sketches, title};
use serde_json::{Value, json};

fn sketches(file: &Value) -> Option<Sketches> {
    Sketches::new(&read(file.to_string().as_bytes()).ok().unwrap())
}

/// The name of each sketch, and how wide and high its lines are.
fn views(file: &Value) -> Vec<(String, [f64; 2])> {
    let all = sketches(file).unwrap().features(5);
    let one = |(i, f): (usize, &Value)| {
        assert_eq!(f["id"], json!(5 + i));
        let spots = f["sketch"]["points"].as_array().unwrap();
        let spot = |n: &Value| &spots[n.as_u64().unwrap() as usize]["pos"];
        let curves = f["sketch"]["curves"].as_array().unwrap().iter();
        let lines = curves.filter(|c| c["type"] == "line");
        let ends: Vec<&Value> = lines.flat_map(|l| [spot(&l["a"]), spot(&l["b"])]).collect();
        let long = [0, 1].map(|k| {
            let all = ends.iter().map(|p| p[k].as_f64().unwrap());
            all.clone().fold(f64::MIN, f64::max) - all.fold(f64::MAX, f64::min)
        });
        (f["name"].as_str().unwrap().to_string(), long)
    };
    all.iter().enumerate().map(one).collect()
}

fn is(view: &(String, [f64; 2]), sure: bool, size: [f64; 2]) {
    assert_eq!(!view.0.starts_with("check this: "), sure, "{view:?}");
    assert!(view.0.ends_with("(no part)"), "{view:?}");
    let same = (0..2).all(|k| (view.1[k] - size[k]).abs() < 1e-3);
    assert!(same, "{view:?}, not {size:?}");
}

/// Two views of a block of 100 x 60 x 20, 4 points for a mm, and beside them a third one that is drawn twice as large.
fn block() -> Drawing {
    let views = [
        box_of(100.0, 100.0, 500.0, 340.0),
        box_of(560.0, 100.0, 640.0, 340.0),
    ];
    Drawing {
        solid: views.concat(),
        sizes: vec![
            across(100.0, 100.0, 500.0, 380.0),
            down(60.0, 100.0, 340.0, 60.0),
        ],
        ..Drawing::new()
    }
}

#[test]
fn a_view_is_as_large_as_its_sizes_say() {
    let all = views(&one_view(200.0));
    assert_eq!(all.len(), 1);
    is(&all[0], true, [100.0, 60.0]);
    let all = sketches(&one_view(200.0)).unwrap().features(5);
    let curves = all[0]["sketch"]["curves"].as_array().unwrap();
    let hole = curves.iter().find(|c| c["type"] == "circle").unwrap();
    assert_eq!(hole["r"], 5.0);
    assert!(curves.iter().all(|c| c["construction"] == false));
    // Four corners, the middle of the hole and the origin: lines that meet share their corner, so the outline is closed.
    assert_eq!(all[0]["sketch"]["points"].as_array().unwrap().len(), 6);
}

#[test]
fn a_view_without_sizes_is_sure_only_in_line_with_one_that_has_them() {
    let mut sheet = block();
    let all = views(&sheet.file());
    is(&all[0], true, [100.0, 60.0]);
    is(&all[1], true, [20.0, 60.0]);
    sheet.solid.extend(box_of(560.0, 400.0, 700.0, 440.0));
    let all = views(&sheet.file());
    is(&all[2], false, [35.0, 10.0]);
}

/// A detail in another scale is not as large as the other views say.
#[test]
fn a_view_in_another_scale_is_marked() {
    let mut sheet = block();
    sheet.solid.extend(box_of(560.0, 400.0, 720.0, 480.0));
    sheet.sizes.push(across(20.0, 560.0, 720.0, 500.0));
    let all = views(&sheet.file());
    is(&all[0], true, [100.0, 60.0]);
    is(&all[2], false, [40.0, 20.0]);
}

#[test]
fn without_sizes_the_title_block_or_the_paper_says_how_large() {
    let mut file = common::sheet();
    draw(
        &mut file,
        1.4,
        "none",
        &box_of(72.0, 72.0, 144.0, 216.0),
        &[],
    );
    set(&mut file["drawing"], json!({"scale": null}));
    file["drawing"]["title_block"]["scale"] = json!("1:2");
    is(&views(&file)[0], false, [50.8, 101.6]);
    file["drawing"]["title_block"]["scale"] = json!("NONE");
    is(&views(&file)[0], false, [25.4, 50.8]);
}

/// As wide as an outline, and no view: a dimension line between its extension lines.
#[test]
fn the_lines_of_a_size_are_no_view() {
    let mut sheet = block();
    let line = [
        [100.0, 450.0, 500.0, 450.0],
        [100.0, 440.0, 100.0, 460.0],
        [500.0, 440.0, 500.0, 460.0],
    ];
    sheet.solid.extend(line);
    assert_eq!(views(&sheet.file()).len(), 2);
    let mut none = common::sheet();
    assert!(sketches(&none).is_none());
    draw(&mut none, 1.4, "none", &line, &[]);
    assert!(sketches(&none).is_none());
}

#[test]
fn the_name_says_that_it_is_no_part() {
    assert!(title(Some("x.pdf")).starts_with("NOT A FINISHED PART"));
    assert!(title(Some("x.pdf")).ends_with(": x.pdf"));
    assert!(title(None).starts_with("NOT A FINISHED PART"));
}
