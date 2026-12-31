//! A made-up sheet as an exact PDF and as pictures of it: three resolutions, a light blur and a tilt of 1 degree (#360).
//! Original code.

use pdf2sc_reader::scan::Shot;
use pdf2sc_reader::{Drawing, Page, Turn};

#[derive(Clone, Copy, Debug)]
pub enum Quality {
    Pdf,
    Dpi200,
    Dpi150,
    Dpi100,
    Blur,
    Tilt1Deg,
}

pub const QUALITIES: [Quality; 6] = [
    Quality::Pdf,
    Quality::Dpi200,
    Quality::Dpi150,
    Quality::Dpi100,
    Quality::Blur,
    Quality::Tilt1Deg,
];

impl Quality {
    pub fn name(self) -> &'static str {
        match self {
            Self::Pdf => "pdf",
            Self::Dpi200 => "200dpi",
            Self::Dpi150 => "150dpi",
            Self::Dpi100 => "100dpi",
            Self::Blur => "blur",
            Self::Tilt1Deg => "1deg",
        }
    }
}

/// Encodes grayscale pixels into a PNG.
fn to_png(w: usize, h: usize, pixels: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, w as u32, h as u32);
    encoder.set_color(png::ColorType::Grayscale);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(pixels).unwrap();
    writer.finish().unwrap();
    out
}

/// Light 3x3 Gaussian blur `[1, 2, 1; 2, 4, 2; 1, 2, 1] / 16` on grayscale pixels.
fn blur(w: usize, h: usize, src: &[u8]) -> Vec<u8> {
    let at = |x: usize, y: usize| u16::from(src[y * w + x]);
    let mut out = vec![255_u8; w * h];
    for y in 0..h {
        let (y0, y2) = (y.saturating_sub(1), (y + 1).min(h - 1));
        for x in 0..w {
            let (x0, x2) = (x.saturating_sub(1), (x + 1).min(w - 1));
            let sum = at(x0, y0)
                + 2 * at(x, y0)
                + at(x2, y0)
                + 2 * at(x0, y)
                + 4 * at(x, y)
                + 2 * at(x2, y)
                + at(x0, y2)
                + 2 * at(x, y2)
                + at(x2, y2);
            out[y * w + x] = ((sum + 8) / 16) as u8;
        }
    }
    out
}

pub fn read_as(pdf: &[u8], quality: Quality) -> Page {
    let drawing = Drawing::open(pdf.to_vec()).unwrap();
    if matches!(quality, Quality::Pdf) {
        return drawing.read_upright(0).unwrap().0;
    }
    let (dpi, turn) = match quality {
        Quality::Dpi200 => (200.0_f32, None),
        Quality::Dpi150 | Quality::Blur => (150.0, None),
        Quality::Dpi100 => (100.0, None),
        Quality::Tilt1Deg => (
            150.0,
            Some(Turn {
                quarters: 0,
                askew: 1.0_f64.to_radians(),
            }),
        ),
        Quality::Pdf => unreachable!(),
    };
    let painted = drawing.paint_at(0, turn, dpi / 72.0).unwrap().unwrap();
    let png = if matches!(quality, Quality::Blur) {
        let [w, h] = painted.pixels().map(|n| n as usize);
        let grey: Vec<u8> = painted.rows().flatten().map(|[r, _, _]| r).collect();
        to_png(w, h, &blur(w, h, &grey))
    } else {
        painted.packed().unwrap().png
    };
    Shot::open(&png).unwrap().read().unwrap()
}
