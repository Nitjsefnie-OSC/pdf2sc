//! A sheet that draws all of its lines in one width, with its sizes in red, in a frame with a corner cut out for a title block
//! (#188), all the way to the part. The plate is made up here. Original code.

use crate::both_tests::common as sheet;
use crate::part::{Built, part};
use crate::sizes::{Source, read};
use crate::tests::{MODEL, StandIn};
use crate::{Opened, open};
use pdf2sc_reader::Drawing;
use sheet::Sheet;
use sheet::drawn::round;
use std::f64::consts::PI;

/// A plate of 100 by 50 by 10 with a hole of 20 in its middle, two points for each mm: its front and its right side.
const PLATE: &str = "100 150 200 100 re S\n380 150 20 100 re S\n[6 3] 0 d 380 180 m 400 180 l S 380 220 m 400 220 l S [] 0 d\n";
const VOLUME: f64 = 100.0 * 50.0 * 10.0 - PI * 100.0 * 10.0;

/// With round corners, a gap in its lower side, and the lower right corner cut out.
const FRAME: &str = "150 6 m 14 6 l 9 6 6 9 6 14 c 6 386 l 6 391 9 394 14 394 c 586 394 l 591 394 594 391 594 386 c 594 68 l
594 63 591 60 586 60 c 428 60 l 423 60 420 57 420 52 c 420 14 l 420 9 417 6 412 6 c 300 6 l S\n";

fn head([x, y]: [f64; 2], [u, v]: [f64; 2]) -> String {
    let corner = |side: f64| (x - 7.0 * u - side * v, y - 7.0 * v + side * u);
    let ((a, b), (c, d)) = (corner(1.2), corner(-1.2));
    format!("{x} {y} m {a} {b} l {c} {d} l f\n")
}

/// How the lines that lead to a size are drawn. `Closed`: they begin at the corners of the view and end at the dimension line, so
/// that they close a shape with it. `Loose`: with a gap at the view, and a little beyond the dimension line, as is usual.
#[derive(Clone, Copy, PartialEq)]
enum Leads {
    Closed,
    Loose,
}

fn led([x, y]: [f64; 2], to: [f64; 2], leads: Leads) -> String {
    let long = (to[0] - x).hypot(to[1] - y);
    let by = |n: f64| [(to[0] - x) / long * n, (to[1] - y) / long * n];
    let [gap, more] = match leads {
        Leads::Closed => [0.0; 2],
        Leads::Loose => [2.0, 3.0],
    }
    .map(by);
    let (a, b) = (x + gap[0], y + gap[1]);
    format!("{a} {b} m {} {} l S\n", to[0] + more[0], to[1] + more[1])
}

/// From a to b with the number in a gap. `from`: where the lines that lead to it begin.
fn size(number: &str, [a, b]: [[f64; 2]; 2], from: [[f64; 2]; 2], leads: Leads) -> String {
    let long = (b[0] - a[0]).hypot(b[1] - a[1]);
    let way = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
    let middle = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
    let gap = 9.0;
    let [p, q] = [-gap, gap].map(|s| [middle[0] + s * way[0], middle[1] + s * way[1]]);
    let mut out = String::new();
    for [s, t] in [[a, p], [q, b]] {
        out += &format!("{} {} m {} {} l S\n", s[0], s[1], t[0], t[1]);
    }
    for (s, t) in from.into_iter().zip([a, b]).filter(|(s, t)| s != t) {
        out += &led(s, t, leads);
    }
    let left = middle[0] - 2.8 * number.len() as f64;
    out + &head(a, way.map(|n| -n)) + &head(b, way) + &sheet::text(number, left, middle[1] - 3.5)
}

/// The 10 of the side view, the narrow one: its arrows stand outside, and the number behind the right one.
fn thickness(leads: Leads) -> String {
    let mut out = led([380.0, 150.0], [380.0, 120.0], leads);
    out += &led([400.0, 150.0], [400.0, 120.0], leads);
    out += "355 120 m 380 120 l S 400 120 m 440 120 l S\n";
    out += &(head([380.0, 120.0], [1.0, 0.0]) + &head([400.0, 120.0], [-1.0, 0.0]));
    out + &sheet::text("10", 443.0, 116.5)
}

