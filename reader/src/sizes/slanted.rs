//! A fraction as many CAD programs set it (#49): two numbers in small letters, the first one raised, with a slanted line between
//! them, and often its whole number right before it, in full size or as large as they are.
//! Provenance: port of `web/page/read-slanted.js`, of this repository.

use super::geometry::{Area, grown};
use super::ground::Ground;
use super::levels::DIGITS;
use super::near::Near;
use super::run::Run;
use crate::shapes::Point;

/// With one of these beside it a number is no whole one.
const GOES_ON: [char; 4] = ['.', ',', '/', '\u{2044}'];

/// The number under the line. A file can hold more in one text with it: 4 - 7 UNC 2B, or 2".
fn under(text: &str) -> Option<&str> {
    let rest = text.trim_start_matches(|c: char| c.is_ascii_digit());
    let number = &text[..text.len() - rest.len()];
    (!number.is_empty() && !rest.starts_with(GOES_ON)).then_some(number)
}

/// Does it end with a whole number? 1.5 and 1/2 are none.
fn ends_whole(text: &str) -> bool {
    let before = text.trim_end_matches(|c: char| c.is_ascii_digit());
    before.len() < text.len() && !before.ends_with(GOES_ON)
}

fn value(number: &str) -> f64 {
    number.parse().unwrap_or(f64::NAN)
}

fn place(r: &Run) -> Area {
    r.area(r.x0, r.x1, r.y, r.y + DIGITS * r.size)
}

/// Does a line run through the box from `low` to `high`, not only along it?
fn runs_through([a, b]: [Point; 2], low: Point, high: Point) -> bool {
    let (mut from, mut to) = (0.0_f64, 1.0_f64);
    for i in [0, 1] {
        let d = b[i] - a[i];
        if d == 0.0 {
            if a[i] < low[i] || a[i] > high[i] {
                return false;
            }
            continue;
        }
        let (s, t) = ((low[i] - a[i]) / d, (high[i] - a[i]) / d);
        from = from.max(s.min(t));
        to = to.min(s.max(t));
    }
    from < to
}

/// Is there the slanted line of a fraction between these two, and does another line run through the fraction too?
fn slash_of(ground: &Ground, up: &Run, down: &Run, number: &str) -> Option<bool> {
    let em = up.size;
    let top = up.y + DIGITS * em;
    let end = down.x0 + 0.6 * em * number.len() as f64;
    let is_slash = |(i, [a, b]): &(usize, [Point; 2])| {
        let (high, wide) = (b[1] - a[1], b[0] - a[0]);
        let at = |y: f64| a[0] + wide * (y - a[1]) / high;
        // It leans to the right, with the first number on its left and the second one on its right. A blank can be behind the
        // first.
        high > 0.7 * (top - down.y)
            && (a[1] - down.y).abs() <= 0.6 * em
            && (b[1] - top).abs() <= 0.6 * em
            && wide > 0.1 * high
            && wide < 1.5 * high
            && at(up.y + 0.36 * em) > up.x1 - 0.5 * em
            && at(down.y + 0.36 * em) < down.x0 + 0.3 * em
            && !ground.lines[*i].dash
            && !ground.outlined(*i)
    };
    let lines = up.lines(ground, up.area(up.x0, end, down.y, top));
    let upward = |(i, [a, b]): (usize, [Point; 2])| (i, if b[1] < a[1] { [b, a] } else { [a, b] });
    let (slashes, others): (Vec<_>, Vec<_>) = lines.into_iter().map(upward).partition(is_slash);
    let e = 0.15 * em;
    let (low, high) = ([up.x0 + e, down.y + e], [end - e, top - e]);
    (!slashes.is_empty()).then(|| others.iter().any(|(_, l)| runs_through(*l, low, high)))
}

/// What stands around the raised number `up` as a fraction does.
struct Fraction {
    down: usize,
    host: Option<usize>,
    crossed: bool,
}

