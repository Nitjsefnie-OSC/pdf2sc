//! Texts above each other: a fraction with its bar, and the two limits beside a size.
//! Provenance: port of `stack` and `barOf` in `web/page/read-limits.js` and of `zeros` in `web/page/read-level.js`, of this
//! repository. Not ported yet: which two numbers are the two limits of one size (#167); such numbers are told as a doubt.

use super::geometry::{Area, around, box_of, grown};
use super::ground::Ground;
use super::near::Near;
use super::run::{Run, over};
use super::scan::Scan;
use crate::shapes::Point;

/// A limit with its sign, or a 0 alone.
pub fn is_signed(text: &str) -> bool {
    let mut s = Scan::new(text);
    if s.any("+-").is_some() {
        s.space();
        return s.plain_number().is_some() && s.at_end();
    }
    is_nil(text)
}

fn is_nil(text: &str) -> bool {
    let rest = text.strip_prefix('0').unwrap_or(text);
    let zeros = rest.strip_prefix(['.', ',']).unwrap_or("");
    text == "0" || (!zeros.is_empty() && zeros.chars().all(|c| c == '0'))
}

/// Only a number, perhaps with its Ø.
fn is_plain(text: &str) -> bool {
    let mut s = Scan::new(text);
    if s.any("Ø").is_some() {
        s.space();
    }
    s.plain_number().is_some() && s.at_end()
}

fn whole_number(text: &str) -> Option<u64> {
    let digits = !text.is_empty() && text.chars().all(|c| c.is_ascii_digit());
    digits.then(|| text.parse().ok()).flatten()
}

fn sorted([a, b]: [Point; 2]) -> [Point; 2] {
    if b[0] < a[0] { [b, a] } else { [a, b] }
}

/// Does the line p-q touch or cross the level line a-b?
fn crosses([p, q]: [Point; 2], [a, b]: [Point; 2]) -> bool {
    let (low, high) = if p[1] < q[1] { (p, q) } else { (q, p) };
    if high[1] - low[1] < 0.5 || low[1] > a[1] + 0.8 || high[1] < a[1] - 0.8 {
        return false;
    }
    let part = ((a[1] - low[1]) / (high[1] - low[1])).clamp(0.0, 1.0);
    let x = low[0] + (high[0] - low[0]) * part;
    x > a[0] - 0.8 && x < b[0] + 0.8
}

/// Does another level line go on from an end of this one? Then it is no bar.
fn goes_on(ground: &Ground, r: &Run, bar: usize, [a, b]: [Point; 2]) -> bool {
    [a, b].iter().any(|end| {
        let here = grown(box_of(&[r.corner(end[0], end[1])]), 0.8);
        r.lines(ground, here).into_iter().any(|(i, l)| {
            let l = sorted(l);
            i != bar
                && l.iter().all(|p| (p[1] - end[1]).abs() < 0.3)
                && l[1][0] - l[0][0] > 0.8
                && ((l[0][0] - end[0]).abs() < 0.8 || (l[1][0] - end[0]).abs() < 0.8)
        })
    })
}

enum Bar {
    None,
    Clear,
    Crossed,
}

/// Is there the bar of a fraction between these two? Nothing touches or crosses a bar, and a dimension line goes to its
/// arrows and to other lines. Only an upright line through the middle of it, as a centre line, can also run over a fraction:
/// then a person looks.
fn bar_of(ground: &Ground, up: &Run, down: &Run) -> Bar {
    let (v0, v1) = (down.y + 0.5 * down.size, up.y + 0.1 * up.size);
    let (u0, u1) = (up.x0.min(down.x0), up.x1.max(down.x1));
    let mut found = Bar::None;
    let between = box_of(&[up.corner(u0, v0), up.corner(u1, v1)]);
    for (i, line) in up.lines(ground, between) {
        let [a, b] = sorted(line);
        let e = 0.3 * up.size;
        let fits = (a[1] - b[1]).abs() < 0.1
            && a[1] > v0
            && a[1] < v1
            && a[0] < u0 + e
            && b[0] > u1 - e
            && b[0] - a[0] < 2.0 * (u1 - u0) + up.size;
        let ends = ground.lines[i].ends;
        if !fits
            || ends
                .iter()
                .any(|p| !ground.heads.within(around(*p, 0.8)).is_empty())
        {
            continue;
        }
        let over: Vec<[Point; 2]> = up
            .lines(ground, grown(box_of(&ends), 0.8))
            .into_iter()
            .filter(|(k, l)| *k != i && crosses(*l, [a, b]))
            .map(|(_, l)| l)
            .collect();
        if over.is_empty() {
            return Bar::Clear;
        }
        let through = |[p, q]: &[Point; 2]| {
            (p[0] - q[0]).abs() < 0.3
                && p[0] > a[0] + 1.0
                && p[0] < b[0] - 1.0
                && p[1].max(q[1]) > up.y + up.size
                && p[1].min(q[1]) < down.y
        };
        if over.iter().all(through) && !goes_on(ground, up, i, [a, b]) {
            found = Bar::Crossed;
        }
    }
    found
}

