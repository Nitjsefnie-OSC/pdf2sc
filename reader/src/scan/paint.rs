//! The picture that lies behind the lines in the design: as it was read, dark on light, and not larger than a person can look at.
//! Provenance: original code on the public interface of the crate png (MIT or Apache-2.0).

use super::Shot;
use crate::picture::Picture;
use std::io::Write;

/// It stands in the design as text, one and a third times as large.
const MOST: usize = 4_000_000;

impl Shot {
    /// `None`: no PNG could be made of it.
    pub fn paint(&self) -> Option<Picture> {
        let ([w, h], grey) = self.picture();
        // A whole number of pixels becomes one.
        let by = (1..).find(|k| (w / k) * (h / k) <= MOST)?;
        let [wide, high] = [w / by, h / by];
        if wide == 0 || high == 0 {
            return None;
        }
        let pixels = [wide as u32, high as u32];
        let mut png = Vec::new();
        let mut encoder = png::Encoder::new(&mut png, pixels[0], pixels[1]);
        // As a painted PDF page has it, so that the line above it can be put on (mark.rs of the importer).
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().ok()?;
        let mut rows = writer.stream_writer().ok()?;
        let mut row = Vec::with_capacity(4 * wide);
        for y in 0..high {
            row.clear();
            for x in 0..wide {
                let all = (0..by).flat_map(|j| {
                    let from = (y * by + j) * w + x * by;
                    grey[from..from + by].iter()
                });
                let sum: usize = all.map(|v| usize::from(*v)).sum();
                let v = (sum / (by * by)) as u8;
                row.extend([v, v, v, u8::MAX]);
            }
            rows.write_all(&row).ok()?;
        }
        rows.finish().ok()?;
        writer.finish().ok()?;
        Some(Picture { png, pixels })
    }
}
