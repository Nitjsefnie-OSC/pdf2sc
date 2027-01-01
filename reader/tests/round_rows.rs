//! Small holes on a round, as open circles of 1 to 6 points, and a leader to one of them (#596): none of them is the round end of that
//! leader, and no size of a small hole is joined to the round that they stand on. 200 plates by chance, each from its number. Original code.

mod common;

use common::drawn::{read, round, sizes_of};
use common::{Sheet, text};
use pdf2sc_reader::sizes::{Doubt, Kind, Size};
use std::f64::consts::TAU;

/// The same numbers on each computer.
struct Chance(u64);

impl Chance {
    fn below(&mut self, n: u64) -> u64 {
        // SplitMix64, by Sebastiano Vigna, in the public domain.
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (z ^ (z >> 31)) % n
    }

    fn between(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.below(1001) as f64 / 1000.0
    }

    fn of<T: Copy>(&mut self, all: &[T]) -> T {
        all[self.below(all.len() as u64) as usize]
    }
}

fn line(a: [f64; 2], b: [f64; 2]) -> String {
    format!("{:.3} {:.3} m {:.3} {:.3} l S\n", a[0], a[1], b[0], b[1])
}

fn on(from: [f64; 2], way: f64, far: f64) -> [f64; 2] {
    [from[0] + far * way.cos(), from[1] + far * way.sin()]
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Head {
    Filled,
    Open,
    None,
}

/// An arrow head whose body lies in the direction `back` from its tip.
fn head(tip: [f64; 2], back: f64, kind: Head) -> String {
    let [a, b] = [0.17, -0.17].map(|turn| on(tip, back + turn, 7.0));
    match kind {
        Head::Filled => line(tip, a).replace(" S\n", &format!(" {:.3} {:.3} l f\n", b[0], b[1])),
        Head::Open => line(tip, a) + &line(tip, b),
        Head::None => String::new(),
    }
}

/// A size between two places on a level or an upright line, with its extension lines from `from`.
fn length(said: &str, a: [f64; 2], b: [f64; 2], from: f64) -> String {
    let is_level = a[1] == b[1];
    let way = if is_level { 0.0 } else { TAU / 4.0 };
    let mut out =
        line(a, b) + &head(a, way, Head::Filled) + &head(b, way + TAU / 2.0, Head::Filled);
    for p in [a, b] {
        out += &if is_level {
            line([p[0], from], [p[0], p[1] - 3.0])
        } else {
            line([from, p[1]], [p[0] - 3.0, p[1]])
        };
    }
    let [x, y] = [0, 1].map(|i| (a[i] + b[i]) / 2.0);
    let (turn, x, y) = if is_level {
        ("1 0 0 1", x - 5.0, y + 3.0)
    } else {
        ("0 1 -1 0", x - 3.0, y - 9.0)
    };
    out + &format!("BT /F1 10 Tf {turn} {x} {y} Tm ({said}) Tj ET\n")
}

/// What is drawn on one sheet, and where the hole with the leader is.
struct Plate {
    sheet: Sheet,
    about: String,
    head: Head,
    is_scaled: bool,
    hole: [f64; 2],
    radius: f64,
    /// The printed size of the small holes.
    wide: f64,
}

/// Half a mm for each point. A plate of 10 mm with a round of holes from its face, and from the side: a round one of 60 mm with the size
/// of the circle through the holes, or one of 70 x 60 mm with the places of the holes as they are drawn.
fn plate(number: u64) -> Plate {
    let mut by = Chance(number);
    let (count, points) = (3 + by.below(6), 1.0 + 0.2 * by.below(26) as f64);
    let (radius, wide) = (points / 2.0, (points * 50.0).round() / 100.0);
    let large = 2.0 * by.of(&[14.0, 16.0, 18.0, 20.0, 22.0]);
    let (is_dashed, middles, is_radial) = (by.below(2) == 0, by.below(3), by.below(2) == 0);
    let kind = by.of(&[Head::Filled, Head::Open, Head::None]);
    let slant = if by.below(3) == 0 {
        0.0
    } else {
        by.between(-35.0, 35.0)
    };
    let is_scaled = by.below(4) > 0;
    let is_round = by.below(2) == 0;
    // One of them stands straight above or beside the middle.
    let first = by.of(&[0.0, TAU / 4.0]);
    let about = format!(
        "{number}: {count} holes of {points:.1} points, dashed {is_dashed}, middle lines {middles} radial {is_radial}, {kind:?}, slant {slant:.0}, scale {is_scaled}, round {is_round}"
    );
    let (left, low, right, high) = (60.0, 130.0, 80.0, 250.0);
    let centre = [230.0, 190.0];
    let dash = "[6 2 1 2] 0 d\n";
    let mut out = String::from("1.4 w\n");
    let mut sides = vec![(left, right)];
    if is_round {
        out += &round(centre[0], centre[1], 60.0);
    } else {
        sides.push((160.0, 300.0));
    }
    for (a, b) in sides {
        let all = [[a, low], [b, low], [b, high], [a, high]];
        for i in 0..4 {
            out += &line(all[i], all[(i + 1) % 4]);
        }
    }
    let step = TAU / count as f64;
    let places: Vec<(f64, [f64; 2])> = (0..count)
        .map(|i| first + step * i as f64)
        .map(|at| (at, on(centre, at, large)))
        .collect();
    for (_, p) in &places {
        out += &round(p[0], p[1], radius);
    }
    out += "0.5 w\n";
    let circle = round(centre[0], centre[1], large);
    out += &if is_dashed {
        format!("{dash}{circle}[] 0 d\n")
    } else {
        circle
    };
    let cross = |p: [f64; 2], at: f64, far: f64| {
        line(on(p, at, -far), on(p, at, far))
            + &line(on(p, at + TAU / 4.0, -far), on(p, at + TAU / 4.0, far))
    };
    // None, whole ones, dashed ones.
    if middles > 0 {
        let lines: String = places
            .iter()
            .map(|(at, p)| cross(*p, if is_radial { *at } else { 0.0 }, radius + 3.5))
            .collect();
        out += &if middles == 2 {
            format!("{dash}{lines}[] 0 d\n")
        } else {
            lines
        };
    }
    let axis = line([left - 6.0, centre[1]], [right + 6.0, centre[1]]);
    if is_round {
        out += &(dash.to_owned() + &cross(centre, 0.0, 66.0) + &axis);
    }
    out += "[3 2] 0 d\n";
    for y in places
        .iter()
        .flat_map(|(_, p)| [p[1] - radius, p[1] + radius])
    {
        out += &line([left, y], [right, y]);
    }
    out += "[] 0 d\n";
    if is_scaled {
        out += &length("10", [left, 105.0], [right, 105.0], low - 2.0);
        let tall = if is_round { "\\33060" } else { "60" };
        out += &length(tall, [35.0, low], [35.0, high], left - 2.0);
        if is_round {
            let (tip, far) = (on(centre, 2.0, large), on(centre, 2.0, 100.0));
            out += &(line(tip, far) + &head(tip, 2.0, Head::Filled));
            out += &line(far, [far[0] - 8.0, far[1]]);
            out += &text(&format!("\\330{large} B.C."), far[0] - 54.0, far[1] - 3.5);
        } else {
            out += &length("70", [160.0, 105.0], [300.0, 105.0], low - 2.0);
        }
    }
    let right = places.iter().max_by(|a, b| a.1[0].total_cmp(&b.1[0]));
    let (at, hole) = *right.expect("a hole");
    let at = at.sin().atan2(at.cos());
    let way = (at + slant.to_radians()).clamp(-1.0, 1.0);
    let tip = on(hole, way, radius);
    let far = on(hole, way, (centre[0] + 100.0 - hole[0]) / way.cos());
    out += &(line(tip, far) + &head(tip, way, kind) + &line(far, [far[0] + 9.0, far[1]]));
    let evenly = if is_round { " EQ SP" } else { "" };
    let note = format!("{count}X \\330{wide} THRU{evenly}");
    out += &(text(&note, far[0] + 12.0, far[1] - 3.5) + &text("ALL DIMENSIONS IN MM", 60.0, 40.0));
    out += &text("THIRD ANGLE PROJECTION", 60.0, 25.0);
    let sheet = Sheet {
        content: out,
        ..Sheet::default()
    };
    // The reader counts from the top.
    let hole = [hole[0], 400.0 - hole[1]];
    Plate {
        sheet,
        about,
        head: kind,
        is_scaled,
        hole,
        radius,
        wide,
    }
}

/// Each point of this size is on the rim of its own hole.
fn is_at_its_hole(size: &Size, p: &Plate) -> bool {
    let off = |q: &[f64; 2]| ((q[0] - p.hole[0]).hypot(q[1] - p.hole[1]) - p.radius).abs();
    !size.points.is_empty() && size.points.iter().all(|q| off(q) < 0.6)
}

/// An arrow at a known scale gives the size of its hole without a doubt. Else the size is at its hole or has no line, and never at the
/// round. The reader knows no circle under 1.6 points as what an arrow means: there it can be at the round, with its doubt.
#[test]
fn no_small_hole_of_a_round_is_the_end_of_its_leader() {
    // EQ SP says nothing about the size itself.
    let only_evenly = |d: &Doubt| matches!(d, Doubt::Word(_));
    let mut wrong = Vec::new();
    for number in 0..200 {
        let p = plate(number);
        let all = sizes_of(&p.sheet);
        let is_it = |s: &&Size| s.kind == Kind::Diameter && s.value == Some(p.wide);
        let size = all.sizes.iter().find(is_it);
        let is_good = size.is_some_and(|s| {
            let is_right = is_at_its_hole(s, &p);
            if p.radius < 0.8 {
                is_right || !s.sure() && !s.doubts.is_empty()
            } else if p.head == Head::Filled && p.is_scaled {
                is_right && s.doubts.iter().all(only_evenly)
            } else {
                is_right || s.points.is_empty() && !s.sure()
            }
        });
        if !is_good {
            wrong.push(format!("{}\n  {size:?}", p.about));
        }
    }
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}

/// A hole of 4 points on a dashed round, with both of its middle lines, and a leader to its rim, 20 degrees off.
fn slanted(head: &str) -> String {
    let marks = "[6 2 1 2] 0 d\n324 200 m 336 200 l S\n330 194 m 330 206 l S\n";
    let row = marks.to_owned() + &round(300.0, 200.0, 30.0) + "[] 0 d\n";
    let line = "331.879 200.684 m 374.166 216.075 l S\n374.166 216.075 m 384 216.075 l S\n";
    row + &round(330.0, 200.0, 2.0) + line + head + &text("\\3302", 387.0, 212.5)
}

#[test]
fn an_arrow_at_a_small_hole_on_a_dashed_round_has_no_doubt() {
    let head = "331.879 200.684 m 338.047 204.206 l 338.868 201.950 l f\n";
    let all = read(&slanted(head));
    let size = all.sizes.iter().find(|s| s.value == Some(2.0));
    assert!(size.is_some_and(Size::sure), "{size:?}");
}

#[test]
fn a_bare_leader_at_it_is_not_tied_to_the_round() {
    let all = read(&slanted(""));
    let size = all.sizes.iter().find(|s| s.value == Some(2.0));
    assert!(size.is_none_or(|s| s.points.is_empty()), "{size:?}");
}

/// A small hole with both of its middle lines, on a round that is drawn as a whole line: with a known scale and without.
#[test]
fn a_small_hole_on_a_whole_round_is_no_end() {
    let middle = "324 200 m 336 200 l S\n330 194 m 330 206 l S\n";
    let row = round(300.0, 200.0, 30.0) + &round(330.0, 200.0, 1.77) + middle;
    for stop in [1.77, 0.0] {
        let bare = format!("{} 200 m 370 200 l S\n", 330.0 + stop);
        let sheet = row.clone() + &bare + &text("\\3302", 373.0, 196.5);
        for all in [read(&sheet), sizes_of(&common::with(&sheet))] {
            let size = all.sizes.iter().find(|s| s.value == Some(2.0));
            assert!(size.is_none_or(|s| s.points.is_empty()), "{all:#?}");
        }
    }
}

/// A length between two open circles on its extension lines, and one more thing at the first of them.
#[test]
fn one_sign_of_a_hole_is_enough() {
    let (x, y, r) = (60.0, 200.0, 1.77);
    let both = round(x, y, r) + &round(200.0, y, r) + &line([x + r, y], [200.0 - r, y]);
    let cuts = line([x, 170.0], [x, 204.0]) + &line([200.0, 170.0], [200.0, 204.0]);
    let sheet = both + &cuts + &text("70", 125.0, 203.0);
    let is_read = |more: &str| {
        let all = read(&(sheet.clone() + more));
        all.sizes
            .iter()
            .any(|s| s.text == "70" && !s.points.is_empty())
    };
    assert!(is_read(""));
    let slant = 2.4;
    let through = |a: f64, b: f64| line(on([x, y], slant, a), on([x, y], slant, b));
    let arm = through(r, 30.0);
    for (what, more) in [
        ("a middle line", through(-6.0, 6.0)),
        (
            "a dashed one, longer on one side",
            format!("[6 2 1 2] 0 d\n{}[] 0 d\n", through(-5.0, 15.0)),
        ),
        ("a whole round", round(x - 25.0, y, 25.0)),
        (
            "a dashed round",
            format!("[6 2 1 2] 0 d\n{}[] 0 d\n", round(x - 25.0, y, 25.0)),
        ),
        (
            "an arrow",
            arm.clone() + &head(on([x, y], slant, r), slant, Head::Filled),
        ),
        ("another line", arm),
    ] {
        assert!(!is_read(&more), "{what}");
    }
}
