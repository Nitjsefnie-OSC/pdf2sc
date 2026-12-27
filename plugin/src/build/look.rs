//! Does the built part look like its drawing? SolidCraft draws the part once more, in the views of the sheet,
//! and every line of the one has to lie on a line of the other over its whole length: seen on seen, hidden
//! on hidden, a middle line along its own round. And both ends of every size have to be there, that far
//! apart. The page's points are used to compare, never for a size.
//! Provenance: original code, the same rules as tools/roundtrip/looks.py of this repository; plane geometry.

use super::look_thread::{as_built, in_place, reach};
use super::page::{Arc, Line, P, View, dist, near};
use super::places::AGREE;
use super::sheet::{Lines, Marked, Sheet};
use super::sides::{place_on, runs, toward, upward};
use serde_json::{Value, json};
use std::f64::consts::TAU;

/// Points: two lines at one place.
const NEAR: f64 = 0.7;
/// Points from one place that is looked at to the next.
const STEP: f64 = 1.5;
/// Points at both ends of a line that are not looked at.
const ENDS: f64 = 1.2;
/// Points that a middle line goes on past its round: 2 mm on a sheet.
const BEYOND: f64 = 7.0;

/// How far a point is from a straight line with two ends.
fn beside(p: P, (a, b): &Line) -> f64 {
    let way = [b[0] - a[0], b[1] - a[1]];
    let square = way[0] * way[0] + way[1] * way[1];
    let t = ((p[0] - a[0]) * way[0] + (p[1] - a[1]) * way[1]) / square;
    let t = t.clamp(0.0, 1.0);
    dist(p, [a[0] + way[0] * t, a[1] + way[1] * t])
}

fn on_arc(p: P, c: &Arc) -> bool {
    let slack = NEAR / c.radius;
    let angle = (p[1] - c.centre[1]).atan2(p[0] - c.centre[0]);
    c.whole() || (angle - c.from + slack).rem_euclid(TAU) < c.sweep + 2.0 * slack
}

/// Shares of a line of this length: its middle, or places between its ends.
fn steps(long: f64) -> Vec<f64> {
    if long <= 2.0 * ENDS + STEP {
        return if long > ENDS { vec![0.5] } else { Vec::new() };
    }
    let n = ((long - 2.0 * ENDS) / STEP).ceil() as u32;
    let share = |i| (ENDS + (long - 2.0 * ENDS) * f64::from(i) / f64::from(n)) / long;
    (0..=n).map(share).collect()
}

impl Lines {
    fn has(&self, p: P) -> bool {
        self.lines.iter().any(|l| beside(p, l) < NEAR)
            || self
                .arcs
                .iter()
                .any(|c| (dist(p, c.centre) - c.radius).abs() < NEAR && on_arc(p, c))
    }

    /// Whether all places on these lines, but none near an end, are on one of the others.
    fn all_on(&self, others: &[&Lines]) -> bool {
        let on = |p: P| others.iter().any(|o| o.has(p));
        let straight = |(a, b): &Line| {
            let at = |t: f64| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
            steps(dist(*a, *b)).into_iter().all(|t| on(at(t)))
        };
        let round = |c: &Arc| {
            let all = steps(c.radius * c.sweep).into_iter();
            all.map(|t| c.at(c.sweep * t)).all(on)
        };
        self.lines.iter().all(straight) && self.arcs.iter().all(round)
    }
}

/// The lines of one view of the built part, in points of the page.
struct Built {
    view: View,
    middle: P,
    at: P,
    scale: f64,
    seen: Lines,
    hidden: Lines,
    /// Where a round runs into a side without a bend. A sheet may leave such a line out.
    smooth: Lines,
    smooth_hidden: Lines,
    /// mm along the paper's x and y: where a line ends, or a round has its middle or its side.
    places: [Vec<f64>; 2],
    /// (middle in mm, radius in mm)
    rounds: Vec<(P, f64)>,
}

fn pair(v: &Value) -> Option<P> {
    Some([v.get(0)?.as_f64()?, v.get(1)?.as_f64()?])
}

