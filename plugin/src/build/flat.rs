//! A flat part from one outline of straight edges and its thickness, which no view shows: the person has said it on the web
//! page (#31). The corners follow from the sizes; the page's points only say which edge a size belongs to.
//! Provenance: original code; the file is that of web/page/flat-file.js of this repository, after docs/format.md.

use super::given::Turn;
use super::net::{Known, Net, ONE, Tie};
use super::num::Num;
use super::page::{Group, Line, P, Role, View, bounds, dist};
use super::places::AGREE;
use super::sheet::{Marked, Sheet};
use super::steps::{Cut, How, Script};
use super::{Draft, Given, Res, corners::Side, stop};
use crate::file::{About, Dimension, File, Kind};

/// What the web page calls the size that no view shows.
const THICKNESS: &str = "thickness";
/// More corners than the web page reads.
const MOST: usize = 60;
/// How long the longer side of the part is in the record that the built one is compared with, in points of a page.
const SHOWN: f64 = 500.0;

pub struct Flat {
    pub draft: Draft,
    pub sheet: Sheet,
    pub sizes: Vec<Given>,
    /// What the person should compare, because the picture shows something else.
    pub over: Vec<String>,
}

fn is_thickness(d: &Dimension) -> bool {
    let name = d.name.as_deref().unwrap_or("").trim();
    d.kind == Kind::Length && d.points.is_empty() && name.eq_ignore_ascii_case(THICKNESS)
}

/// Whether the file is one of a flat part: it says how thick it is, and has the lines of one kind only.
pub fn is_flat(file: &File, groups: &[Group]) -> bool {
    file.dimensions.iter().filter(|d| is_thickness(d)).count() == 1
        && matches!(groups, [one] if one.arcs.is_empty())
}

/// The corners, when the lines are one closed way of straight edges.
fn corners_of(group: &Group) -> Option<Vec<P>> {
    let n = group.lines.len();
    let follows = |i: usize| dist(group.lines[i].1, group.lines[(i + 1) % n].0) < ONE;
    let long = |l: &Line| dist(l.0, l.1) > ONE;
    let one = (3..=MOST).contains(&n) && (0..n).all(follows) && group.lines.iter().all(long);
    one.then(|| group.lines.iter().map(|l| l.0).collect())
}

/// Half of the last decimal that the drawing uses, in mm or degrees.
fn slack(file: &File, angle: bool) -> f64 {
    let decimals = |d: &Dimension| {
        let text = d.text.as_deref().unwrap_or("");
        let after = text.split_once('.').map_or("", |(_, after)| after);
        after.chars().take_while(char::is_ascii_digit).count()
    };
    let mine = |d: &&Dimension| (d.kind == Kind::Angle) == angle && d.kind != Kind::Note;
    let placed = file.dimensions.iter().filter(|d| !d.points.is_empty());
    let most = placed.filter(mine).map(decimals).max().unwrap_or(0);
    let factor = file.drawing.unit.map_or(1.0, |u| u.factor());
    let (least, factor) = if angle { (0, 1.0) } else { (1, factor) };
    0.5 * factor * 10_f64.powi(-(most.max(least) as i32))
}

fn given(file: &File, turn: &Turn) -> Res<Vec<Given>> {
    let Some(unit) = file.drawing.unit else {
        return Err(stop("a drawing without a unit", ""));
    };
    let mut out = Vec::new();
    for (size, d) in file.dimensions.iter().enumerate() {
        let refuse = |rule: &str| Err(stop(rule, &format!("{{{size}}}")));
        if d.kind == Kind::Note {
            if d.about == Some(About::Depth) {
                return refuse("a depth that belongs to no hole");
            }
            continue;
        }
        if matches!(d.kind, Kind::Diameter | Kind::Radius) {
            return refuse("a round on a part with straight edges only");
        }
        let Some(value) = d.value else {
            return refuse("a size without a number");
        };
        if !d.confirmed {
            return refuse("a size that nobody has confirmed");
        }
        if d.points.is_empty() && !is_thickness(d) {
            return refuse("a size without a place on the drawing");
        }
        if d.count > 1.0 {
            return refuse("a size that stands for more than one place");
        }
        let angle = d.kind == Kind::Angle;
        out.push(Given {
            size,
            kind: d.kind,
            value: value * if angle { 1.0 } else { unit.factor() },
            through: false,
            other: d.words.as_ref().filter(|w| !w.trim().is_empty()).cloned(),
            count: 1,
            points: d.points.iter().map(|p| turn.at(*p)).collect(),
            depth: None,
        });
    }
    Ok(out)
}