fn sizes(leads: Leads) -> String {
    let mut out = thickness(leads);
    for (number, ends, from) in [
        (
            "100",
            [[100.0, 120.0], [300.0, 120.0]],
            [[100.0, 150.0], [300.0, 150.0]],
        ),
        (
            "50",
            [[100.0, 290.0], [200.0, 290.0]],
            [[100.0, 250.0], [200.0, 225.0]],
        ),
        (
            "50",
            [[340.0, 150.0], [340.0, 250.0]],
            [[300.0, 150.0], [300.0, 250.0]],
        ),
        (
            "25",
            [[60.0, 150.0], [60.0, 200.0]],
            [[100.0, 150.0], [175.0, 200.0]],
        ),
    ] {
        out += &size(number, ends, from, leads);
    }
    let s = 0.5_f64.sqrt();
    let tip = 200.0 + 20.0 * s;
    out += &format!("{tip} {tip} m 270 270 l 280 270 l S\n");
    out + &head([tip, tip], [-s, -s]) + &sheet::text("\\33020 THRU", 283.0, 266.5)
}

fn bytes(content: &str) -> Vec<u8> {
    let notes = sheet::text("ALL DIMENSIONS IN MM", 30.0, 40.0)
        + &sheet::text("THIRD ANGLE PROJECTION", 30.0, 25.0);
    let sheet = Sheet {
        content: format!("0.36 w {content}{notes}"),
        ..Sheet::default()
    };
    sheet.bytes()
}

/// `color`: that of the sizes.
fn drawn(color: &str) -> Vec<u8> {
    with(color, "")
}

/// `more` is drawn in black.
fn with(color: &str, more: &str) -> Vec<u8> {
    // Pale lines that the notes were written on.
    let pale = "0.88 G 450 320 m 520 340 l 515 350 l 445 330 l h S 0 G\n";
    let hole = round(200.0, 200.0, 20.0);
    let sizes = sizes(Leads::Closed);
    bytes(&format!(
        "{FRAME}{PLATE}{hole}{more}{pale}{color} RG {color} rg {sizes}"
    ))
}

fn built(bytes: Vec<u8>) -> Result<Built, String> {
    let drawing = Drawing::open(bytes).expect("a PDF");
    let mut page = drawing.read(0).expect("a page");
    let source = Source {
        name: "x.pdf",
        sha256: &"a".repeat(64),
        pages: 1,
    };
    let sizes = page.sizes().map_err(|e| e.to_string())?;
    page.thin_by_color(&sizes);
    page.without_pictures(&sizes);
    let read = read(&page, &sizes, &source, None).map_err(|w| w.rule)?;
    part(read).map_err(|w| format!("{}: {}", w.rule, w.more))
}

#[test]
fn red_sizes_on_a_sheet_with_one_width_are_no_edges() {
    let its = built(drawn("0.6 0 0")).expect("a part");
    let volume = its.solid.volume();
    assert!((volume / VOLUME - 1.0).abs() < 1e-3, "{volume}");
    let mut host = StandIn::new(&its.solid);
    let Opened { report, .. } = open(drawn("0.6 0 0"), "x.pdf", MODEL, &mut host).expect("opened");
    let summary = report["summary"].as_str().unwrap_or_default();
    assert!(summary.starts_with("The part is built"), "{report:#}");
}

/// Then the lines that lead to the sizes close shapes with them, and nothing tells them apart.
#[test]
fn black_sizes_on_such_a_sheet_give_no_part() {
    assert!(built(drawn("0 0 0")).is_err());
}

