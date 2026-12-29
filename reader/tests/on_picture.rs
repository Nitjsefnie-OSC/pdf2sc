//! A shaded picture of the part with its edges drawn over it (#188): no view of the part. All sheets are made here. Original code.

mod common;

use common::drawn::{length, two};
use common::{text, with};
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

/// A plate with the sides 3:4:5, 80 wide and 60 high, that is shaded from the front.
const CORNERED: &str = "2 w 410 180 m 490 180 l 410 240 l h S\n";
const UNDER_IT: [f64; 4] = [409.0, 179.0, 82.0, 62.0];

/// Its length stands below it, and lines lead there from its corners.
#[test]
fn a_slanted_view_with_its_size_beside_it_stays() {
    let gap = [[410.0, 140.0], [490.0, 140.0]];
    let sized = |to: f64| {
        let lead = |[x, y]: [f64; 2]| format!("{x} {} m {x} {to} l S\n", y - 4.0);
        let line = "410 140 m 490 140 l S 410 140 m 417 141.2 l 417 138.8 l f 490 140 m 483 141.2 l 483 138.8 l f\n";
        gap.map(lead).concat() + line + &text("40", 445.0, 143.0)
    };
    let with_it = |size: String| picture(UNDER_IT) + &size + VIEW + CORNERED;
    assert_eq!(gone(&with_it(sized(176.0))), 0);
    // These lines end far below it: the size is of something else.
    assert_eq!(gone(&with_it(sized(160.0))), 3);
    assert_eq!(gone(&with_it(String::new())), 3);
}

/// A part seen aslant leaves the corners of its picture empty, and a small view can stand there.
#[test]
fn a_view_on_a_corner_of_the_picture_stays() {
    let small = "2 w 401 228 12 14 re S 401 235 m 413 235 l S\n";
    let (page, gone) = left(&(picture(UNDER) + VIEW + small + &block(450.0, 200.0)));
    assert_eq!(gone, 9);
    let is_its = |l: &[[f64; 2]; 2]| l.iter().all(|p| p[0] < 414.0 && p[0] > 400.0);
    let its = page
        .lines
        .iter()
        .filter(|(l, pen)| is_its(l) && pen.as_ref().is_some_and(|p| p.width == 2.0));
    assert_eq!(its.count(), 5);
}

/// Edges between the slanted ones, such as those of a window, go with them.
#[test]
fn what_lies_between_the_slanted_edges_goes_too() {
    let inner = "2 w 470 195 m 470 205 l S\n";
    let all = picture(UNDER) + VIEW + inner + &block(450.0, 200.0);
    assert_eq!(gone(&all), 10);
}

/// A straight view with something slanted in it that meets none of its corners.
#[test]
fn what_is_slanted_inside_of_a_straight_view_stays() {
    let view = "2 w 410 195 80 45 re S\n";
    let hatched: String = (0..8)
        .map(|i| 415 + 5 * i)
        .map(|x| format!("{x} 198 m {} 237 l S\n", x + 35))
        .collect();
    assert_eq!(gone(&(picture(UNDER) + VIEW + view + &hatched)), 0);
}

/// Most of what is on this picture runs level and upright, so it is no picture of the part seen aslant.
#[test]
fn a_small_slanted_shape_beside_a_shaded_straight_view_stays() {
    let both = "2 w 402 190 70 50 re S 480 200 m 494 200 l 480 214 l h S\n";
    assert_eq!(gone(&(picture(UNDER) + VIEW + both)), 0);
}

/// A shading and its shadow are two pictures, and the edges over them are left out once.
#[test]
fn two_pictures_over_each_other_count_once() {
    // Not so near to each other that they are the tiles of one.
    let shadow = picture([395.0, 170.0, 110.0, 90.0]);
    let all = shadow + &picture(UNDER) + VIEW + &block(450.0, 200.0);
    assert_eq!(gone(&all), 9);
}

/// A window in a view that stands aslant, with something shaded behind it.
#[test]
fn what_is_inside_of_a_view_stays() {
    let window = "2 w 120 200 m 160 230 l 200 200 l 160 170 l h S\n";
    let all = picture([118.0, 168.0, 84.0, 64.0]) + VIEW + window;
    assert_eq!(gone(&all), 0);
}