fn place(r: &Run) -> Area {
    r.area(r.x0, r.x1, r.y, r.y + 0.7 * r.size)
}

struct Runs {
    all: Vec<Run>,
    gone: Vec<bool>,
    places: Near<usize>,
}

impl Runs {
    /// The others around a run, in its direction.
    fn close(&self, i: usize) -> Vec<usize> {
        let r = &self.all[i];
        let around = self.places.within(grown(place(r), 2.2 * r.size));
        around
            .into_iter()
            .filter(|k| *k != i && !self.gone[*k] && self.all[*k].same_way(r))
            .collect()
    }

    /// The number right before two texts above each other.
    fn host(&mut self, up: usize, down: usize, both: bool) -> Option<usize> {
        let (a, b) = (&self.all[up], &self.all[down]);
        let (em, x0) = (a.size, a.x0.min(b.x0));
        let mut before = self.close(up);
        before.extend(self.close(down));
        before.sort_unstable();
        before.dedup();
        before.retain(|h| {
            let o = &self.all[*h];
            *h != up && *h != down && !o.stacked && x0 - o.x1 > -0.3 * em && x0 - o.x1 < 1.2 * em
        });
        let level = |h: &usize, o: &Run| (self.all[*h].y - o.y).abs() < 0.12 * em;
        let middle =
            |h: &&usize| self.all[**h].y < a.y - 0.1 * em && self.all[**h].y > b.y + 0.1 * em;
        if let Some(h) = before.iter().find(middle) {
            return Some(*h);
        }
        // The size can also stand on the line of one of its limits (#61). With a number on both lines nobody knows whose they are.
        before.retain(|h| {
            let text = &self.all[*h].text;
            self.all[*h].has_digit() && !is_signed(text) && (level(h, a) || level(h, b))
        });
        let (true, [host]) = (both, &before[..]) else {
            return None;
        };
        let r = &mut self.all[*host];
        r.row = Some([r.y - 0.1 * r.size, r.y + 0.8 * r.size]);
        Some(*host)
    }

    /// Puts two texts above each other together: a fraction, or the limits of a size.
    fn put(&mut self, up: usize, down: usize, bar: &Bar) -> bool {
        let is_bar = !matches!(bar, Bar::None);
        let host = self.host(up, down, !is_bar);
        let ends_in_digit = |r: &Run| r.text.ends_with(|c: char| c.is_ascii_digit());
        if is_bar && host.is_some_and(|h| !ends_in_digit(&self.all[h])) {
            return false;
        }
        let (a, b) = (self.all[up].clone(), self.all[down].clone());
        let em = a.size;
        let (x0, x1) = (a.x0.min(b.x0), a.x1.max(b.x1));
        self.gone[down] = true;
        let target = host.unwrap_or(up);
        self.gone[up] |= host.is_some();
        let r = &mut self.all[target];
        if host.is_some() {
            r.from.extend(a.from);
        }
        r.from.extend(b.from);
        if is_bar {
            r.crossed = matches!(bar, Bar::Crossed);
            let fraction = format!("{}/{}", a.text, b.text);
            r.text = match host {
                Some(_) => format!("{} {fraction}", r.text),
                None => fraction,
            };
        } else if host.is_some() {
            r.limits = Some([a.text, b.text]);
        } else {
            // The number that they belong to stands farther away.
            r.text = format!("{} {}", a.text, b.text);
        }
        if host.is_none() {
            (r.x0, r.y) = (x0, (a.y + b.y) / 2.0);
        }
        (r.x1, r.low, r.high) = (x1, b.y - 0.1 * em, a.y + 0.8 * em);
        r.stacked = true;
        if is_bar || host.is_some() {
            self.behind(target, em);
        }
        true
    }

