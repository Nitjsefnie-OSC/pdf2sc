//! The twenty made-up drawings, painted as a screenshot of a CAD program shows them, and read again from the picture. What stands on
//! them is in tests/drawings/truth.json, which the script writes that draws them. Original code.
#![cfg(feature = "picture")]

use pdf2sc_reader::scan::Shot;
use pdf2sc_reader::sizes::{Doubt, Kind, Size, Unit};
use pdf2sc_reader::{Drawing, Page};
use serde_json::Value;
use std::path::Path;

fn drawings() -> Vec<(String, Vec<u8>, Value)> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/drawings");
    let truth = std::fs::read(folder.join("truth.json")).unwrap();
    let truth: serde_json::Map<String, Value> = serde_json::from_slice(&truth).unwrap();
    let read = |(name, truth): (String, Value)| {
        let bytes = std::fs::read(folder.join(format!("{name}.pdf"))).unwrap();
        (name, bytes, truth)
    };
    truth.into_iter().map(read).collect()
}

/// The picture, and how wide and high the sheet is in points.
fn painted(bytes: Vec<u8>, dpi: f32) -> (Vec<u8>, [f64; 2]) {
    let drawing = Drawing::open(bytes).unwrap();
    let (sheet, turn) = drawing.read_upright(0).unwrap();
    let painted = drawing.paint_at(0, turn, dpi / 72.0).unwrap().unwrap();
    (painted.packed().unwrap().png, [sheet.width, sheet.height])
}

fn read(png: &[u8]) -> Page {
    Shot::open(png).unwrap().read().unwrap()
}

/// Kind, value, tolerance and count, as truth.json has them.
fn is_it(size: &Size, truth: &Value) -> bool {
    let kind = match size.kind {
        Kind::Length => "length",
        Kind::Diameter => "diameter",
        Kind::Radius => "radius",
        Kind::Angle => "angle",
    };
    let near = |a: f64, b: &Value| b.as_f64().is_some_and(|b| (a - b).abs() < 1e-6);
    let limits = &truth["tolerance"];
    let same = match size.tolerance {
        Some(t) => near(t.upper, &limits[0]) && near(t.lower, &limits[1]),
        None => limits.is_null(),
    };
    let value = size.value.is_some_and(|v| near(v, &truth["value"]));
    truth["kind"] == kind && value && same && near(size.count as f64, &truth["count"])
}

/// How far the number of a size that was read stands from that of the truth, in sheets: each as a share of its own sheet.
fn apart(size: &Size, page: &Page, truth: &Value, sheet: [f64; 2]) -> f64 {
    let middle = |k: usize| size.corners.iter().map(|c| c[k]).sum::<f64>() / 4.0;
    let read = [middle(0) / page.width, middle(1) / page.height];
    let said = [0, 1].map(|k| truth["at"][k].as_f64().map(|v| v / sheet[k]));
    match said {
        [Some(x), Some(y)] => (read[0] - x).hypot(read[1] - y),
        _ => 1.0,
    }
}

#[derive(Debug, Default)]
struct Sums {
    all: usize,
    right: usize,
    /// Read as another size than any that stands there.
    wrong: usize,
    /// And nothing is said of it but that it is from a picture.
    silent: usize,
}

fn sums(dpi: f32) -> Sums {
    let one = |(name, bytes, truth): &(String, Vec<u8>, Value)| {
        let (png, sheet) = painted(bytes.clone(), dpi);
        let page = read(&png);
        let mut left: Vec<&Value> = truth["sizes"].as_array().unwrap().iter().collect();
        let mut sums = Sums {
            all: left.len(),
            ..Sums::default()
        };
        let inches = truth["scale"][1] == "inch";
        let unit = if inches { Unit::Inch } else { Unit::Mm };
        let (sizes, notes) = page
            .sizes_in(Some(unit))
            .map(|s| (s.sizes, s.notes))
            .unwrap_or_default();
        let mut said = String::new();
        for note in &notes {
            assert!(note.doubts.contains(&Doubt::Picture), "{name}: {note:?}");
        }
        // A number can stand twice on a sheet, and can be read twice. Each size is the one of the truth at its place: of all pairs
        // that agree, the nearest are taken first. Whether a size has a doubt changes nothing here.
        let mut pairs = Vec::new();
        for (i, size) in sizes.iter().enumerate() {
            let agree = left.iter().enumerate().filter(|(_, t)| is_it(size, t));
            pairs.extend(agree.map(|(k, t)| (apart(size, &page, t, sheet), i, k)));
        }
        pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (mut found, mut taken) = (vec![false; sizes.len()], vec![false; left.len()]);
        for (_, i, k) in pairs {
            if !found[i] && !taken[k] {
                (found[i], taken[k]) = (true, true);
            }
        }
        let mut taken = taken.into_iter();
        left.retain(|_| !taken.next().unwrap_or(false));
        for (size, found) in sizes.iter().zip(found) {
            assert!(size.doubts.contains(&Doubt::Picture), "{name}: {size:?}");
            if found {
                sums.right += 1;
            } else if size.value.is_some() {
                sums.wrong += 1;
                let silent = size.doubts.iter().all(|d| *d == Doubt::Picture);
                sums.silent += usize::from(silent);
                said += &format!("\n    wrong {:?} {:?}", size.text, size.doubts);
            }
        }
        for t in left {
            said += &format!(
                "\n    not read {} {} {}",
                t["kind"], t["value"], t["tolerance"]
            );
        }
        println!("{name} at {dpi}: {sums:?}{said}");
        sums
    };
    let drawings = drawings();
    let each: Vec<Sums> = std::thread::scope(|all| {
        let some: Vec<_> = drawings
            .chunks(5)
            .map(|some| all.spawn(|| some.iter().map(one).collect::<Vec<_>>()))
            .collect();
        let done = some.into_iter().flat_map(|t| t.join().unwrap());
        done.collect()
    });
    each.into_iter().fold(Sums::default(), |a, b| Sums {
        all: a.all + b.all,
        right: a.right + b.right,
        wrong: a.wrong + b.wrong,
        silent: a.silent + b.silent,
    })
}

#[test]
fn at_100_dpi() {
    let sums = sums(100.0);
    println!("{sums:?}");
    assert!(
        sums.right >= 127 && sums.wrong <= 10 && sums.silent == 0,
        "{sums:?}"
    );
}

#[test]
fn at_150_dpi() {
    let sums = sums(150.0);
    println!("{sums:?}");
    assert!(
        sums.right >= 139 && sums.wrong <= 6 && sums.silent == 0,
        "{sums:?}"
    );
}

#[test]
fn at_200_dpi() {
    let sums = sums(200.0);
    println!("{sums:?}");
    assert!(
        sums.right >= 144 && sums.wrong <= 3 && sums.silent == 0,
        "{sums:?}"
    );
}
