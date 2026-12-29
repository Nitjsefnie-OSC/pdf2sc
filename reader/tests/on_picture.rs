//! A shaded picture of the part with its edges drawn over it (#188): no view of the part. All sheets are made here. Original code.

mod common;

use common::drawn::{length, two};
use common::with;
use pdf2sc_reader::Page;
use pdf2sc_reader::sizes::Topic;

/// A picture of one grey point, so wide and high.
fn picture([x, y, wide, high]: [f64; 4]) -> String {
    format!("q {wide} 0 0 {high} {x} {y} cm BI /W 1 /H 1 /CS /G /BPC 8 ID Z\nEI Q\n")
}

/// The nine edges of a block that one sees from above and from the side, around this place. 100 wide and 90 high.
fn block(x: f64, y: f64) -> String {
    let at = |[a, b]: [f64; 2]| format!("{} {}", x + a, y + b);
    let edges = [
        [[0.0, 5.0], [0.0, -20.0]],
        [[0.0, 5.0], [-50.0, 25.0]],
        [[0.0, 5.0], [50.0, 25.0]],
        [[0.0, -20.0], [-50.0, 0.0]],
        [[0.0, -20.0], [50.0, 0.0]],
        [[-50.0, 0.0], [-50.0, 25.0]],
        [[50.0, 0.0], [50.0, 25.0]],
        [[-50.0, 25.0], [0.0, 45.0]],
        [[50.0, 25.0], [0.0, 45.0]],
    ];
    let line = |[a, b]: [[f64; 2]; 2]| format!("{} m {} l S\n", at(a), at(b));
    edges.into_iter().map(line).collect()
}

/// Where the block is: a little of its edges sticks out.
const UNDER: [f64; 4] = [400.5, 184.0, 99.0, 61.0];
const VIEW: &str = "2 w 60 150 200 100 re S\n";

/// The page without its pictorials, and how many lines went. Two sizes in thin lines are on it.
fn left(more: &str) -> (Page, usize) {
    let sheet = with(&format!("0.5 w {}{more}", two()));
    let mut page = sheet.read().unwrap();
    let sizes = page.sizes().unwrap();
    let before = page.lines.len();
    page.without_pictures(&sizes);
    let gone = before - page.lines.len();
    assert_eq!(page.drawn_over, usize::from(gone > 0));
    let row = page
        .asides(&sizes)
        .into_iter()
        .any(|a| a.topic == Topic::Pictorial && a.text.contains("were left out (1)"));
    assert_eq!(row, gone > 0);
    (page, gone)
}

fn gone(more: &str) -> usize {
    left(more).1
}

#[test]
fn the_edges_over_a_shaded_picture_are_left_out() {
    let (page, gone) = left(&(picture(UNDER) + VIEW + &block(450.0, 200.0)));
    assert_eq!(gone, 9);
    // The view is there as before.
    let wide = page.lines.iter().filter_map(|(_, pen)| pen.as_ref());
    assert_eq!(wide.filter(|p| p.width == 2.0).count(), 4);
}

#[test]
fn thin_lines_that_run_over_it_stay() {
    let thin = "0.5 w 380 210 m 460 210 l S 410 230 m 440 200 l S\n";
    let all = picture(UNDER) + VIEW + &block(450.0, 200.0) + thin;
    assert_eq!(gone(&all), 9);
}

#[test]
fn a_block_without_a_picture_stays() {
    assert_eq!(gone(&(VIEW.to_string() + &block(450.0, 200.0))), 0);
    // An eighth of its edges stands beside this one.
    let higher = picture([400.5, 189.0, 99.0, 56.0]);
    assert_eq!(gone(&(higher + VIEW + &block(450.0, 200.0))), 0);
    // Below it, and a logo that is not so high.
    let beside = picture([401.0, 120.0, 98.0, 56.0]);
    assert_eq!(gone(&(beside + VIEW + &block(450.0, 200.0))), 0);
    let small = "2 w 420 200 m 450 215 l 480 200 l 450 185 l h S\n";
    let logo = picture([418.0, 183.0, 64.0, 34.0]);
    assert_eq!(gone(&(logo + VIEW + small)), 0);
}

/// The ground of the whole sheet, as in a scan, is no picture of the part.
#[test]
fn a_picture_as_large_as_the_page_changes_nothing() {
    let ground = picture([0.0, 0.0, 600.0, 400.0]);
    assert_eq!(gone(&(ground + "2 w " + &block(450.0, 200.0))), 0);
}

#[test]
fn a_shaded_view_stays() {
    let view = "2 w 410 195 80 45 re S 410 210 m 490 210 l S 410 195 m 425 210 l S\n";
    assert_eq!(gone(&(picture(UNDER) + VIEW + view)), 0);
}

#[test]
fn a_block_with_a_size_stays() {
    let sized = length("50", 400.0, 235.0, 100.0);
    let all = picture([395.0, 175.0, 110.0, 75.0]) + &sized + VIEW + &block(450.0, 200.0);
    assert_eq!(gone(&all), 0);
}

/// A window in a view that stands aslant, with something shaded behind it.
#[test]
fn what_is_inside_of_a_view_stays() {
    let window = "2 w 120 200 m 160 230 l 200 200 l 160 170 l h S\n";
    let all = picture([118.0, 168.0, 84.0, 64.0]) + VIEW + window;
    assert_eq!(gone(&all), 0);
}