/// The box of a snapshot in mm: its least and its greatest place.
fn boundary(shot: &Value) -> Option<[P; 2]> {
    let b = shot.get("boundary_mm")?;
    Some([pair(b.get("min")?)?, pair(b.get("max")?)?])
}

impl Built {
    fn new(shot: &Value, view: View, scale: f64) -> Option<Self> {
        let [low, high] = boundary(shot)?;
        let mut out = Built {
            middle: [(low[0] + high[0]) / 2.0, (low[1] + high[1]) / 2.0],
            at: [(view.x0 + view.x1) / 2.0, (view.y0 + view.y1) / 2.0],
            scale,
            view,
            seen: Lines::default(),
            hidden: Lines::default(),
            smooth: Lines::default(),
            smooth_hidden: Lines::default(),
            places: Default::default(),
            rounds: Vec::new(),
        };
        for line in shot.get("lines")?.as_array()? {
            let source = line.get("source");
            let tangent = source
                .and_then(|s| s.get("tangent"))
                .and_then(Value::as_bool);
            for piece in line.get("pieces")?.as_array()? {
                let seen = piece.get("visibility")?.as_str()? == "visible";
                for step in piece.get("path")?.as_array()? {
                    out.add(step, seen, tangent == Some(true))?;
                }
            }
        }
        Some(out)
    }

    fn place(&self, p: P) -> P {
        [
            self.at[0] + (p[0] - self.middle[0]) * self.scale,
            self.at[1] - (p[1] - self.middle[1]) * self.scale,
        ]
    }

    fn add(&mut self, step: &Value, seen: bool, tangent: bool) -> Option<()> {
        let (mut line, mut arc) = (None, None);
        if step.get("type")?.as_str()? == "line" {
            let (a, b) = (pair(step.get("a")?)?, pair(step.get("b")?)?);
            let on_page = (self.place(a), self.place(b));
            line = (dist(on_page.0, on_page.1) > 0.05).then_some(on_page);
            for k in 0..2 {
                self.places[k].extend([a[k], b[k]]);
            }
        } else {
            let number = |key: &str| step.get(key).and_then(Value::as_f64);
            let (centre, r) = (pair(step.get("center")?)?, number("radius")?);
            let (start, sweep) = (number("start")?, number("sweep")?);
            // The page's y goes down, so the way round changes.
            arc = Some(Arc {
                centre: self.place(centre),
                radius: r * self.scale,
                from: -start.min(start + sweep) - sweep.abs(),
                sweep: sweep.abs(),
                id: 0,
            });
            self.rounds.push((centre, r));
            for (all, c) in self.places.iter_mut().zip(centre) {
                all.extend([c - r, c, c + r]);
            }
        }
        let into = match (seen, tangent) {
            (true, false) => &mut self.seen,
            (false, false) => &mut self.hidden,
            (true, true) => &mut self.smooth,
            (false, true) => &mut self.smooth_hidden,
        };
        into.lines.extend(line);
        into.arcs.extend(arc);
        Some(())
    }

    fn any(&self, p: P) -> bool {
        let all = [&self.seen, &self.hidden, &self.smooth, &self.smooth_hidden];
        all.iter().any(|l| l.has(p))
    }

    /// Are there two places along the paper's k, at these ends of a size, that are as far apart as it says?
    fn apart(&self, k: usize, ends: [f64; 2], value: f64) -> bool {
        let at = |e: f64| -> Vec<f64> {
            let there = |v: &&f64| near(self.place([**v, **v])[k], e, 0.9);
            self.places[k].iter().filter(there).copied().collect()
        };
        let (from, to) = (at(ends[0]), at(ends[1]));
        let fits = |a: f64, b: f64| ((a - b).abs() - value).abs() <= 1.5 * AGREE;
        from.iter().any(|a| to.iter().any(|b| fits(*a, *b)))
    }

    /// Is this the middle line that runs through the middles of three holes or more?
    fn pitch(&self, c: &Arc) -> bool {
        let mut spots: Vec<P> = Vec::new();
        for (o, _) in &self.rounds {
            if spots.iter().all(|s| dist(*s, *o) > 0.01) {
                spots.push(*o);
            }
        }
        let on = |o: &&P| {
            near(
                dist(c.centre, self.place(**o)),
                c.radius,
                super::page::TOUCH,
            )
        };
        spots.iter().filter(on).count() >= 3
    }
}

