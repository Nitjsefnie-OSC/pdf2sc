//! The text of a size together with its line. A text that the PDF gives exactly always wins, with a mark when its line says
//! otherwise. A number that was read from a picture can be a slip of the reader, and then the line can say which.
//! Provenance: original code. The factor comes from the sizes that agree with their lines, as in
//! docs/decisions/201-always-a-file.md: two or more different ones, and more than half. The pairs of digits that are mistaken
//! for each other are those of the damage of this trial; a real list would come from the letters slice.

use crate::Unit;
use crate::neat::{GRIDS, mm};
use crate::score::nearest;
use crate::sizes::WITHIN;

/// One size as it was read, with the line that it stands at.
#[derive(Clone, Debug, PartialEq)]
pub struct Read {
    pub text: String,
    /// The PDF gives this text itself. False: it was read from a picture, and the reader can have taken one sign for another.
    pub exact: bool,
    /// Its line, in mm of the paper, and one standard deviation of that.
    pub long: f64,
    pub err: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Verdict {
    /// The number fits its line.
    Agrees(f64),
    /// Only for a text from a picture: it does not fit its line, and exactly one near reading of it does. That one is taken,
    /// and marked. `line`: what its line measures.
    Slip { taken: f64, line: f64 },
    /// The number does not fit its line and stays as it was read, marked.
    Against { read: f64, line: f64 },
    /// No number could be read: the neat number of the line, marked as measured.
    Measured(f64),
    /// No factor is known, so the number is taken as it was read, unchecked.
    Unchecked(f64),
    /// A question: the text is no number, and neither a near reading nor a neat number of the line stands for it.
    Ask,
}

const PAIRS: [(char, char); 10] = [
    ('3', '8'),
    ('5', '6'),
    ('1', '7'),
    ('0', '8'),
    ('6', '8'),
    ('0', '6'),
    ('8', '9'),
    ('4', '9'),
    ('1', '4'),
    ('2', '7'),
];

/// The number in a text: `12.5`, `.375`, `3/8`, `1 3/8`, also after the sign of a diameter or a radius. Any other sign or
/// a word is not looked at here.
pub fn number(text: &str) -> Option<f64> {
    let text = text.trim().trim_start_matches(['Ø', '⌀', 'R']);
    let text = text.trim().replace(',', ".");
    let (whole, part) = match text.split_once(' ') {
        Some((whole, part)) if part.contains('/') => (whole.parse::<f64>().ok()?, part),
        Some(_) => return None,
        None if text.contains('/') => (0.0, text.as_str()),
        None => {
            return text
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite() && *v > 0.0);
        }
    };
    let (above, below) = part.split_once('/')?;
    let (above, below) = (above.parse::<u32>().ok()?, below.parse::<u32>().ok()?);
    (below > 0 && above > 0 && above < below).then(|| whole + f64::from(above) / f64::from(below))
}

/// The readings that are one slip away from a text: a sign taken for a letter, a point that was lost or is too many, one
/// digit taken for another.
fn near(text: &str) -> Vec<f64> {
    let digits = |c: char| c.is_ascii_digit() || matches!(c, '.' | '/' | ' ' | ',');
    let core: String = text
        .trim()
        .trim_matches(|c: char| !c.is_ascii_digit() && c != '.')
        .chars()
        .filter(|c| digits(*c))
        .collect();
    let mut texts = vec![core.clone()];
    if !core.contains('/') {
        let bare: String = core.chars().filter(char::is_ascii_digit).collect();
        texts.push(bare.clone());
        for at in 0..bare.len() {
            texts.push(format!("{}.{}", &bare[..at], &bare[at..]));
        }
    }
    for (at, c) in core.char_indices() {
        for (a, b) in PAIRS {
            let swap = if c == a {
                b
            } else if c == b {
                a
            } else {
                continue;
            };
            let mut changed = core.clone();
            changed.replace_range(at..at + c.len_utf8(), &swap.to_string());
            texts.push(changed);
        }
    }
    let mut values: Vec<f64> = Vec::new();
    for value in texts.iter().filter_map(|t| number(t)) {
        if !values.iter().any(|v| (v - value).abs() < 1e-9) {
            values.push(value);
        }
    }
    values
}

