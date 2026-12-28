//! Finishes a size: its points, whether it fits, and what a person should know about it.
//! Provenance: port of `finish`, `pointsOf` and `doubted` in `web/page/read.js` and of `web/page/read-count.js`, of this
//! repository.

use super::assign::Got;
use super::doubt::Doubt;
use super::geometry::{middle, round};
use super::ground::Ground;
use super::join::{Drawn, Item, Place};
use super::leaders::{Circle, on_circle};
use super::scale::is_off;
use super::words::{Reading, Sort};
use super::{Kind, Size};
use crate::shapes::{Point, distance};

/// Points: a CAD program draws equal holes equally large.
const LIKE: f64 = 0.12;
/// Of the 6.28 of a full circle.
const WHOLE: f64 = 6.2;

/// A number that is no certain size: among words, without a line, at a circle without its sign, or not as long as its line.
pub fn is_stray(
    main: &Reading,
    place: Option<&Place>,
    drawn: &Drawn,
    per_point: Option<f64>,
) -> bool {
    let (Some(place), Some(value)) = (place, main.value) else {
        return true;
    };
    main.loose
        || (main.sort == Sort::Length && place.circle.is_some())
        || per_point.is_some_and(|s| is_off(value, drawn.length_of(main.sort, place), s))
}

/// The circle of a round size at its place. A shaft from its side: the one that has the dimension line as its diameter.
fn circle_of(place: &Place, drawn: &Drawn) -> Option<(Circle, Point)> {
    let pair = place.pair.map(|p| &drawn.pairs[p]);
    if let Some(c) = place.circle.map(|c| &drawn.circles[c]) {
        let tip = place.leader.map(|l| drawn.leaders[l].path[0]);
        let own = Circle {
            arcs: c.arcs.clone(),
            ..*c
        };
        return Some((own, tip.or(pair.map(|d| d.p))?));
    }
    let d = pair?;
    let own = Circle {
        centre: middle(d.p, d.q),
        radius: distance(d.p, d.q) / 2.0,
        sweep: 7.0,
        dash: false,
        arcs: Vec::new(),
    };
    Some((own, d.p))
}

/// The two ends of a length, or three points on a circle; none when they are not all on this page.
fn points_of(kind: Kind, place: &Place, drawn: &Drawn, ground: &Ground) -> Vec<Point> {
    let points = if kind == Kind::Length {
        let pair = place.pair.map(|p| &drawn.pairs[p]);
        pair.map_or(Vec::new(), |d| vec![d.p, d.q])
    } else {
        circle_of(place, drawn).map_or(Vec::new(), |(c, at)| on_circle(ground, &c, at))
    };
    let points: Vec<Point> = points.into_iter().map(round).collect();
    let apart =
        (0..points.len()).all(|i| points[..i].iter().all(|p| distance(*p, points[i]) >= 0.05));
    if apart && points.iter().all(|p| ground.is_on(*p)) {
        points
    } else {
        Vec::new()
    }
}

/// The circle with the same middle that this size fits.
fn other_circle(main: &Reading, place: &Place, drawn: &Drawn, scale: f64) -> Option<usize> {
    let own = &drawn.circles[place.circle?];
    (0..drawn.circles.len()).find(|i| {
        let there = Place {
            circle: Some(*i),
            ..*place
        };
        let long = drawn.length_of(main.sort, &there);
        distance(drawn.circles[*i].centre, own.centre) < 0.5
            && main.value.is_some_and(|v| !is_off(v, long, scale))
    })
}

pub fn finish(
    item: &Item,
    got: Option<&Got>,
    drawn: &Drawn,
    ground: &Ground,
    per_point: Option<f64>,
) -> (Size, Option<(Point, f64)>) {
    let Item { run: r, main, .. } = item;
    let mut kind = match main.sort {
        Sort::Radius => Kind::Radius,
        Sort::Diameter => Kind::Diameter,
        _ => Kind::Length,
    };
    let mut main = main.clone();
    let mut text = main.text.clone();
    let (mut points, mut fits, mut round_at) = (Vec::new(), None, None);
    if let Some(got) = got {
        let mut place = got.place;
        if got.next.is_some_and(|next| next - got.score < 0.25) {
            main.doubt(Doubt::AsNear);
        } else if got.moved {
            main.doubt(Doubt::OnlyFits);
        } else if got.pushed {
            main.doubt(Doubt::Pushed);
        }
        if kind == Kind::Length && place.circle.is_some() {
            kind = Kind::Diameter;
            text = format!("Ø{text}");
            main.doubt(Doubt::NoSign);
        }
        if let (Some(scale), Some(value)) = (per_point, main.value) {
            let mut fit = !is_off(value, drawn.length_of(main.sort, &place), scale);
            if !fit && let Some(same) = other_circle(&main, &place, drawn, scale) {
                place.circle = Some(same);
                fit = true;
                main.doubt(Doubt::OtherCircle);
            }
            fits = Some(fit);
        }
        points = points_of(kind, &place, drawn, ground);
        if kind == Kind::Diameter && !points.is_empty() {
            round_at = circle_of(&place, drawn).map(|(c, _)| (c.centre, c.radius));
        }
    }
    if points.is_empty() {
        main.doubt(Doubt::NotJoined);
    } else if fits == Some(false) {
        main.doubt(Doubt::DoesNotFit);
    }
    if r.odd && r.frame.is_none() {
        main.doubt(Doubt::OddSign);
    }
    if r.crossed {
        main.doubt(Doubt::CrossedBar);
    }
    let size = Size {
        kind,
        text,
        value: main.value,
        count: main.count,
        points,
        fits,
        reference: main.reference,
        basic: r.frame.as_ref().is_some_and(|f| f.cells() == 1),
        doubts: main.doubts,
        corners: r.corners(0.0).map(round),
        at: round(r.middle()),
    };
    (size, round_at)
}

/// Are there as many circles of a size as its callouts say? `at`: the circle at each size.
pub fn count_circles(sizes: &mut [Size], at: &[Option<(Point, f64)>], circles: &[Circle]) {
    let whole: Vec<&Circle> = circles.iter().filter(|c| c.sweep > WHOLE).collect();
    let like = |a: &Circle, b: &Circle| a.dash == b.dash && (a.radius - b.radius).abs() < LIKE;
    // The sizes with their circles, those of one size together.
    let mut groups: Vec<Vec<(usize, usize)>> = Vec::new();
    for (i, round) in at.iter().enumerate() {
        let Some((centre, radius)) = round else {
            continue;
        };
        let own = whole
            .iter()
            .position(|c| (c.radius - radius).abs() < LIKE && distance(c.centre, *centre) < 0.5);
        let Some(own) = own else { continue };
        match groups.iter_mut().find(|g| like(whole[g[0].1], whole[own])) {
            Some(g) => g.push((i, own)),
            None => groups.push(vec![(i, own)]),
        }
    }
    for g in groups {
        let found = whole.iter().filter(|c| like(c, whole[g[0].1])).count();
        // Two texts at one circle speak of the same holes.
        let said = |own: usize| {
            let all = g.iter().filter(|x| x.1 == own);
            all.map(|x| sizes[x.0].count as usize).max().unwrap_or(0)
        };
        let mut owns: Vec<usize> = g.iter().map(|x| x.1).collect();
        owns.sort_unstable();
        owns.dedup();
        let said = owns.into_iter().map(said).sum();
        if said != found {
            for (i, _) in &g {
                sizes[*i].doubts.push(Doubt::Circles { said, found });
            }
        }
    }
}