/// Does the middle line belong to a round of the built part, and end where that ends? Either it goes through
/// the middle of a circle, or it runs between the two sides of a round that another view shows as a circle.
/// `thread`: how far the thread at a place of the page goes.
fn on_middle(
    line: &Line,
    part: &Built,
    all: &[Built],
    side: bool,
    thread: impl Fn(P) -> f64,
) -> bool {
    let (a, b) = *line;
    let long = dist(a, b);
    let across =
        |c: P| ((c[0] - a[0]) * (b[1] - a[1]) - (c[1] - a[1]) * (b[0] - a[0])).abs() / long;
    let through = |(c, r): &(P, f64)| {
        let c = part.place(*c);
        let far = thread(c).max(r * part.scale) + BEYOND;
        across(c) < NEAR && dist(a, c) < far && dist(b, c) < far
    };
    let v = &part.view;
    let axis = side && near(a[1], b[1], 0.1) && near(a[1], (v.y0 + v.y1) / 2.0, 0.6);
    if axis || part.rounds.iter().any(through) {
        return true;
    }
    let Some(k) = (0..2).find(|k| near(a[*k], b[*k], 0.05)) else {
        return false;
    };
    let (axis, at) = place_on(v, k, a[k]);
    let along = runs(v.role)[1 - k].0;
    let mut walls: Vec<f64> = Vec::new();
    for other in all.iter().filter(|o| toward(o.view.role).0 == along) {
        let j = usize::from(runs(other.view.role)[0].0 != axis);
        for (c, r) in &other.rounds {
            let wall = r * part.scale;
            let here = place_on(&other.view, j, other.place(*c)[j]).1;
            if near(here, at, 0.6) && walls.iter().all(|w| (w - wall).abs() > 0.01) {
                walls.push(wall);
            }
        }
    }
    let shift = |p: P, off: f64, on: f64| {
        if k == 0 {
            [p[0] + off, p[1] + on]
        } else {
            [p[0] + on, p[1] + off]
        }
    };
    let by_wall = |p: P, r: f64| {
        let along = -(BEYOND as i32)..=BEYOND as i32;
        along.into_iter().any(|on| {
            [r, -r]
                .iter()
                .any(|s| part.any(shift(p, *s, f64::from(on))))
        })
    };
    // A counterbored hole has one wall and then another.
    let at = |t: f64| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
    let beside = |t: f64| walls.iter().any(|r| by_wall(at(t), *r));
    steps(long).into_iter().all(beside)
}

/// Where in the design the part is built: in the active component.
#[derive(Default)]
pub struct Place {
    /// The placements from the top of the design to the active component.
    pub path: Vec<u64>,
    /// The bodies that are in it already.
    pub bodies: Vec<String>,
    /// The placements of other components in it.
    pub children: Vec<u64>,
}

/// How SolidCraft is asked for each view: only the part itself is to be seen, nothing else of the design.
pub fn questions(sheet: &Sheet, place: &Place) -> Vec<Value> {
    let body = |b: &String| json!({"path": place.path, "body": b});
    let bodies: Vec<Value> = place.bodies.iter().map(body).collect();
    let under = |id: &u64| [place.path.as_slice(), &[*id]].concat();
    let children: Vec<Vec<u64>> = place.children.iter().map(under).collect();
    let unit = |axis: usize, sign: f64| {
        let mut out = [0.0; 3];
        out[axis] = sign;
        out
    };
    sheet
        .views
        .iter()
        .map(|v| {
            let role = v.view().role;
            let (axis, sign) = toward(role);
            json!({
                "view": {"direction": unit(axis, -sign), "up": unit(runs(role)[1].0, upward(role, 1))},
                "scale": "1:1", "visual_style": "visible_hidden", "tangent_edges": "show",
                "source": {"occurrences": [place.path]}, "hide_bodies": bodies, "hide": children,
            })
        })
        .collect()
}

