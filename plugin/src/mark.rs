//! What says on the sheet itself that it is the original drawing and does not follow the part (#188): the words, the color and the
//! place, and its name in the browser. One place for all who put a drawing into a design: the importer, and the web page (#189).
//! Provenance: original code; the words are those of the issue.

/// How the sheet is called in SolidCraft's browser, the picture and the lines alike.
pub const NAME: &str = "Original drawing (does not change)";
/// Red, green and blue from 0 to 255: no color of a drawing's own notes.
pub const COLOR: [u8; 3] = [0xb3, 0x26, 0x1e];

/// `with_part`: without a part there are no sizes that somebody could edit.
pub fn words(with_part: bool) -> &'static str {
    if with_part {
        "ORIGINAL DRAWING. It does not change when you edit the part. Current sizes: Parameters."
    } else {
        "ORIGINAL DRAWING."
    }
}

/// An empty strip above the sheet, as wide as the sheet, with the words in it. So they cover nothing of the drawing, and nobody
/// takes them for one of its notes. All of it in the unit of the width that it was made from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Strip {
    pub high: f64,
    /// The size of the letters. In a bold font without serifs the longer words take about 50 times as much.
    pub letters: f64,
    /// Where the words begin: from the left end of the strip, and their line above its lower end.
    pub from: [f64; 2],
}

pub fn strip(wide: f64) -> Strip {
    let letters = wide / 60.0;
    Strip {
        high: 1.8 * letters,
        letters,
        from: [letters, 0.6 * letters],
    }
}
