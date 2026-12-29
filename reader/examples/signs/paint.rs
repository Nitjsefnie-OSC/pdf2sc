//! Paints signs of free fonts, and what is no sign, as a screenshot or a scan would show them.
//! Provenance: original code. The outlines come from the font files that are named on the command line.

use ab_glyph_rasterizer::{Point, Rasterizer, point};
use pdf2sc_reader::scan::teach::{INPUT, NONE, SIGNS, seen};
use skrifa::instance::{Location, Size};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::{FontRef, MetadataProvider};
use std::collections::HashMap;
use std::f32::consts::TAU;

/// Numbers that look as if drawn by lot, and are the same each time (xorshift, Marsaglia 2003).
pub struct Lot(pub u64);

impl Lot {
    pub fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn between(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.next()
    }

    pub fn of(&mut self, n: usize) -> usize {
        ((self.next() * n as f32) as usize).min(n - 1)
    }

    pub fn often(&mut self, share: f32) -> bool {
        self.next() < share
    }
}

/// Pieces of outlines; a capital letter is 1 high, and y goes down from its foot.
type Shape = Vec<[[f32; 2]; 2]>;

#[derive(Default)]
struct Flat {
    out: Shape,
    at: [f32; 2],
    start: [f32; 2],
}

impl Flat {
    fn to(&mut self, p: [f32; 2]) {
        self.out.push([self.at, p]);
        self.at = p;
    }

    fn curve(&mut self, of: impl Fn(f32) -> [f32; 2]) {
        for k in 1..=8 {
            self.to(of(k as f32 / 8.0));
        }
    }
}

impl OutlinePen for Flat {
    fn move_to(&mut self, x: f32, y: f32) {
        (self.at, self.start) = ([x, y], [x, y]);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.to([x, y]);
    }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
        let [p, q, r] = [self.at, [a, b], [x, y]];
        self.curve(|t| {
            let s = 1.0 - t;
            [0, 1].map(|k| s * s * p[k] + 2.0 * s * t * q[k] + t * t * r[k])
        });
    }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        let [p, q, r, e] = [self.at, [a, b], [c, d], [x, y]];
        self.curve(|t| {
            let s = 1.0 - t;
            [0, 1].map(|k| {
                s * s * s * p[k]
                    + 3.0 * s * s * t * q[k]
                    + 3.0 * s * t * t * r[k]
                    + t * t * t * e[k]
            })
        });
    }
    fn close(&mut self) {
        self.to(self.start);
    }
}

/// All signs of one font in one weight, with how far each one moves the next.
pub struct Face {
    signs: HashMap<char, (Shape, f32)>,
}

pub fn faces_of(bytes: &[u8]) -> Vec<Face> {
    let Ok(font) = FontRef::new(bytes) else {
        return Vec::new();
    };
    let axes = font.axes();
    let has = |tag: &str| axes.iter().any(|a| a.tag().to_string() == tag);
    let mut settings: Vec<Vec<(&str, f32)>> = vec![Vec::new()];
    if has("wght") {
        settings = [200.0, 300.0, 400.0, 400.0, 500.0, 700.0]
            .map(|w| vec![("wght", w)])
            .to_vec();
        if has("wdth") {
            settings.push(vec![("wght", 400.0), ("wdth", 80.0)]);
        }
    }
    let faces = settings.iter().map(|s| axes.location(s.iter().copied()));
    faces.filter_map(|l| face(&font, &l)).collect()
}

fn face(font: &FontRef, location: &Location) -> Option<Face> {
    let (map, outlines) = (font.charmap(), font.outline_glyphs());
    let size = Size::new(1000.0);
    let wide = font.glyph_metrics(size, location);
    let shape = |c: char| {
        let id = map.map(c)?;
        let mut pen = Flat::default();
        let glyph = outlines.get(id)?;
        glyph
            .draw(DrawSettings::unhinted(size, location), &mut pen)
            .ok()?;
        Some((pen.out, wide.advance_width(id)?))
    };
    let capital = shape('H')?.0;
    let high = capital.iter().map(|l| l[0][1]).fold(0.0, f32::max);
    let mut signs = HashMap::new();
    for c in SIGNS.chars().chain(['l', '⌀', '×']).filter(|c| *c != NONE) {
        if let Some((s, w)) = shape(c)
            && !s.is_empty()
        {
            let s = s.iter().map(|l| l.map(|[x, y]| [x / high, -y / high]));
            signs.insert(c, (s.collect(), w / high));
        }
    }
    Some(Face { signs })
}