/// What is not as on the drawing, in words with `{3}` for size 3. `shots`: the answers to `questions`.
pub fn unlike(sheet: &Sheet, shots: &[Value]) -> Result<(), String> {
    let strange = || "SolidCraft's picture of the part cannot be read".to_string();
    let mut sizes = Vec::new();
    for (v, shot) in sheet.views.iter().zip(shots) {
        let [low, high] = boundary(shot).ok_or_else(strange)?;
        let on_page = v.view().size();
        sizes.extend([0, 1].map(|k| (on_page[k], high[k] - low[k])));
    }
    let most = |of: fn(&(f64, f64)) -> f64| sizes.iter().map(of).fold(0.0, f64::max);
    let scale = most(|s| s.0) / most(|s| s.1);
    if !sizes.iter().all(|(p, m)| near(*p, m * scale, 1.5)) {
        return Err("a view is larger or smaller than on the drawing".into());
    }
    in_place(sheet, scale)?;
    let built = sheet
        .views
        .iter()
        .zip(shots)
        .map(|(v, shot)| Built::new(shot, v.view(), scale).ok_or_else(strange))
        .collect::<Result<Vec<_>, _>>()?;
    // Lengths first: a hole at a wrong place comes from one of them.
    let is_length = |m: &&Marked| matches!(m, Marked::Length(..));
    let (lengths, rounds): (Vec<_>, Vec<_>) = sheet.sizes.iter().partition(is_length);
    for size in lengths.into_iter().chain(rounds) {
        let (size, fits) = match size {
            Marked::Length(size, value, k, ends) => {
                (size, built.iter().any(|b| b.apart(*k, *ends, *value)))
            }
            Marked::Round(size, radius, centre, _) => {
                let is = |b: &Built, (o, r): &(P, f64)| {
                    dist(b.place(*o), *centre) < 1.5 && (r - radius).abs() <= AGREE
                };
                let any = built.iter().any(|b| b.rounds.iter().any(|o| is(b, o)));
                (size, any)
            }
            // flat.rs has compared it.
            Marked::Thick(..) => continue,
        };
        if !fits {
            return Err(format!(
                "the size {{{size}}} does not fit the place where it is marked"
            ));
        }
    }
    // The sheet of a turned part may have no hidden lines at all: each diameter has its size in the side view.
    let none = |l: &Lines| l.lines.is_empty() && l.arcs.is_empty();
    let bare = sheet.side.is_some() && sheet.views.iter().all(|v| none(&v.hidden));
    for (i, (part, on)) in built.iter().zip(&sheet.views).enumerate() {
        let (side, where_) = (sheet.side == Some(i), part.view.called());
        let wrong = |what: &str| Err(format!("{where_} {what}"));
        let moved = |lines: &Lines, own: [&Lines; 2]| {
            let there = |l: &Line| {
                let one = Lines {
                    lines: vec![*l],
                    arcs: Vec::new(),
                };
                one.all_on(&own)
            };
            as_built(lines, &part.view, sheet, scale, there)
        };
        let seen = moved(&on.seen, [&part.seen, &part.smooth]);
        let hidden = moved(&on.hidden, [&part.hidden, &part.smooth_hidden]);
        if !seen.all_on(&[&part.seen, &part.smooth]) {
            return wrong("has a line on the drawing that the part does not have");
        }
        if !part.seen.all_on(&[&seen]) {
            return wrong("lacks a line of the part");
        }
        if !hidden.all_on(&[&part.hidden, &part.smooth_hidden]) {
            return wrong("has a hidden line on the drawing that the part does not have");
        }
        let cut = sheet.section.is_some_and(|s| s.view == i);
        if !bare && !cut && !part.hidden.all_on(&[&hidden]) {
            return wrong(if none(&on.hidden) {
                "shows no hidden lines, and the part has some there: without them the builder cannot check what it makes"
            } else {
                "lacks a hidden line of the part"
            });
        }
        let middles = &on.middles;
        let thread = |at: P| reach(sheet, i, at, scale);
        if !middles
            .lines
            .iter()
            .all(|l| on_middle(l, part, &built, side, thread))
            || !middles.arcs.iter().all(|c| part.pitch(c))
        {
            return wrong("has a middle line where the part has no round");
        }
    }
    Ok(())
}
