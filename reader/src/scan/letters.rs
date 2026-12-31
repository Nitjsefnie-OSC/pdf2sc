//! Reads all texts of a picture, those of the largest letters first: each text has a height of its own, and by the height of the sizes
//! everything else is measured.
//! Provenance: original code; how a number is cut free from its line follows `web/page/scan.js`, of this repository.

use super::grey::{Grey, Ink, Piece, Pieces};
use super::heights::{APART, heights};
use super::net::NONE;
use super::passes::{MOST_LETTERS, given_up, plan};
use super::specks::Inked;
use super::spent::{PIXELS, Spent};
use super::text::{Reader, Said};
use super::thin::thinned;
use super::tones::Tones;
use super::ways::Lies;
use super::{beside, crowd, shade, signs, tail, twofold, unread, words};
use crate::Refusal;
use std::collections::HashSet;

/// Heights of a capital: no stroke of a letter is so long.
const LINE: f64 = 1.7;
/// So many pieces like a square bracket stand on a sheet whose sizes have a second unit in brackets.
const BRACKETS: usize = 8;
/// Signs: a longer text is no size.
const LONG: usize = 14;
/// Texts that can be read well: with fewer, a height that is not the most common one is that of something else, such as small holes.
const FEW: usize = 3;
/// A height with so many numbers, as a part of the most that one has, can be that of the sizes.
const ENOUGH: f64 = 0.6;

/// Sizes that are up to so many times higher than the most common letters: lines and arrows are measured by those all the same. On a
/// sheet with small arrow heads they are too small for the letters of the sizes.
const ALIKE: f64 = 1.6;

/// A picture with its texts read.
pub struct Lettered {
    pub ink: Ink,
    /// The number of its piece for each pixel, and 0 on the paper and where a letter is.
    pub lines: Vec<u16>,
    pub tones: Option<Tones>,
    pub said: Vec<Said>,
    /// The bars of fractions, from end to end.
    pub bars: Vec<[[f64; 2]; 2]>,
    /// How high the letters are by which lines and arrows are measured: those of the sizes, or the most common ones.
    pub cap: f64,
    /// The boxes of shaded pictures.
    pub shaded: Vec<[usize; 4]>,
    /// How the sheet lies. A first look at small letters does not say that for sure.
    pub lies: Lies,
    /// The boxes of free pieces that are as large as letters, and that nobody read.
    pub unread: Vec<unread::Place>,
    /// The frame of the sheet, when it has one.
    pub frame: Option<[f64; 4]>,
}

/// A plain number, as a size is. One with a sign before it is a tolerance.
fn is_number(text: &str) -> bool {
    let digits = text.chars().filter(char::is_ascii_digit).count();
    let all = text.chars().count();
    2 * digits >= all && all <= LONG && !text.starts_with(['+', '-', '±'])
}

/// Two signs or more, and all of them are sure. A point can be a speck, and says nothing here.
fn is_plain(s: &Said) -> bool {
    let is_sure = s.unsure.iter().all(|d| ".,:".contains(d.sign));
    is_sure && s.text.chars().nth(1).is_some() && !s.text.contains(NONE)
}

/// One digit alone can be a part of the drawing: a 1 is the end of a line as well, and what is much higher or lower than the sizes
/// can be two arcs.
fn doubt_odd(said: &mut [Said], cap: f64) {
    for s in said.iter_mut().filter(|s| s.text.chars().count() == 1) {
        let as_high = s.cap < APART * cap && cap < APART * s.cap;
        if s.text == "1" || !as_high {
            s.doubt(true);
        }
    }
    // Of 90 ±0. the last digit is lost.
    for s in said.iter_mut() {
        let digits = s.text.trim_end_matches(['.', ',']);
        if digits.len() < s.text.len() && digits.contains(['+', '-', '±']) {
            s.doubt_end();
        }
    }
}