fn sides(s: &Shape) -> [f32; 4] {
    s.iter()
        .flatten()
        .fold([9.0, 9.0, -9.0, -9.0], |b, [x, y]| {
            [b[0].min(*x), b[1].min(*y), b[2].max(*x), b[3].max(*y)]
        })
}

/// A straight stroke, `thick` wide.
fn stroke(a: [f32; 2], b: [f32; 2], thick: f32) -> Shape {
    let d = [b[0] - a[0], b[1] - a[1]];
    let long = d[0].hypot(d[1]).max(1e-6);
    let n = [-d[1] / long * thick / 2.0, d[0] / long * thick / 2.0];
    let c = [
        [a[0] + n[0], a[1] + n[1]],
        [b[0] + n[0], b[1] + n[1]],
        [b[0] - n[0], b[1] - n[1]],
        [a[0] - n[0], a[1] - n[1]],
    ];
    (0..4).map(|k| [c[k], c[(k + 1) % 4]]).collect()
}

/// Part of a ring as strokes.
fn ring(m: [f32; 2], [rx, ry]: [f32; 2], from: f32, sweep: f32, thick: f32) -> Shape {
    let at = |k: usize| {
        let (s, c) = (from + sweep * k as f32 / 24.0).sin_cos();
        [m[0] + rx * c, m[1] + ry * s]
    };
    (0..24)
        .flat_map(|k| stroke(at(k), at(k + 1), thick))
        .collect()
}

/// The sign of a diameter as CAD programs draw it: a ring and a slanted stroke that goes over it.
fn diameter(lot: &mut Lot) -> Shape {
    let (r, thick) = (lot.between(0.33, 0.5), lot.between(0.05, 0.14));
    let (more, turn) = (lot.between(1.0, 1.5), lot.between(0.75, 1.25));
    let (s, c) = turn.sin_cos();
    let m = [r, -lot.between(0.42, 0.55)];
    let wide = r * lot.between(0.8, 1.0);
    let mut out = ring(m, [wide, r], 0.0, TAU, thick);
    let end = |k: f32| [m[0] + k * r * more * c, m[1] - k * r * more * s];
    out.extend(stroke(end(-1.0), end(1.0), thick));
    out
}

fn degree(lot: &mut Lot) -> Shape {
    let r = lot.between(0.1, 0.2);
    let m = [r, -1.0 + r + lot.between(-0.1, 0.08)];
    ring(m, [r, r], 0.0, TAU, lot.between(0.05, 0.12))
}

/// Marks that a program draws with a few strokes, as thin as a line of the drawing.
fn mark(c: char, lot: &mut Lot) -> Option<Shape> {
    let thick = lot.between(0.04, 0.14);
    Some(match c {
        'Ø' => diameter(lot),
        '°' => degree(lot),
        '\'' | '"' => {
            let high = lot.between(0.22, 0.45);
            let mut out = stroke([0.0, -1.0], [0.0, -1.0 + high], thick);
            if c == '"' {
                let x = lot.between(0.15, 0.32);
                out.extend(stroke([x, -1.0], [x, -1.0 + high], thick));
            }
            out
        }
        '-' | '=' => {
            let (wide, y) = (lot.between(0.3, 0.75), -lot.between(0.35, 0.5));
            let mut out = stroke([0.0, y], [wide, y], thick);
            if c == '=' {
                let y = y + lot.between(0.2, 0.3);
                out.extend(stroke([0.0, y], [wide, y], thick));
            }
            out
        }
        '+' | '±' => {
            let (r, y) = (lot.between(0.22, 0.4), -lot.between(0.45, 0.6));
            let mut out = stroke([-r, y], [r, y], thick);
            out.extend(stroke([0.0, y - r], [0.0, y + r], thick));
            if c == '±' {
                let y = (y + r + lot.between(0.03, 0.18)).min(0.0);
                out.extend(stroke([-r, y], [r, y], thick));
            }
            out
        }
        '2' => {
            // The 2 of some programs is an S from the other side: level in the middle.
            let (r, wide) = (lot.between(0.2, 0.28), lot.between(0.55, 0.75));
            let (x, half) = (wide - r, TAU / 4.0);
            let mut out = ring([r, -1.0 + r], [r, r], TAU / 2.0, half, thick);
            out.extend(stroke([r, -1.0], [x, -1.0], thick));
            out.extend(ring([x, -1.0 + r], [r, r], -half, 2.0 * half, thick));
            let y = -1.0 + 2.0 * r;
            out.extend(stroke([x, y], [r, y], thick));
            let low = -y / 2.0;
            let low = low.min(r);
            out.extend(ring([low, y + low], [low, low], TAU / 2.0, half, thick));
            out.extend(stroke([0.0, y + low], [0.0, 0.0], thick));
            out.extend(stroke([0.0, 0.0], [wide, 0.0], thick));
            out
        }
        '|' | '1' | '/' => {
            let lean = lot.between(0.25, 0.7);
            let over = lot.between(-0.05, 0.2);
            match c {
                '/' => stroke([0.0, over], [lean, -1.0 - over], thick),
                '|' => stroke([0.0, 0.0], [0.0, -1.0], thick),
                _ => {
                    let back = [-lot.between(0.15, 0.35), -lot.between(0.72, 0.9)];
                    let mut out = stroke([0.0, 0.0], [0.0, -1.0], thick);
                    out.extend(stroke([0.0, -1.0], back, thick));
                    out
                }
            }
        }
        _ => return None,
    })
}

