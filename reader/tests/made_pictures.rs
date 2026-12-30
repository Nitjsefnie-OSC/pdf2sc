//! Made-up pictures with the troubles that keep the lines of real pictures from being found (#163): arrow heads that are slim and
//! soft on a heavy line, and a sheet with far more strokes than a drawing has. The sheets are tests/made-pictures and
//! tests/pictures. Original code.

use pdf2sc_reader::Page;
use pdf2sc_reader::scan::Shot;
use pdf2sc_reader::sizes::{Doubt, Kind, Size, Unit};
use std::path::Path;

fn file(name: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests");
    std::fs::read(path.join(name)).unwrap()
}

fn read(bytes: &[u8]) -> Page {
    Shot::open(bytes).unwrap().read().unwrap()
}

/// How many of these sizes are among those that were read, each once; and how many read sizes are none of them.
fn judged(sizes: &[Size], truth: &[(Kind, f64)]) -> (usize, usize) {
    let mut left = truth.to_vec();
    let mut wrong = 0;
    for size in sizes {
        let Some(value) = size.value else {
            continue;
        };
        let same = |t: &(Kind, f64)| t.0 == size.kind && (t.1 - value).abs() < 1e-6;
        match left.iter().position(same) {
            Some(at) => {
                left.remove(at);
            }
            None => wrong += 1,
        }
    }
    (truth.len() - left.len(), wrong)
}

/// `python3 -I tests/sheets/make.py bracket slim-heads --seed 3`: a small, soft picture of the screen, whose dimension lines are
/// nearly as heavy as the edges and whose arrow heads are short and slim. In black and white such a head is a flat bump on its
/// line. The grey of the picture shows it, and each size that ends at such a head says so.
#[test]
fn slim_soft_arrow_heads_are_found_and_said() {
    let page = read(&file("made-pictures/bracket-slim-heads-3.png"));
    assert!(page.faint_heads.len() >= 6, "{}", page.faint_heads.len());
    let sizes = page.sizes_in(Some(Unit::Mm)).unwrap().sizes;
    let lengths = [60.0, 45.0, 8.0, 8.0, 14.0, 40.0, 30.0, 44.0, 12.0, 16.0];
    let mut truth: Vec<(Kind, f64)> = lengths.map(|v| (Kind::Length, v)).to_vec();
    truth.extend([(Kind::Diameter, 11.0), (Kind::Diameter, 7.0)]);
    let (right, wrong) = judged(&sizes, &truth);
    // Without the heads that only the grey shows: 6 of the 12.
    assert!(right >= 11 && wrong == 0, "{right} right, {wrong} wrong");
    let said = |s: &&Size| s.doubts.contains(&Doubt::FaintHead);
    assert!(sizes.iter().filter(said).count() >= 4);
    // The sizes that the ink alone gives say nothing of it.
    assert!(sizes.iter().any(|s| !said(&s)));
}

/// A picture in grey of these pixels.
fn png(w: usize, h: usize, pixels: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, w as u32, h as u32);
    encoder.set_color(png::ColorType::Grayscale);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(pixels).unwrap();
    writer.finish().unwrap();
    out
}

/// The made-up plate in the middle of a larger sheet that is full of slanted strokes, longer than a letter: as many pieces of lines as
/// a sheet has that is full of notes nobody reads, or of dust.
fn crowded() -> Vec<u8> {
    let plate = Shot::open(&file("pictures/plate.png")).unwrap();
    let ([pw, ph], grey) = plate.picture();
    let (w, h) = (3200, 2500);
    let (x0, y0) = ((w - pw) / 2, (h - ph) / 2);
    let mut all = vec![255_u8; w * h];
    for y in 0..ph {
        let row = &grey[y * pw..(y + 1) * pw];
        all[(y0 + y) * w + x0..(y0 + y) * w + x0 + pw].copy_from_slice(row);
    }
    let long = 28;
    let (mut strokes, mut y) = (0, 20);
    while y < h - 20 - long {
        let mut x = 20;
        while x < w - 20 - long {
            let beside = x + long + 40 > x0 && x < x0 + pw + 40;
            if !(beside && y + long + 40 > y0 && y < y0 + ph + 40) {
                let up = (x / 36 + y / 24) % 2 == 1;
                for k in 0..=long {
                    let row = if up { y + long - k } else { y + k };
                    all[row * w + x + k] = 0;
                    all[row * w + x + k + 1] = 0;
                }
                strokes += 1;
            }
            x += 36;
        }
        y += 24;
    }
    assert!(strokes > 6000, "{strokes}");
    png(w, h, &all)
}

/// Such a sheet was refused as a whole. Now its longest lines are taken, which are the drawing, and each size says that the
/// shortest were left out.
#[test]
fn of_too_many_strokes_the_longest_are_read_and_the_rest_is_said() {
    let plain = read(&file("pictures/plate.png"));
    assert_eq!(plain.lines_left, 0);
    let page = read(&crowded());
    assert!(page.lines_left > 300, "{}", page.lines_left);
    let sizes = page.sizes_in(Some(Unit::Mm)).unwrap().sizes;
    let lengths = [8.0, 60.0, 30.0, 15.0, 15.0, 70.0, 100.0];
    let truth: Vec<(Kind, f64)> = lengths.map(|v| (Kind::Length, v)).to_vec();
    let (right, wrong) = judged(&sizes, &truth);
    assert!(right == 7 && wrong == 0, "{right} right, {wrong} wrong");
    for size in &sizes {
        assert!(size.doubts.contains(&Doubt::LinesLeft), "{size:?}");
    }
    let on_plain = plain.sizes_in(Some(Unit::Mm)).unwrap().sizes;
    assert!(
        on_plain
            .iter()
            .all(|s| !s.doubts.contains(&Doubt::LinesLeft))
    );
}