/// The part and its sizes are black, and #109 finds the edges. The frame has a color of its own, which says nothing about them.
#[test]
fn a_frame_in_another_color_costs_no_part() {
    let of = |frame: &str| {
        let hole = round(200.0, 200.0, 20.0);
        let sizes = sizes(Leads::Loose);
        bytes(&format!(
            "{frame} RG 12 12 576 376 re S 0 0 0 RG {PLATE}{hole}{sizes}"
        ))
    };
    let mut reports = Vec::new();
    for frame in ["0 0 0", "0 0 1"] {
        let its = built(of(frame)).unwrap_or_else(|why| panic!("{frame}: {why}"));
        let volume = its.solid.volume();
        assert!((volume / VOLUME - 1.0).abs() < 1e-3, "{frame}: {volume}");
        let mut host = StandIn::new(&its.solid);
        let opened = open(of(frame), "x.pdf", MODEL, &mut host).expect("opened");
        reports.push(opened.report["items"].clone());
    }
    assert_eq!(reports[0], reports[1]);
}

/// A plate with its upper right corner cut out, in black. A length across the cut is marked at the wall itself, and the edge of a
/// step goes on from there, in red as the sizes are.
#[test]
fn an_edge_in_the_color_of_the_sizes_is_named() {
    let plate = "100 150 m 300 150 l 300 200 l 200 200 l 200 250 l 100 250 l h S 380 150 20 100 re S 380 200 m 400 200 l S\n";
    let leads = Leads::Closed;
    let mut sizes = thickness(leads);
    for (number, ends, from) in [
        (
            "100",
            [[100.0, 120.0], [300.0, 120.0]],
            [[100.0, 150.0], [300.0, 150.0]],
        ),
        (
            "50",
            [[60.0, 150.0], [60.0, 250.0]],
            [[100.0, 150.0], [100.0, 250.0]],
        ),
        (
            "25",
            [[340.0, 150.0], [340.0, 200.0]],
            [[300.0, 150.0], [300.0, 200.0]],
        ),
        (
            "50",
            [[200.0, 225.0], [300.0, 225.0]],
            [[200.0, 225.0], [300.0, 200.0]],
        ),
    ] {
        sizes += &size(number, ends, from, leads);
    }
    let of = |edge: &str| {
        let red = "0.6 0 0 RG 0.6 0 0 rg";
        bytes(&format!("{FRAME}{plate}{red} {sizes}{edge}"))
    };
    let named = |edge: &str| {
        let its = built(of(edge)).unwrap_or_else(|why| panic!("{edge}: {why}"));
        let volume = its.solid.volume();
        assert!((volume / 37_500.0 - 1.0).abs() < 1e-3, "{edge}: {volume}");
        let mut host = StandIn::new(&its.solid);
        let opened = open(of(edge), "x.pdf", MODEL, &mut host).expect("opened");
        opened
            .report
            .to_string()
            .contains("inside of the front view")
    };
    assert!(!named(""));
    assert!(named("197 225 m 100 225 l S\n"));
}

/// The plate once more, shaded and seen from above and from the side, with its edges as lines over the picture.
#[test]
fn a_shaded_picture_of_the_part_is_no_view() {
    let shaded = "q 118 0 0 84 451 281 cm BI /W 1 /H 1 /CS /G /BPC 8 ID Z\nEI Q\n";
    let edges = "450 325 m 510 300 l 570 325 l 510 365 l h S 450 325 m 450 305 l 510 280 l 570 305 l 570 325 l S 510 300 m 510 280 l S\n";
    let its = built(with("0.6 0 0", &format!("{shaded}{edges}"))).expect("a part");
    let volume = its.solid.volume();
    assert!((volume / VOLUME - 1.0).abs() < 1e-3, "{volume}");
    // What was left out is said.
    let mut host = StandIn::new(&its.solid);
    let bytes = with("0.6 0 0", &format!("{shaded}{edges}"));
    let Opened { report, .. } = open(bytes, "x.pdf", MODEL, &mut host).expect("opened");
    let items = report["items"].to_string();
    assert!(
        items.contains("The edges over a shaded picture of the part (1)"),
        "{report:#}"
    );
    // Without the picture they can be a view, and there is no part.
    assert!(built(with("0.6 0 0", edges)).is_err());
}
