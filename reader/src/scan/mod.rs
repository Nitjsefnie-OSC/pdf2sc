//! Reads a drawing that is only a picture: a screenshot, a scan or a saved PNG, JPEG or WebP. It finds the lines, circles, arrows and
//! letters, and gives them to the rules for the sizes as if a program had drawn them. No size from here is ever sure.
//! Provenance: port of `web/page/scan.js` and what it uses, of this repository.

mod arrows;
mod fit;
mod grey;
mod lines;
mod open;
mod shade;
mod split;
mod thin;
mod words;

pub use open::{Format, format_of};

use crate::Refusal;
use grey::Grey;

/// Pixels: letters are made at least this high before they are looked at.
const CAP: f64 = 24.0;
/// Pixels of the picture as it came: so far a pale line is seen beside a black one.
const REACH: usize = 3;
const MOST_PIXELS: f64 = 12.5e6;

/// A picture that is open.
pub struct Shot {
    pic: Grey,
    /// It was light on dark.
    pub dark: bool,
}

/// What was found on it, in its own pixels.
#[doc(hidden)]
pub struct Seen {
    pub scale: f64,
    pub size: [usize; 2],
    pub cap: f64,
    pub lines: Vec<([[f64; 2]; 2], Option<f64>)>,
    pub bows: Vec<([f64; 2], f64, f64, f64, Option<f64>)>,
    pub arrows: Vec<Vec<[f64; 2]>>,
    pub words: Vec<[usize; 4]>,
    pub shaded: Vec<[usize; 4]>,
}

impl Shot {
    pub fn open(bytes: &[u8]) -> Result<Self, Refusal> {
        let format = format_of(bytes).ok_or(Refusal::BadPicture)?;
        let (pic, dark) = open::open(bytes, format)?;
        Ok(Self { pic, dark })
    }

    #[doc(hidden)]
    pub fn look(&self) -> Result<Seen, Refusal> {
        let paper = self.pic.paper().ok_or(Refusal::Photo)?;
        let ink = self.pic.ink(paper, REACH);
        let all = ink.pieces().ok_or(Refusal::TooMuch)?;
        let seen = words::letter_height(&all.list).ok_or(Refusal::Photo)?;
        let most = (MOST_PIXELS / self.pic.g.len() as f64).sqrt();
        let k = (CAP / seen).min(3.0).min(most).max(1.0);
        let large;
        let (pic, mut ink, mut all) = if k > 1.05 {
            drop((ink, all));
            large = self.pic.enlarged(k);
            let ink = large.ink(paper, (REACH as f64 * k).round() as usize);
            let all = ink.pieces().ok_or(Refusal::TooMuch)?;
            (&large, ink, all)
        } else {
            (&self.pic, ink, all)
        };
        let cap = words::letter_height(&all.list).ok_or(Refusal::Photo)?;
        let shaded = shade::unshaded(pic, &mut ink, &mut all, cap);
        let words = words::words_of(&all.list, cap);
        let thin = thin::thinned(&ink, |i| !words.taken.contains(&all.id[i]));
        let sight = lines::Sight {
            pic,
            ink: &ink,
            paper: f64::from(paper),
            cap,
        };
        let mut found = sight.lines_of(&thin.chains()).ok_or(Refusal::TooMuch)?;
        let mut arrows = arrows::arrows_on(&ink, &mut found.strokes, &found.bows, cap);
        arrows.extend(arrows::arrows_on_bows(&ink, &mut found.bows, cap));
        Ok(Seen {
            scale: pic.w as f64 / self.pic.w as f64,
            size: [pic.w, pic.h],
            cap,
            lines: found
                .strokes
                .iter()
                .map(|s| ([s.a, s.b], s.weight))
                .collect(),
            bows: found
                .bows
                .iter()
                .map(|b| (b.circle.centre, b.circle.radius, b.from, b.sweep, b.weight))
                .collect(),
            arrows: arrows.iter().map(arrows::Arrow::corners).collect(),
            words: words
                .words
                .iter()
                .map(|w| [w.x0, w.y0, w.x1, w.y1])
                .collect(),
            shaded,
        })
    }
}