/// What stands near to numbers and is no sign: corners, crossings, arrows, arcs, half letters and two letters in one.
fn nothing(faces: &[Face], lot: &mut Lot) -> Shape {
    let thick = lot.between(0.05, 0.2);
    let mut p = || [lot.between(-0.6, 0.6), lot.between(-1.1, 0.1)];
    let [a, b, c, d] = [p(), p(), p(), p()];
    match lot.of(9) {
        0 => [stroke(a, b, thick), stroke(b, c, thick)].concat(),
        1 => [stroke(a, b, thick), stroke(c, d, thick)].concat(),
        2 => vec![[a, b], [b, c], [c, a]],
        3 => {
            let r = [lot.between(0.2, 1.2), lot.between(0.2, 1.2)];
            ring(a, r, lot.between(0.0, TAU), lot.between(0.5, 3.0), thick)
        }
        4 => {
            // An arrow with a piece of its line, any way round.
            let (turn, long) = (lot.between(0.0, TAU), lot.between(0.4, 1.3));
            let (half, tail) = (long * lot.between(0.12, 0.3), lot.between(0.0, 0.8));
            let (s, c) = turn.sin_cos();
            let at = |x: f32, y: f32| [x * c - y * s, x * s + y * c - 0.5];
            let (t, l, r) = (at(0.0, 0.0), at(long, half), at(long, -half));
            let mut out = vec![[t, l], [l, r], [r, t]];
            out.extend(stroke(at(long, 0.0), at(long + tail, 0.0), thick / 2.0));
            out
        }
        5 | 6 => {
            // Two signs that touch.
            let face = &faces[lot.of(faces.len())];
            let digits: Vec<char> = "0123456789RxOX.ØM4".chars().collect();
            let (one, two) = (digits[lot.of(17)], digits[lot.of(10)]);
            let (Some((s, _)), Some((t, _))) = (face.signs.get(&one), face.signs.get(&two)) else {
                return stroke(a, b, thick);
            };
            let by = sides(s)[2] - sides(t)[0] - lot.between(0.0, 0.08);
            let moved = t.iter().map(|l| l.map(|[x, y]| [x + by, y]));
            s.iter().copied().chain(moved).collect()
        }
        7 => {
            // A line right through a sign, or under it.
            let face = &faces[lot.of(faces.len())];
            let digits: Vec<char> = "0123456789R".chars().collect();
            let Some((s, _)) = face.signs.get(&digits[lot.of(11)]) else {
                return stroke(a, b, thick);
            };
            let y = lot.between(-0.9, 0.05);
            let line = stroke([-0.5, y], [1.2, y], 0.08);
            s.iter().copied().chain(line).collect()
        }
        _ => stroke([-0.8, a[1]], [0.8, b[1] * 0.3 + a[1] * 0.7], thick),
    }
}