fn fraction_of(
    ground: &Ground,
    runs: &[Run],
    around: &[usize],
    up: &Run,
    top: f64,
) -> Option<Fraction> {
    let em = up.size;
    let mut low = around.iter().filter_map(|k| {
        let r = &runs[*k];
        let number = under(&r.text)?;
        let (lift, gap) = ((up.y - r.y) / em, (r.x0 - up.x1) / em);
        let fits = top < value(number)
            && (r.size - em).abs() <= 0.2 * em
            && (0.3..=1.3).contains(&lift)
            && (-0.5..=1.0).contains(&gap);
        let crossed = fits.then(|| slash_of(ground, up, r, number)).flatten()?;
        Some((*k, crossed))
    });
    let (Some((down, crossed)), None) = (low.next(), low.next()) else {
        return None;
    };
    let is_before = |k: &&usize| {
        let h = &runs[**k];
        let gap = (up.x0 - h.x1) / h.size;
        **k != down
            && h.size > 0.95 * em
            && (h.y - runs[down].y).abs() < 0.15 * h.size
            && gap > -0.2
            && gap < 0.6
            && h.text.ends_with(|c: char| c.is_ascii_digit())
    };
    let before: Vec<usize> = around.iter().filter(is_before).copied().collect();
    // Nobody knows what a fraction behind 1.5 or 1/2 belongs to.
    let is_clear = before.len() < 2 && before.iter().all(|h| ends_whole(&runs[*h].text));
    is_clear.then(|| Fraction {
        down,
        host: before.first().copied(),
        crossed,
    })
}

/// A number before such a fraction that is not taken as its whole part stays by itself: 1 and 1/4 are never 11/4.
pub fn stays_apart(last: &Run, r: &Run) -> bool {
    let is_digit = |c: char| c.is_ascii_digit();
    let behind = r.text.trim_start_matches(is_digit);
    r.from.len() > 1 && behind.starts_with('/') && last.text.ends_with(is_digit)
}

/// The runs of one direction, with each such fraction as one run on the line of its whole number.
pub fn slanted(mut runs: Vec<Run>, ground: &mut Ground) -> Vec<Run> {
    let is_number = |r: &Run| r.text.bytes().all(|c| c.is_ascii_digit()) && !r.text.is_empty();
    let raised: Vec<usize> = (0..runs.len()).filter(|i| is_number(&runs[*i])).collect();
    if raised.is_empty() {
        return runs;
    }
    let mut places = Near::new(&ground.work);
    for (i, r) in runs.iter().enumerate() {
        places.add(i, place(r));
    }
    let mut gone = vec![false; runs.len()];
    for i in raised {
        if gone[i] {
            continue;
        }
        let up = runs[i].clone();
        let mut around = places.within(grown(place(&up), 1.5 * up.size));
        around.retain(|k| *k != i && !gone[*k]);
        let found = fraction_of(ground, &runs, &around, &up, value(&up.text));
        let Some(Fraction {
            down,
            host,
            crossed,
        }) = found
        else {
            continue;
        };
        let low = runs[down].clone();
        // Its number is small because it is the lower one of a fraction: that is no other text (`Text::is_mixed`).
        for t in &low.from {
            let parts = &mut ground.texts[*t].parts;
            if parts.first().map(|p| p.text.trim()) == under(&low.text) {
                parts.remove(0);
            }
        }
        gone[down] = true;
        gone[i] = host.is_some();
        let r = &mut runs[host.unwrap_or(i)];
        let fraction = format!("{}/{}", up.text, low.text);
        if host.is_some() {
            r.text = format!("{} {fraction}", r.text);
            r.from.extend(up.from);
        } else {
            // Alone it is as high as a number in full size.
            r.text = fraction;
            r.size = up.size + (up.y - low.y) / DIGITS;
            r.y = low.y;
            (r.low, r.high) = (r.y - 0.1 * r.size, r.y + 0.8 * r.size);
        }
        r.from.extend(low.from);
        r.x1 = low.x1;
        r.crossed = crossed;
        r.pieces.clear();
    }
    let kept = runs.into_iter().zip(gone);
    kept.filter(|(_, gone)| !gone).map(|(r, _)| r).collect()
}