/// The height that most numbers have, or a larger one with nearly as many. `heights`: the most common one of all letters first. That
/// one is taken when the numbers are nearly as high.
fn height_of_sizes(heights: &[f64], said: &[Said]) -> Option<f64> {
    let first = *heights.first()?;
    let mut seen: Vec<Vec<f64>> = vec![Vec::new(); heights.len()];
    for s in said.iter().filter(|s| is_number(&s.text)) {
        let far = |k: &usize| (heights[*k] / s.cap).ln().abs();
        let near = (0..heights.len()).min_by(|a, b| far(a).total_cmp(&far(b)));
        seen[near?].push(s.cap);
    }
    let most = seen.iter().map(Vec::len).max()?;
    let enough = |all: &&mut Vec<f64>| !all.is_empty() && all.len() as f64 >= ENOUGH * most as f64;
    let of = seen.iter_mut().filter(enough).map(|all| {
        all.sort_by(f64::total_cmp);
        all[all.len() / 2]
    });
    let own = of.max_by(f64::total_cmp).unwrap_or(first);
    let is_near = own < APART * first && first < APART * own;
    Some(if is_near { first } else { own })
}

/// `spent`: what was done before on the sheet, and then this too, also when it ends with a refusal.
pub fn lettered(
    pic: &Grey,
    inked: Inked,
    paper: u8,
    spent: &mut Spent,
) -> Result<Lettered, Refusal> {
    let Inked {
        mut ink,
        all: mut whole,
        specked,
    } = inked;
    let heights = heights(&whole.list);
    let first = *heights.first().ok_or(Refusal::NoNumbers)?;
    let shaded = shade::unshaded(pic, &mut ink, &mut whole, first);
    let frame = crowd::frame(&whole, [pic.w, pic.h]);
    let tones = Tones::of(pic, &ink, paper, first);
    let chains = |ink: &Ink| thinned(ink, |_| true).chains();
    let chains = match &tones {
        Some(t) => chains(&t.pale)
            .into_iter()
            .chain(chains(&t.black))
            .collect(),
        None => chains(&ink),
    };
    let reader = Reader::new().ok_or(Refusal::BadPicture)?;
    let (mut said, mut lies, mut looked) = (Vec::new(), Lies::default(), 0);
    let mut bars = Vec::new();
    let of_height = |cap: f64| letters(&ink, &whole, cap).map(|(all, ..)| all.list);
    let once = pic.g.len() / PIXELS;
    let passes = plan(&heights, chains.len(), (spent, once), of_height);
    let mut caps = given_up(&heights, &passes);
    for (k, (cap, next)) in passes.into_iter().enumerate() {
        // The limit has room for the first one (spent.rs).
        spent.lines += once * usize::from(k > 0);
        let (mut all, mut dropped, erased) = letters(&ink, &whole, cap).ok_or(Refusal::TooMuch)?;
        if let Some(t) = &tones {
            dropped.extend(t.without_mixed(&mut all));
        }
        let mut words = words::words_of(&all.list, cap, next);
        looked += words.taken.len();
        if looked > MOST_LETTERS {
            return Err(Refusal::TooMuch);
        }
        let small = |p: &&Piece| next.is_some_and(|n| (p.wide().max(p.high()) as f64) < APART * n);
        let later: HashSet<u16> = all.list.iter().filter(small).map(|p| p.id).collect();
        let pass = crowd::Pass {
            w: ink.w,
            left: &whole.id,
            id: &all.id,
            taken: &words.taken,
            later: &later,
        };
        let mut load = crowd::Load::of(&chains, &pass, spent.and(words.taken.len()));
        if load.is_too_much() {
            return Err(Refusal::TooMuch);
        }
        spent.letters += words.taken.len();
        let view = signs::Sheet {
            pic,
            id: &all.id,
            paper,
            specked,
        };
        let mut both = lies.clone();
        let rows = reader.rows(&view, &words.words, cap, &mut load, &mut both)?;
        let mut mine = Vec::new();
        for (w, own) in words.words.iter().zip(rows) {
            // What says nothing was lines.
            for p in &w.items {
                if !own.as_ref().is_some_and(|s| s.ids.contains(&p.id)) {
                    words.taken.remove(&p.id);
                }
            }
            mine.extend(own);
        }
        if cap != first && mine.iter().filter(|s| is_plain(s)).count() < FEW {
            continue;
        }
        lies = both;
        twofold::told(&mut mine, &all.list, &mut words.taken);
        tail::ended(&mut mine);
        beside::doubted(&mut mine, &[&all.list[..], &erased].concat(), &dropped);
        said.extend(mine);
        bars.extend(
            words
                .bars
                .iter()
                .map(|(bar, up)| words::middle_line(bar, *up)),
        );
        read_out(&mut whole, &all, &words.taken);
    }
    let own = height_of_sizes(&heights, &said).unwrap_or(first);
    let cap = if (first..ALIKE * first).contains(&own) {
        first
    } else {
        own
    };
    beside::cut(&mut said, &ink, &whole.id);
    doubt_odd(&mut said, own);
    caps.push(cap);
    let unread = unread::pieces(&whole.list, &whole.id, &caps);
    let frame = frame.filter(|f| crowd::holds(f, said.iter().map(|s| s.at), 0.5 * cap));
    Ok(Lettered {
        ink,
        lines: whole.id,
        tones,
        said,
        bars,
        cap,
        shaded,
        lies,
        unread,
        frame,
    })
}

