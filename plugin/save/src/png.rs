//! The picture of the drawing that goes into the file: how many pixels it has, and its name there.
//! Provenance: original code after the PNG specification (W3C), "PNG signature" and "IHDR"; the name and the limit are those of
//! SolidCraft's format (crates/format, crates/doc/src/canvas.rs, v0.75.0).

use crate::sha256::sha256;

const START: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR";
/// The largest picture that SolidCraft takes.
const MOST: usize = 16 * 1024 * 1024;

pub struct Picture<'a> {
    pub png: &'a [u8],
    pub pixels: [u32; 2],
    pub name: String,
}

impl<'a> Picture<'a> {
    pub fn new(png: &'a [u8]) -> Result<Self, String> {
        let number = |at: usize| {
            let four = png.get(at..at + 4)?;
            Some(u32::from_be_bytes(four.try_into().ok()?)).filter(|n| *n > 0)
        };
        if png.len() > MOST {
            return Err("the picture of the drawing is too large".into());
        }
        let size = number(START.len()).zip(number(START.len() + 4));
        match size.filter(|_| png.starts_with(START)) {
            Some((wide, high)) => Ok(Picture {
                png,
                pixels: [wide, high],
                name: format!("blobs/{}.png", sha256(png)),
            }),
            None => Err("the picture of the drawing is no PNG".into()),
        }
    }
}