/// How far a number may be from its line, in mm of the paper.
fn slack(read: &Read) -> f64 {
    3.0 * read.err + 0.002 * read.long
}

/// The factor at which most numbers fit their lines: two or more different ones, and more than half of those that were read.
fn factor(reads: &[Read], unit: Unit) -> Option<f64> {
    let pairs: Vec<(&Read, f64)> = reads
        .iter()
        .filter_map(|r| number(&r.text).map(|v| (r, v * mm(unit))))
        .collect();
    let mut best: Option<(usize, f64)> = None;
    for (read, real) in &pairs {
        let k = read.long / real;
        let fitting: Vec<&(&Read, f64)> = pairs
            .iter()
            .filter(|(r, v)| (r.long - k * v).abs() <= slack(r))
            .collect();
        let first = fitting.first().map_or(0.0, |f| f.1);
        let different = fitting.iter().any(|f| (f.1 / first - 1.0).abs() > 0.01);
        if different && 2 * fitting.len() > pairs.len() && best.is_none_or(|b| fitting.len() > b.0)
        {
            let above: f64 = fitting
                .iter()
                .map(|(r, v)| r.long * v / (r.err * r.err))
                .sum();
            let below: f64 = fitting.iter().map(|(r, v)| v * v / (r.err * r.err)).sum();
            best = Some((fitting.len(), above / below));
        }
    }
    best.map(|b| b.1)
}

/// `found`: the factor of the lines alone, when it is sure; used when the numbers give none. Out: the factor that was used
/// and one verdict for each size.
pub fn with_text(reads: &[Read], unit: Unit, found: Option<f64>) -> (Option<f64>, Vec<Verdict>) {
    let Some(k) = factor(reads, unit).or(found) else {
        let unchecked = |r: &Read| number(&r.text).map_or(Verdict::Ask, Verdict::Unchecked);
        return (None, reads.iter().map(unchecked).collect());
    };
    let one = k * mm(unit);
    let verdicts = reads
        .iter()
        .map(|read| {
            let fits = |v: &f64| (read.long - v * one).abs() <= slack(read);
            let (value, line) = (number(&read.text), read.long / one);
            if let Some(value) = value.filter(fits) {
                return Verdict::Agrees(value);
            }
            // The size that the drawing gives wins: no other reading is even looked for where the text is exact.
            let fitting: Vec<f64> = if read.exact {
                Vec::new()
            } else {
                near(&read.text).into_iter().filter(fits).collect()
            };
            match (&fitting[..], value) {
                (&[taken], _) => Verdict::Slip { taken, line },
                (_, Some(read)) => Verdict::Against { read, line },
                ([], None) if !read.text.chars().any(|c| c.is_ascii_digit()) => {
                    measured(read, k, unit)
                }
                _ => Verdict::Ask,
            }
        })
        .collect();
    (Some(k), verdicts)
}

fn measured(read: &Read, k: f64, unit: Unit) -> Verdict {
    let error = read.err / (k * mm(unit));
    // The neat number of the line, in the way of writing in which it carries most.
    let teeth = GRIDS
        .iter()
        .filter(|g| g.unit() == unit)
        .filter_map(|g| nearest(read.long, read.err, k, *g));
    match teeth.max_by(|a, b| a.0.share.total_cmp(&b.0.share)) {
        Some((tooth, other))
            if tooth.step >= 4.0 * error
                && other < 0.3 * tooth.share
                && (tooth.value - read.long / (k * mm(unit))).abs() <= WITHIN * error =>
        {
            Verdict::Measured(tooth.value)
        }
        _ => Verdict::Ask,
    }
}
