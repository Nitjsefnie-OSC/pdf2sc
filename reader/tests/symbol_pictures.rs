//! Projection symbol on exact PDFs and on rendered PNG pictures across layouts, sizes, line weights, middle lines,
//! DPIs, blur and a 1 degree tilt, plus shapes that must never be taken for a symbol (#360). Original code.
#![cfg(feature = "picture")]

mod common;

use common::Sheet;
use common::symbol::{LAYOUTS, Layout, PENS, SIZES, negatives, symbol_sheet};
use pdf2sc_reader::scan::Shot;
use pdf2sc_reader::{Drawing, Page, Turn};

#[derive(Clone, Copy, Debug)]
enum Quality {
    Pdf,
    Dpi200,
    Dpi150,
    Dpi100,
    Blur,
    Tilt1Deg,
}

const QUALITIES: [Quality; 6] = [
    Quality::Pdf,
    Quality::Dpi200,
    Quality::Dpi150,
    Quality::Dpi100,
    Quality::Blur,
    Quality::Tilt1Deg,
];

impl Quality {
    fn name(self) -> &'static str {
        match self {
            Self::Pdf => "pdf",
            Self::Dpi200 => "200dpi",
            Self::Dpi150 => "150dpi",
            Self::Dpi100 => "100dpi",
            Self::Blur => "blur",
            Self::Tilt1Deg => "1deg",
        }
    }
}

/// Encodes grayscale pixels into a PNG.
fn to_png(w: usize, h: usize, pixels: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, w as u32, h as u32);
    encoder.set_color(png::ColorType::Grayscale);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(pixels).unwrap();
    writer.finish().unwrap();
    out
}

/// Light 3x3 Gaussian blur `[1, 2, 1; 2, 4, 2; 1, 2, 1] / 16` on grayscale pixels.
fn blur(w: usize, h: usize, src: &[u8]) -> Vec<u8> {
    let at = |x: usize, y: usize| u16::from(src[y * w + x]);
    let mut out = vec![255_u8; w * h];
    for y in 0..h {
        let (y0, y2) = (y.saturating_sub(1), (y + 1).min(h - 1));
        for x in 0..w {
            let (x0, x2) = (x.saturating_sub(1), (x + 1).min(w - 1));
            let sum = at(x0, y0)
                + 2 * at(x, y0)
                + at(x2, y0)
                + 2 * at(x0, y)
                + 4 * at(x, y)
                + 2 * at(x2, y)
                + at(x0, y2)
                + 2 * at(x, y2)
                + at(x2, y2);
            out[y * w + x] = ((sum + 8) / 16) as u8;
        }
    }
    out
}

fn read_as(pdf: &[u8], quality: Quality) -> Page {
    let drawing = Drawing::open(pdf.to_vec()).unwrap();
    if matches!(quality, Quality::Pdf) {
        return drawing.read_upright(0).unwrap().0;
    }
    let (dpi, turn) = match quality {
        Quality::Dpi200 => (200.0_f32, None),
        Quality::Dpi150 | Quality::Blur => (150.0, None),
        Quality::Dpi100 => (100.0, None),
        Quality::Tilt1Deg => (
            150.0,
            Some(Turn {
                quarters: 0,
                askew: 1.0_f64.to_radians(),
            }),
        ),
        Quality::Pdf => unreachable!(),
    };
    let painted = drawing.paint_at(0, turn, dpi / 72.0).unwrap().unwrap();
    let png = if matches!(quality, Quality::Blur) {
        let [w, h] = painted.pixels().map(|n| n as usize);
        let grey: Vec<u8> = painted.rows().flatten().map(|[r, _, _]| r).collect();
        to_png(w, h, &blur(w, h, &grey))
    } else {
        painted.packed().unwrap().png
    };
    Shot::open(&png).unwrap().read().unwrap()
}

struct Case {
    layout: Option<usize>,
    middle: bool,
    pen: usize,
    size: usize,
    name: String,
    pdf: Vec<u8>,
    truth: Option<&'static str>,
}

struct Outcome {
    layout: Option<usize>,
    middle: bool,
    pen: usize,
    size: usize,
    quality: usize,
    name: String,
    truth: Option<&'static str>,
    got: Option<&'static str>,
}

impl Outcome {
    fn is_right(&self) -> bool {
        self.got == self.truth
    }