/// Paints a shape and hands it to the reader as the net will see it.
fn show(shape: &Shape, lot: &mut Lot) -> Option<[f32; INPUT]> {
    // Small letters are the hard ones.
    let cap = 8.0 * (lot.next().powf(1.3) * 1.75).exp();
    let lean = if lot.often(0.25) {
        lot.between(-0.05, 0.28)
    } else {
        0.0
    };
    let (wide, turn) = (lot.between(0.85, 1.15), lot.between(-0.03, 0.03));
    let shape: Shape = shape
        .iter()
        .map(|l| l.map(|[x, y]| [cap * (x * wide - y * lean - y * turn), cap * (y + x * turn)]))
        .collect();
    let b = sides(&shape);
    let (left, top) = (6.0 - b[0] + lot.next(), 6.0 - b[1] + lot.next());
    let w = (b[2] + left + 7.0).ceil() as usize;
    let h = (b[3] + top + 7.0).ceil() as usize;
    if w > 400 || h > 400 {
        return None;
    }
    let mut raster = Rasterizer::new(w, h);
    let p = |[x, y]: [f32; 2]| -> Point { point(x + left, y + top) };
    // Strokes that lie over each other: each way round counts, so nothing is taken away where they cross.
    for [a, b] in &shape {
        raster.draw_line(p(*a), p(*b));
    }
    let mut ink = vec![0.0_f32; w * h];
    raster.for_each_pixel(|i, v| ink[i] = v.abs().min(1.0));
    if lot.often(0.35) {
        let own = lot.between(0.3, 0.9);
        let old = ink.clone();
        for y in 1..h - 1 {
            for x in 1..w - 1 {
                let i = y * w + x;
                let around = old[i - 1] + old[i + 1] + old[i - w] + old[i + w];
                ink[i] = old[i] * own + around * (1.0 - own) / 4.0;
            }
        }
    }
    let paper = if lot.often(0.6) {
        255.0
    } else {
        lot.between(225.0, 255.0)
    };
    let black = if lot.often(0.6) {
        lot.between(0.0, 60.0)
    } else {
        lot.between(0.0, 165.0)
    };
    let hard = lot.often(0.08);
    let noise = if lot.often(0.2) {
        lot.between(0.0, 14.0)
    } else {
        0.0
    };
    let g = ink.iter().map(|v| {
        let v = if hard { v.round() } else { *v };
        (paper + (black - paper) * v + noise * (lot.next() - 0.5)).clamp(0.0, 255.0) as u8
    });
    let g: Vec<u8> = g.collect();
    let off = |lot: &mut Lot| lot.between(-0.05, 0.05) * cap;
    let (head, foot) = (top - cap + off(lot), top + off(lot));
    seen([w, h], g, [head, foot].map(f64::from))
}

/// What to paint: digits most often, then marks, then letters.
fn choice(lot: &mut Lot) -> char {
    let all: Vec<char> = SIGNS.chars().collect();
    match lot.next() {
        v if v < 0.42 => all[lot.of(10)],
        v if v < 0.65 => all[60 + lot.of(all.len() - 61)],
        v if v < 0.88 => all[10 + lot.of(50)],
        _ => NONE,
    }
}

/// One painted sign and its number in `SIGNS`.
pub fn sample(faces: &[Face], lot: &mut Lot) -> Option<(Box<[f32; INPUT]>, usize)> {
    let c = choice(lot);
    let shape = if c == NONE {
        nothing(faces, lot)
    } else if lot.often(0.3)
        && let Some(own) = mark(c, lot)
    {
        own
    } else {
        let twin = match c {
            '|' if lot.often(0.7) => 'l',
            '|' => 'I',
            'Ø' if lot.often(0.3) => '⌀',
            'x' if lot.often(0.2) => '×',
            c => c,
        };
        let shape = &faces[lot.of(faces.len())].signs.get(&twin)?.0;
        let [x0, y0, x1, y1] = sides(shape);
        let slim = x1 - x0 < 0.3 * (y1 - y0);
        if (c == '|') != slim && "|I".contains(c) {
            return None;
        }
        shape.clone()
    };
    let place = SIGNS.chars().position(|s| s == c)?;
    Some((Box::new(show(&shape, lot)?), place))
}