/// What was read is no line, and no letter of another text.
fn read_out(whole: &mut Pieces, all: &Pieces, taken: &HashSet<u16>) {
    let mut is_read = vec![false; usize::from(u16::MAX) + 1];
    for id in taken {
        is_read[usize::from(*id)] = true;
    }
    for (old, own) in whole.id.iter_mut().zip(&all.id) {
        if is_read[usize::from(*own)] {
            *old = 0;
        }
    }
}

/// The pieces that can be letters. A number that touches its line stands free when the long lines are out; of what is cut so, only
/// pieces as large as a letter are taken, as the rest are ends of lines. Where `whole` has no number any more, a letter was read.
/// Behind them those that are as large as a letter and were taken for the barb of an arrow or the edge of a line: one of them can be a
/// digit all the same (beside.rs). And so can one that went whole as a line: a 1 of a size can be as long as a line beside small
/// letters. These have no number of their own.
pub fn letters(ink: &Ink, whole: &Pieces, cap: f64) -> Option<(Pieces, Vec<Piece>, Vec<Piece>)> {
    let mut free = ink.without_lines((LINE * cap) as usize);
    for (b, id) in free.b.iter_mut().zip(&whole.id) {
        *b &= u8::from(*id != 0);
    }
    let mut cut = free.pieces()?;
    drop(free);
    let mut from = vec![0_u16; cut.list.len() + 1];
    for (own, old) in cut.id.iter().zip(&whole.id) {
        from[usize::from(*own)] = *old;
    }
    // By its number, not by its place: the pieces of shaded pictures are out of the list.
    let mut pixels = vec![0; usize::from(u16::MAX) + 1];
    for o in &whole.list {
        pixels[usize::from(o.id)] = o.n;
    }
    let id = &cut.id;
    // 40 [1.575in] stands on its line with the brackets. There an n is a letter too, and so is a bracket.
    let brackets = cut.list.iter().filter(|p| is_bracket(p, cap)).count();
    let sizes = if brackets >= BRACKETS {
        0.65..1.45
    } else {
        0.8..1.25
    };
    let mut barbs = Vec::new();
    cut.list.retain(|p| {
        let same = pixels[usize::from(from[usize::from(p.id)])] == p.n;
        let [w, h] = [p.wide(), p.high()].map(|n| n as f64 / cap);
        let is_letter = |v: f64| sizes.contains(&v);
        // A point is small.
        if same || w.max(h) < 0.3 {
            return true;
        }
        let large = is_letter(w.max(h)) || is_letter(w.min(h));
        let barb = large && is_barb(ink, id, p);
        if barb {
            barbs.push(*p);
        }
        large && !barb
    });
    // What a pass before this one has read is no line.
    let mut gone = vec![false; usize::from(u16::MAX) + 1];
    whole.id.iter().for_each(|id| gone[usize::from(*id)] = true);
    for p in &cut.list {
        gone[usize::from(from[usize::from(p.id)])] = false;
    }
    let erased = whole.list.iter().filter(|p| gone[usize::from(p.id)]);
    let erased = erased.map(|p| Piece {
        id: beside::ERASED,
        ..*p
    });
    let erased = erased.collect();
    Some((cut, barbs, erased))
}

/// Higher than a capital, slim, and not one plain stroke.
fn is_bracket(p: &Piece, cap: f64) -> bool {
    let (w, h) = (p.wide() as f64, p.high() as f64);
    let (long, short) = (w.max(h) / cap, w.min(h) / cap);
    let share = p.n as f64 / (w * h);
    (1.22..1.5).contains(&long) && (0.15..0.42).contains(&short) && (0.25..0.75).contains(&share)
}

