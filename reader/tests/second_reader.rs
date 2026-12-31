//! A number that the reader of `src/scan` does not see on a picture and the letters slice does (#309): it comes with a doubt, and what
//! was read before stays as it was. The drawing is tests/pictures/plate.png, with one of its numbers painted on it once more, larger.
//! Original code.

use pdf2sc_reader::Page;
use pdf2sc_reader::scan::Shot;
use std::path::Path;

/// How many times as large the second number is. Letters of two heights are what the first reader is not made for.
const LARGER: f64 = 2.3;

fn plate() -> Shot {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/pictures/plate.png");
    Shot::open(&std::fs::read(path).unwrap()).unwrap()
}

fn png(w: usize, h: usize, grey: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, w as u32, h as u32);
    encoder.set_color(png::ColorType::Grayscale);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(grey).unwrap();
    writer.finish().unwrap();
    out
}

/// The sheet with a strip of paper below it, on which the level number `text` stands once more, larger.
fn with_a_larger_one(shot: &Shot, page: &Page, text: &str) -> Vec<u8> {
    let ([w, h], grey) = shot.picture();
    let k = w as f64 / page.width;
    let one = page
        .texts
        .iter()
        .find(|t| t.text == text && t.along[0] == 1.0);
    let one = one.unwrap();
    let (x, y) = (
        one.at[0] * k - 2.0,
        (one.at[1] - 0.72 * one.height) * k - 2.0,
    );
    let (wide, high) = (one.width * k + 4.0, 0.72 * one.height * k + 4.0);
    let paper = grey[w + 1];
    let more = 100;
    let mut out = grey.to_vec();
    out.resize(w * (h + more), paper);
    for v in 0..(high * LARGER) as usize {
        for u in 0..(wide * LARGER) as usize {
            let from = |n: usize, start: f64| (start + n as f64 / LARGER) as usize;
            out[(h + 30 + v) * w + 200 + u] = grey[from(v, y) * w + from(u, x)];
        }
    }
    png(w, h + more, &out)
}

#[test]
fn a_number_of_another_height_is_read_and_has_a_doubt() {
    let shot = plate();
    let before = shot.read().unwrap();
    let picture = with_a_larger_one(&shot, &before, "70");
    let shot = Shot::open(&picture).unwrap();
    let page = shot.read().unwrap();
    let below = before.height;
    let new: Vec<_> = page.texts.iter().filter(|t| t.at[1] > below).collect();
    assert_eq!(
        new.len(),
        1,
        "{:?}",
        new.iter().map(|t| &t.text).collect::<Vec<_>>()
    );
    assert_eq!(new[0].text, "70");
    let [x, y] = new[0].at;
    let inside = |at: [f64; 2]| {
        at[0] > x && at[0] < x + new[0].width && at[1] < y && at[1] > y - new[0].height
    };
    assert!(
        page.scanned.iter().flatten().any(|d| inside(d.at)),
        "no doubt"
    );
    // The others are the same, in the same order.
    let texts = |p: &Page| -> Vec<String> {
        let all = p.texts.iter().filter(|t| t.at[1] <= below);
        all.map(|t| t.text.clone()).collect()
    };
    assert_eq!(texts(&page), texts(&before));
}