    /// What goes on right behind it belongs to it.
    fn behind(&mut self, target: usize, em: f64) {
        let r = &self.all[target];
        let next = self.close(target).into_iter().find(|n| {
            let n = &self.all[*n];
            (n.y - r.y).abs() < 0.12 * em && n.x0 - r.x1 > -0.3 * em && n.x0 - r.x1 < em
        });
        if let Some(n) = next.filter(|n| !self.all[*n].stacked) {
            self.gone[n] = true;
            let more = self.all[n].clone();
            let r = &mut self.all[target];
            r.text = format!("{} {}", r.text, more.text);
            r.x1 = more.x1;
            r.from.extend(more.from);
        }
    }
}

pub fn stack(all: Vec<Run>, ground: &Ground) -> Vec<Run> {
    let mut places = Near::new(&ground.work);
    for (i, r) in all.iter().enumerate() {
        places.add(i, place(r));
    }
    let gone = vec![false; all.len()];
    let mut runs = Runs { all, gone, places };
    for up in 0..runs.all.len() {
        let r = &runs.all[up];
        let signed = is_signed(&r.text);
        if runs.gone[up] || r.stacked || !(signed || is_plain(&r.text)) {
            continue;
        }
        // The nearest one first: of rows close together each keeps its own two limits.
        let mut below = runs.close(up);
        let far = |k: &usize| (runs.all[up].y - runs.all[*k].y).abs();
        below.sort_by(|a, b| far(a).total_cmp(&far(b)));
        for down in below {
            let (a, b) = (&runs.all[up], &runs.all[down]);
            let (em, away) = (a.size, a.y - b.y);
            let least = (a.x1 - a.x0).min(b.x1 - b.x0);
            if !(0.6 * em..=2.2 * em).contains(&away)
                || over(a, b) < 0.5 * least
                || (a.size - b.size).abs() > 0.2 * em
                || b.stacked
            {
                continue;
            }
            let both =
                signed && is_signed(&b.text) && [a, b].iter().any(|r| r.text.contains(['+', '-']));
            let bar = match (whole_number(&a.text), whole_number(&b.text)) {
                (Some(top), Some(bottom)) if top < bottom && away < 1.7 * em => {
                    bar_of(ground, a, b)
                }
                _ => Bar::None,
            };
            let is_bar = !matches!(bar, Bar::None);
            if (is_bar || (both && away <= 2.0 * em)) && runs.put(up, down, &bar) {
                break;
            }
            if !is_bar && !both && alike(&runs.all[up], &runs.all[down]) {
                let texts = [up, down].map(|i| runs.all[i].text.clone());
                let [first, second] = texts;
                runs.all[up].twin.get_or_insert(second);
                runs.all[down].twin.get_or_insert(first);
            }
        }
    }
    let kept = runs.all.into_iter().zip(runs.gone);
    let mut out: Vec<Run> = kept.filter(|(_, gone)| !gone).map(|(r, _)| r).collect();
    zeros(&mut out);
    out
}

/// Could these two be the upper and the lower limit of one size, by their texts?
fn alike(up: &Run, down: &Run) -> bool {
    let value = |r: &Run| {
        let number = r.text.trim_start_matches(['Ø', ' ']).replace(',', ".");
        number.contains('.').then(|| number.parse::<f64>().ok())?
    };
    let pair = value(up).zip(value(down));
    pair.is_some_and(|(a, b)| (a - b).abs() < 0.1 * a)
}

/// A 0 right above or below a limit is a limit too and never a size.
fn zeros(runs: &mut [Run]) {
    let has_limit = |r: &Run| {
        let mut before = None;
        let signed = r.text.chars().filter(|c| *c != ' ').any(|c| {
            let after = matches!(before, Some('+' | '-'));
            before = Some(c);
            after && (c.is_ascii_digit() || matches!(c, '.' | ','))
        });
        r.limits.is_some() || signed
    };
    let nil: Vec<usize> = (0..runs.len())
        .filter(|i| is_nil(&runs[*i].text) && !runs[*i].stacked)
        .filter(|i| {
            let r = &runs[*i];
            runs.iter().any(|o| {
                let away = (o.y - r.y).abs();
                away > 0.5 * r.size
                    && away < 2.2 * r.size
                    && over(o, r) > 0.0
                    && o.same_way(r)
                    && has_limit(o)
            })
        })
        .collect();
    for i in nil {
        runs[i].nil = true;
    }
}