/// Is this left of an arrow or of a thick line that was taken out? It lies along that line, and it is one pixel thin
/// (the edge of the line) or narrows to one end (a barb). A 1 beside a line does neither.
fn is_barb(ink: &Ink, id: &[u16], p: &Piece) -> bool {
    let (w, h) = (p.wide(), p.high());
    if 10 * w.min(h) > 4 * w.max(h) {
        return false;
    }
    let at = |along: usize, across: usize| {
        if w > h {
            across * ink.w + along
        } else {
            along * ink.w + across
        }
    };
    let [[from, to], [low, high]] = if w > h {
        [[p.x0, p.x1], [p.y0, p.y1]]
    } else {
        [[p.y0, p.y1], [p.x0, p.x1]]
    };
    let beside = |c: usize| {
        let gone = |i: usize| ink.b.get(i) == Some(&1) && id[i] == 0;
        (from..=to).filter(|k| gone(at(*k, c))).count()
    };
    let touch = beside(low.saturating_sub(1)).max(beside(high + 1));
    let third = w.max(h) / 3;
    let mass = |a: usize, b: usize| {
        (a..=b)
            .flat_map(|k| (low..=high).map(move |c| (k, c)))
            .filter(|(k, c)| id[at(*k, *c)] == p.id)
            .count()
    };
    let (one, two) = (mass(from, from + third), mass(to - third, to));
    let is_edge = 10 * p.n <= 13 * w.max(h);
    2 * touch > w.max(h) && (is_edge || 100 * one.max(two) > 135 * one.min(two))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scan::signs::LEVEL;

    fn said(text: &str, cap: f64) -> Said {
        Said {
            text: text.into(),
            unsure: Vec::new(),
            way: LEVEL,
            at: [0.0; 2],
            long: 10.0,
            cap,
            ids: Vec::new(),
            ends: Vec::new(),
        }
    }

    #[test]
    fn the_numbers_say_which_letters_are_those_of_the_sizes() {
        let mut all: Vec<Said> = (0..40).map(|_| said("DEBURR", 10.0)).collect();
        all.push(said("2.", 10.0));
        all.extend(["100", "62.5", "Ø8"].map(|t| said(t, 23.0)));
        // Tolerances are no sizes, and there are two at each.
        all.extend((0..6).map(|_| said("+0.1", 10.0)));
        assert_eq!(height_of_sizes(&[10.0, 24.0], &all), Some(23.0));
        // Brackets are higher than the numbers in them.
        assert_eq!(height_of_sizes(&[18.0, 27.0], &all), Some(18.0));
        assert_eq!(height_of_sizes(&[10.0, 24.0], &all[..40]), Some(10.0));
        assert_eq!(height_of_sizes(&[], &[]), None);
    }

    #[test]
    fn one_digit_alone_is_sure_only_when_it_is_no_stroke_and_as_high_as_the_sizes() {
        let of = [("1", 20.0), ("8", 40.0), ("8", 20.0), ("18", 40.0)];
        let mut all = of.map(|(t, cap)| said(t, cap));
        doubt_odd(&mut all, 20.0);
        let asks = all.map(|s| !s.unsure.is_empty());
        assert_eq!(asks, [true, true, false, false]);
        // The last digit of the tolerance is lost.
        let mut all = ["90 ±0.", "90 ±0.2", "90."].map(|t| said(t, 20.0));
        doubt_odd(&mut all, 20.0);
        let asks = all.map(|s| !s.unsure.is_empty());
        assert_eq!(asks, [true, false, false]);
    }

    /// A stroke as long as a line goes whole, and it is told: it can be a 1 of larger letters. Not when it was read before.
    #[test]
    fn a_stroke_that_went_whole_is_told_once() {
        let (w, h) = (60, 60);
        let mut b = vec![0; w * h];
        (10..50).for_each(|y| b[y * w + 20..y * w + 23].fill(1));
        let ink = Ink { w, h, b };
        let mut whole = ink.pieces().unwrap();
        let told = |whole: &Pieces| letters(&ink, whole, 20.0).unwrap().2.len();
        assert_eq!(told(&whole), 1);
        whole.id.fill(0);
        assert_eq!(told(&whole), 0);
    }
}
