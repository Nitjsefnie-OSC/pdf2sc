//! A threaded hole seen only from the side (#105) built to a 3D solid, snapshotted, and verified by `agree` (`look::unlike`).
//! Original code.

use crate::edges::Skin;
use crate::model::features;
use crate::shot::shots;
use crate::solid::Solid;
use pdf2sc_plugin::assume::assume;
use pdf2sc_plugin::build::look_odd::agree;
use pdf2sc_plugin::build::num::sizes_in;
use pdf2sc_plugin::file::{File, read};
use pdf2sc_plugin::kept::Kept;
use pdf2sc_plugin::part::Part;
use pdf2sc_plugin::table;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::f64::consts::PI;

fn slanted_file(radii: &[f64], note: &str, placed: bool, centerlines: bool) -> File {
    let mut base: Value = serde_json::from_str(include_str!(
        "../../../format/examples/plate-with-lines.pdf2sc.json"
    ))
    .unwrap();
    let solid = [
        [130.0, 150.0, 220.0, 150.0],
        [220.0, 150.0, 220.0, 210.0],
        [220.0, 210.0, 100.0, 210.0],
        [100.0, 210.0, 130.0, 150.0],
        [440.0, 150.0, 470.0, 150.0],
        [470.0, 150.0, 470.0, 210.0],
        [470.0, 210.0, 440.0, 210.0],
        [440.0, 210.0, 440.0, 150.0],
    ];
    let mut dashed = Vec::new();
    for &r in radii {
        dashed.extend([-r, r].map(|o| [175.0 + o, 150.0, 175.0 + o, 210.0]));
        dashed.extend([-r, r].map(|o| [455.0 + o, 150.0, 455.0 + o, 210.0]));
    }
    let mut groups = vec![
        json!({"width": 1.4, "dash": "none", "lines": solid, "arcs": []}),
        json!({"width": 0.7, "dash": "dash", "lines": dashed, "arcs": []}),
    ];
    if centerlines {
        groups.push(json!({"width": 0.5, "dash": "chain", "lines": [[175.0, 145.0, 175.0, 215.0], [455.0, 145.0, 455.0, 215.0]], "arcs": []}));
    }
    let model = base["dimensions"][0].clone();
    let mut raw_dims = vec![
        (
            "length",
            "40",
            Some(40.0),
            vec![[100.0, 300.0], [220.0, 300.0]],
        ),
        (
            "length",
            "30",
            Some(30.0),
            vec![[130.0, 280.0], [220.0, 280.0]],
        ),
        (
            "length",
            "20",
            Some(20.0),
            vec![[80.0, 150.0], [80.0, 210.0]],
        ),
        (
            "length",
            "10",
            Some(10.0),
            vec![[440.0, 300.0], [470.0, 300.0]],
        ),
    ];
    if placed {
        raw_dims.push((
            "length",
            "25",
            Some(25.0),
            vec![[100.0, 130.0], [175.0, 130.0]],
        ));
        raw_dims.push((
            "length",
            "5",
            Some(5.0),
            vec![[440.0, 130.0], [455.0, 130.0]],
        ));
    }
    raw_dims.push(("note", note, None, vec![[175.0, 150.0]]));
    let dims: Vec<Value> = raw_dims
        .into_iter()
        .enumerate()
        .map(|(i, (k, t, v, pts))| {
            let mut d = model.clone();
            let unit = if k == "note" {
                Value::Null
            } else {
                json!("mm")
            };
            let about = if k == "note" {
                json!("thread")
            } else {
                Value::Null
            };
            for (key, val) in [
                ("id", json!(format!("d{}", i + 1))),
                ("key", json!(format!("{:016x}", i + 1))),
                ("kind", json!(k)),
                ("text", json!(t)),
                ("value", json!(v)),
                ("unit", unit),
                ("points", json!(pts)),
                ("about", about),
            ] {
                d[key] = val;
            }
            d
        })
        .collect();
    base["drawing"]["lines"] = json!(groups);
    base["drawing"]["scale"] =
        json!({"from": [100.0, 300.0], "to": [220.0, 300.0], "distance": 40.0, "text": "40"});
    base["drawing"]["title_block"]["scale"] = json!(null);
    base["dimensions"] = json!(dims);
    read(base.to_string().as_bytes()).ok().unwrap()
}

fn build_and_verify(file: File) -> Solid {
    let mut kept = Kept::new(file, None);
    table::start(&mut kept, &[]);
    let rows = table::rows(&kept, &[]);
    let plan = match &kept.part {
        Part::Can(plan) => plan,
        Part::Cannot(why) => panic!("expected buildable part, got: {why:?}"),
    };
    let mut needed: BTreeSet<usize> = plan
        .steps
        .iter()
        .flat_map(|s| sizes_in(&s.1.to_string()).collect::<Vec<_>>())
        .collect();
    needed.extend(&plan.sizes);
    let mut values = vec![f64::NAN; rows.len()];
    for i in needed {
        values[i] = rows[i].call.as_ref().and_then(|c| c.value).unwrap();
    }
    let feats = features(&plan.steps, &values).expect("features");
    let solid = Solid::new(&feats).expect("solid");
    let shots = shots(&solid, &plan.sheet).expect("shots");
    let odd = agree(&plan.sheet, &shots, (1.0, "mm"), None).expect("looks like drawing");
    assert!(odd.is_none(), "{odd:?}");
    solid
}

#[test]
fn side_threaded_hole_builds_right_volume_and_matches_snapshots() {
    let expected = 7000.0 - PI * 2.5 * 2.5 * 20.0;
    for (radii, centerlines) in [
        (&[7.5][..], false),
        (&[9.0][..], false),
        (&[7.5, 9.0][..], true),
    ] {
        let solid = build_and_verify(slanted_file(radii, "M6 THRU", true, centerlines));
        assert!((solid.volume() / expected - 1.0).abs() < 1e-3, "{radii:?}");
        let ends = Skin::new(&solid).ends().expect("bbox");
        let dims = [0, 1, 2].map(|k| ends[1][k] - ends[0][k]);
        assert!(
            (dims[0] - 40.0).abs() < 1e-6
                && (dims[1] - 10.0).abs() < 1e-6
                && (dims[2] - 20.0).abs() < 1e-6,
            "{dims:?}"
        );
    }
}

#[test]
fn side_threaded_hole_without_places_assumes_and_verifies_solid() {
    let mut file = slanted_file(&[7.5], "M6 THRU", false, false);
    file.unread = Some(Vec::new());
    assert_eq!(assume(&mut file, true).expect("assumed").len(), 2);
    let solid = build_and_verify(file);
    assert!((solid.volume() / (7000.0 - PI * 2.5 * 2.5 * 20.0) - 1.0).abs() < 1e-3);
}