/// Whether two edges that are no neighbors touch: such an outline is no part.
fn crossed(all: &[P]) -> bool {
    let n = all.len();
    let side = |p: P, q: P, r: P| {
        let cross = (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
        if cross.abs() < 1e-9 {
            0
        } else {
            cross.signum() as i32
        }
    };
    let touch = |i: usize, k: usize| {
        let [a, b, c, d] = [i, (i + 1) % n, k, (k + 1) % n].map(|x| all[x]);
        side(a, b, c) != side(a, b, d) && side(c, d, a) != side(c, d, b)
    };
    (0..n).any(|i| (i + 2..n).any(|k| (i, k) != (0, n - 1) && touch(i, k)))
}

/// How far the corners of the picture are from the true ones, in mm; none when that is little.
fn unlike(net: &Net, truth: &[P], per_mm: f64) -> Option<f64> {
    let off = |k: usize| -> Vec<f64> {
        let sign = if k == 0 { 1.0 } else { -1.0 };
        let both = truth.iter().zip(&net.corners);
        both.map(|(t, p)| t[k] * sign * per_mm - p[k]).collect()
    };
    let mut worst = 0.0_f64;
    for all in [off(0), off(1)] {
        let low = all.iter().copied().fold(f64::INFINITY, f64::min);
        let high = all.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        worst = worst.max((high - low) / 2.0);
    }
    let [x0, y0, x1, y1] = bounds(&net.corners);
    (worst > (0.008 * (x1 - x0).max(y1 - y0)).max(3.0)).then(|| worst / per_mm)
}

pub fn flat(file: &File, groups: &[Group], turn: &Turn, per_mm: Option<f64>) -> Res<Flat> {
    let sizes = given(file, turn)?;
    let Some(corners) = groups.first().and_then(corners_of) else {
        return Err(stop(
            "an outline that is not one closed line of straight edges",
            "",
        ));
    };
    let mut net = Net::new(corners);
    let mut ties: Vec<(Tie, Known)> = Vec::new();
    let mut named: Vec<usize> = Vec::new();
    let mut thick = None;
    for s in &sizes {
        if s.points.is_empty() {
            thick = Some(s);
            continue;
        }
        let tie = net.tie(&s.points);
        let mut tie = tie.ok_or_else(|| stop("a size that ends at no edge", &s.name()))?;
        // The file does not say from which arm to which an angle goes: its number does.
        if let Tie::Angle(i, k, sweep) = tie {
            let back = 360.0 - sweep;
            if (back - s.value).abs() < (sweep - s.value).abs() {
                tie = Tie::Angle(k, i, back);
            }
        }
        let slack = slack(file, s.kind == Kind::Angle);
        ties.push((
            tie,
            Known {
                num: s.num(),
                slack,
            },
        ));
        named.push(s.size);
    }
    let thick = thick.ok_or_else(|| stop("a flat part without a thickness", ""))?;
    net.follow(&ties);
    let places = net.places().map_err(|(corner, k)| {
        let way = ["from left to right", "up and down"][k];
        let about = format!("corner {} of {}, {way}", corner + 1, net.corners.len());
        stop("a corner without a size", &about)
    })?;
    let truth: Vec<P> = places.iter().map(|p| [p[0].value, p[1].value]).collect();
    // Every size has to be true in the part, also those that the corners do not go by.
    for ((tie, known), size) in ties.iter().zip(&named) {
        let off = (net.measured(tie, &truth) - known.num.value).abs();
        if off > known.slack + net.slack(tie) + AGREE {
            let sign = if matches!(tie, Tie::Angle(..)) {
                "degrees"
            } else {
                "mm"
            };
            let by = crate::measure::tidy(off, 3);
            let about = format!("{{{size}}} is {by} {sign} off from what the others say");
            return Err(stop("sizes that do not add up", &about));
        }
    }
    if crossed(&truth) {
        return Err(stop("sizes with which the edges would cross", ""));
    }
    let over = per_mm.and_then(|by| unlike(&net, &truth, by));
    let over = over.map(|by| {
        let by = crate::measure::tidy(by, 1);
        format!("the picture of the outline, which is up to {by} mm off from what the sizes say (is one of them wrong, or is it not drawn to scale?)")
    });

    let mut script = Script::default();
    let n = places.len();
    let side = |i: usize| Side::Line(places[i].clone(), places[(i + 1) % n].clone());
    let sides: Vec<Side> = (0..n).map(side).collect();
    let up = Cut::Between([Num::zero(), thick.num()]);
    script.extrude(Role::Front, &sides, &up, How::New, "flat outline");
    let mut draft = Draft::new("flat plate");
    let far = |k: usize| {
        let most = places
            .iter()
            .max_by(|a, b| a[k].value.total_cmp(&b[k].value));
        most.map_or(String::new(), |p| p[k].text())
    };
    draft.will.push(format!(
        "a flat plate of {} x {} x {{{}}} (left to right, up, thick), from the outline with {n} corners",
        far(0),
        far(1),
        thick.size
    ));
    draft.steps = script.steps;
    draft.roles.insert(thick.size, THICKNESS.into());
    Ok(Flat {
        draft,
        sheet: shown(&net, &truth, &ties, &named, thick),
        over: over.into_iter().collect(),
        sizes,
    })
}

/// What the built part is compared with: the outline as the sizes make it, and each size along the paper at its two ends.
fn shown(net: &Net, truth: &[P], ties: &[(Tie, Known)], named: &[usize], thick: &Given) -> Sheet {
    let [x0, y0, x1, y1] = bounds(truth);
    let by = SHOWN / (x1 - x0).max(y1 - y0);
    let at: Vec<P> = truth.iter().map(|p| [p[0] * by, -p[1] * by]).collect();
    let n = at.len();
    let view = View::new((0..n).map(|i| (at[i], at[(i + 1) % n])).collect(), &[]);
    let mut sizes = vec![Marked::Thick(thick.size, thick.value)];
    for ((tie, _), size) in ties.iter().zip(named) {
        if let Tie::Level(k, from, to) = *tie {
            let ends = [from, to].map(|l| net.corner_on(k, l)).map(|c| at[c][k]);
            sizes.push(Marked::Length(*size, net.measured(tie, truth), k, ends));
        }
    }
    let mut sheet = Sheet::new(&[], vec![view], &[], None, false, false);
    sheet.sizes = sizes;
    sheet
}
