//! The picture of the sheet with a line above it that says that it is the original (#188). What it says, its color and its place
//! stand in `plugin/src/mark.rs`, for the web page too. The line is painted as a small PDF page of its own, by the same painter.
//! Provenance: original code on the public interface of the crate png (MIT or Apache-2.0), after ISO 32000 for the page.

use pdf2sc_plugin::mark::{COLOR, strip, words};
use pdf2sc_reader::Drawing;
use pdf2sc_reader::picture::Picture;
use std::io::{Cursor, Write};

/// `Drawing::paint` makes two pixels of each point.
const PIXELS: f64 = 2.0;

/// The strip as a page of one line, in points.
fn page(wide: f64, high: f64, with_part: bool) -> Vec<u8> {
    let s = strip(wide);
    let [r, g, b] = COLOR.map(|c| f64::from(c) / 255.0);
    let content = format!(
        "{r:.3} {g:.3} {b:.3} rg BT /F1 {} Tf {} {} Td ({}) Tj ET",
        s.letters,
        s.from[0],
        s.from[1],
        words(with_part)
    );
    let font = "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold >>";
    format!(
        "%PDF-1.7\n1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n\
         2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n\
         3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {wide} {high}] /Contents 4 0 R \
         /Resources << /Font << /F1 {font} >> >> >>\nendobj\n\
         4 0 obj\n<< /Length {} >>\nstream\n{content}\nendstream\nendobj\n\
         trailer\n<< /Root 1 0 R >>\n%%EOF\n",
        content.len()
    )
    .into_bytes()
}

/// Both pictures as one, row by row: a large sheet unpacked would take 64 MB more.
fn stacked(above: &Picture, below: &Picture) -> Option<Picture> {
    let open = |p: &Picture| {
        png::Decoder::new(Cursor::new(p.png.clone()))
            .read_info()
            .ok()
    };
    let mut both = [open(above)?, open(below)?];
    let kind = both[1].output_color_type();
    if both[0].output_color_type() != kind || above.pixels[0] != below.pixels[0] {
        return None;
    }
    let pixels = [below.pixels[0], above.pixels[1] + below.pixels[1]];
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, pixels[0], pixels[1]);
    encoder.set_color(kind.0);
    encoder.set_depth(kind.1);
    let mut writer = encoder.write_header().ok()?;
    let mut rows = writer.stream_writer().ok()?;
    for reader in &mut both {
        while let Some(row) = reader.next_row().ok()? {
            rows.write_all(row.data()).ok()?;
        }
    }
    rows.finish().ok()?;
    writer.finish().ok()?;
    Some(Picture { png: out, pixels })
}

/// None when the line cannot be painted: then the name of the picture alone says it.
pub fn marked(sheet: &Picture, with_part: bool) -> Option<Picture> {
    let wide = f64::from(sheet.pixels[0]) / PIXELS;
    let high = (strip(wide).high * PIXELS).ceil() / PIXELS;
    let line = Drawing::open(page(wide, high, with_part)).ok()?;
    stacked(&line.paint(0).ok()??, sheet)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rows of a picture.
    fn rows(p: &Picture) -> Vec<Vec<u8>> {
        let mut reader = png::Decoder::new(Cursor::new(p.png.clone()))
            .read_info()
            .expect("a PNG");
        let mut out = Vec::new();
        while let Some(row) = reader.next_row().expect("a row") {
            out.push(row.data().to_vec());
        }
        out
    }

    #[test]
    fn the_line_stands_above_the_sheet_and_covers_nothing() {
        let sheet = Drawing::open(crate::tests::sheet()).expect("a PDF");
        let sheet = sheet.paint(0).expect("a page").expect("a picture");
        for with_part in [true, false] {
            let both = marked(&sheet, with_part).expect("a picture");
            let (all, old) = (rows(&both), rows(&sheet));
            let above = all.len() - old.len();
            assert_eq!(both.pixels, [sheet.pixels[0], all.len() as u32]);
            assert!(all[above..] == old[..], "the sheet is as it was");
            let red = |p: &[u8]| p[0] > 150 && p[1] < 80 && p[2] < 80;
            let bytes = old[0].len() / sheet.pixels[0] as usize;
            let is_red = |row: &Vec<u8>| row.chunks(bytes).rposition(red);
            let ends: Vec<usize> = all[..above].iter().filter_map(is_red).collect();
            let end = *ends.iter().max().expect("letters") as f64 / f64::from(both.pixels[0]);
            // All of the words are there, and none runs over the edge.
            let whole = if with_part { 0.7..0.98 } else { 0.1..0.4 };
            assert!(whole.contains(&end), "{end}");
        }
    }
}