    /// Wrong projection (first for third, third for first, or a non-symbol read as one).
    fn is_wrong(&self) -> bool {
        self.got.is_some() && self.got != self.truth
    }
}

fn cases() -> Vec<Case> {
    let mut out = Vec::new();
    for (li, layout) in LAYOUTS.iter().enumerate() {
        for middle in [false, true] {
            for (pi, (pname, pen)) in PENS.iter().enumerate() {
                for (si, (sname, radius)) in SIZES.iter().enumerate() {
                    let sheet: Sheet = symbol_sheet(*layout, *radius, *pen, middle);
                    out.push(Case {
                        layout: Some(li),
                        middle,
                        pen: pi,
                        size: si,
                        name: format!(
                            "{}/{}/{}/{}",
                            layout.name,
                            if middle { "dashdot" } else { "plain" },
                            pname,
                            sname
                        ),
                        pdf: sheet.bytes(),
                        truth: Some(layout.truth),
                    });
                }
            }
        }
    }
    for (name, sheet) in negatives() {
        out.push(Case {
            layout: None,
            middle: false,
            pen: 0,
            size: 0,
            name: format!("neg/{name}"),
            pdf: sheet.bytes(),
            truth: None,
        });
    }
    out
}

fn run_all() -> Vec<Outcome> {
    let all = cases();
    let jobs: Vec<(usize, usize)> = (0..all.len())
        .flat_map(|c| (0..QUALITIES.len()).map(move |q| (c, q)))
        .collect();
    let workers = 3;
    let chunk = jobs.len().div_ceil(workers);
    std::thread::scope(|scope| {
        let handles: Vec<_> = jobs
            .chunks(chunk)
            .map(|slice| {
                scope.spawn(|| {
                    slice
                        .iter()
                        .map(|&(ci, qi)| {
                            let c = &all[ci];
                            let page = read_as(&c.pdf, QUALITIES[qi]);
                            Outcome {
                                layout: c.layout,
                                middle: c.middle,
                                pen: c.pen,
                                size: c.size,
                                quality: qi,
                                name: c.name.clone(),
                                truth: c.truth,
                                got: page.projection(),
                            }
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().unwrap())
            .collect()
    })
}

fn cell(items: &[&Outcome]) -> String {
    let right = items.iter().filter(|o| o.is_right()).count();
    let wrong = items.iter().filter(|o| o.is_wrong()).count();
    if wrong > 0 {
        format!("{right}/{} ({wrong}!)", items.len())
    } else {
        format!("{right}/{}", items.len())
    }
}

fn print_table(results: &[Outcome]) {
    print!("| {:<14} |", "layout");
    for q in QUALITIES {
        print!(" {:>8} |", q.name());
    }
    println!(" {:>8} |", "total");
    print!("|----------------|");
    for _ in QUALITIES {
        print!("----------|");
    }
    println!("----------|");
    for (li, Layout { name, .. }) in LAYOUTS.iter().enumerate() {
        print!("| {:<14} |", name);
        for qi in 0..QUALITIES.len() {
            let sub: Vec<_> = results
                .iter()
                .filter(|o| o.layout == Some(li) && o.quality == qi)
                .collect();
            print!(" {:>8} |", cell(&sub));
        }
        let all: Vec<_> = results.iter().filter(|o| o.layout == Some(li)).collect();
        println!(" {:>8} |", cell(&all));
    }
    for (label, pred) in [
        (
            "negatives",
            Box::new(|o: &Outcome| o.layout.is_none()) as Box<dyn Fn(&Outcome) -> bool>,
        ),
        (
            "plain",
            Box::new(|o: &Outcome| o.layout.is_some() && !o.middle),
        ),
        (
            "dashdot",
            Box::new(|o: &Outcome| o.layout.is_some() && o.middle),
        ),
        (
            "thin",
            Box::new(|o: &Outcome| o.layout.is_some() && o.pen == 0),
        ),
        (
            "thick",
            Box::new(|o: &Outcome| o.layout.is_some() && o.pen == 1),
        ),
        (
            "small",
            Box::new(|o: &Outcome| o.layout.is_some() && o.size == 0),
        ),
        (
            "medium",
            Box::new(|o: &Outcome| o.layout.is_some() && o.size == 1),
        ),
        (
            "large",
            Box::new(|o: &Outcome| o.layout.is_some() && o.size == 2),
        ),
        ("ALL", Box::new(|_: &Outcome| true)),
    ] {
        print!("| {:<14} |", label);
        for qi in 0..QUALITIES.len() {
            let sub: Vec<_> = results
                .iter()
                .filter(|o| pred(o) && o.quality == qi)
                .collect();
            print!(" {:>8} |", cell(&sub));
        }
        let all: Vec<_> = results.iter().filter(|o| pred(o)).collect();
        println!(" {:>8} |", cell(&all));
    }
}

#[test]
fn projection_symbol_on_pdf_and_pictures() {
    let results = run_all();
    print_table(&results);
    let wrong: Vec<_> = results.iter().filter(|o| o.is_wrong()).collect();
    for o in &wrong {
        println!(
            "WRONG: {} [{}] expected {:?}, got {:?}",
            o.name,
            QUALITIES[o.quality].name(),
            o.truth,
            o.got
        );
    }
    let pdf_miss: Vec<_> = results
        .iter()
        .filter(|o| o.quality == 0 && !o.is_right())
        .collect();
    assert!(pdf_miss.is_empty(), "exact PDF misses: {}", pdf_miss.len());
    assert!(wrong.is_empty(), "wrong answers: {}", wrong.len());
    let right = results.iter().filter(|o| o.is_right()).count();
    println!(
        "SUMMARY: right={right}/{} wrong={}",
        results.len(),
        wrong.len()
    );
    // Repaired floors (baseline was 397/618 total: 83 at 200dpi, 73 at 150dpi, 60 at 100dpi, 49 blur, 29 at 1deg).
    let by_q = |qi: usize| {
        results
            .iter()
            .filter(|o| o.quality == qi && o.is_right())
            .count()
    };
    assert!(by_q(1) >= 96, "200dpi: {}/103", by_q(1));
    assert!(by_q(2) >= 91, "150dpi: {}/103", by_q(2));
    assert!(by_q(3) >= 85, "100dpi: {}/103", by_q(3));
    assert!(by_q(4) >= 80, "blur: {}/103", by_q(4));
    assert!(by_q(5) >= 94, "1deg: {}/103", by_q(5));
    assert!(right >= 558, "total: {right}/{}", results.len());
}

#[test]
fn leader_on_end_view_and_open_cone_are_no_symbol_on_pictures() {
    use common::drawn::{leader, round};
    use common::text;
    let wrap = |body: String| {
        let mut out = String::from("0.8 w 14 14 332 232 re S\n0.6 w 236 14 110 120 re S\n");
        for (row, y) in [
            ("TITLE: PIN", 118.0),
            ("DWG: A204", 94.0),
            ("SCALE: 1:1", 70.0),
            ("MATL: STEEL", 46.0),
        ] {
            out += &text(row, 242.0, y);
        }
        Sheet {
            content: out + &body,
            box_: "0 0 360 260",
            ..Sheet::default()
        }
    };
    let pin_leader = {
        let (cx, cy, r, big) = (130.0, 130.0, 5.0, 10.0);
        let (near, far) = (cx - 20.0, cx - 45.0);
        let mut s = format!("0.9 w [] 0 d\n{}", round(cx, cy, r));
        s += &format!(
            "{near} {} m {far} {} l {far} {} l {near} {} l h S\n",
            cy - r,
            cy - big,
            cy + big,
            cy + r
        );
        s += "0.5 w\n";
        s += &leader("\\33020", cx, cy, big);
        wrap(s).bytes()
    };
    let open_cone = {
        let (cx, cy, r, big) = (102.0, 130.0, 5.0, 10.0);
        let (near, far) = (cx + 20.0, cx + 45.0);
        let mut s = format!("0.9 w [] 0 d\n{}{}", round(cx, cy, r), round(cx, cy, big));
        s += &format!(
            "{near} {} m {far} {} l {far} {} l {near} {} l S\n",
            cy - r,
            cy - big,
            cy + big,
            cy + r
        );
        wrap(s).bytes()
    };
    for (name, pdf) in [("pin-leader", &pin_leader), ("open-cone", &open_cone)] {
        for q in QUALITIES {
            let page = read_as(pdf, q);
            assert_eq!(page.projection(), None, "{name} [{}]", q.name());
        }
    }
}
