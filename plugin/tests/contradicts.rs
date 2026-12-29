//! What the sheet says and the drawing contradicts is a question, also when each place has a size and the part could be built
//! without it (#91, #92): CENTERED at something that is not, a count of more or fewer places than there are. And what the
//! builder cannot check, or leaves out, is named (#78): never silence.
//! Provenance: original code.

mod common;

use common::shop::{by, edges, shop, without};
use common::{asked, built, draw, lines_of, plate_with_lines as plate, shaft, sheet, size, told};
use serde_json::{Value, json};

type L = [f64; 4];

#[test]
fn centered_at_something_that_is_not_is_a_question_with_all_sizes_too() {
    let mut file = shop();
    built(&file, "a stepped block");
    // The first rib goes from .75 to 1.25 of 3.000.
    for words in ["CENTERED", "CENTRED AS SHOWN"] {
        by(&mut file, "rib")["words"] = json!(words);
        asked(&file, "a size that is CENTERED");
        asked(&file, &format!("\"{words}\" beside "));
    }
    // The slot between the ribs is in the middle, and nothing else is.
    let mut file = shop();
    by(&mut file, "slot")["words"] = json!("CENTERED");
    built(&file, "a stepped block");
}

#[test]
fn centered_on_a_turned_part_is_named_or_a_question() {
    // A collar of Ø30 on the shaft, from 20 to 40 of 60; and one from 10 to 40.
    let collar = |from: f64, words: Value| {
        let mut file = sheet();
        let (a, b) = (200.0 + 5.0 * from, 400.0);
        let outline = [
            [200.0, 250.0],
            [a, 250.0],
            [a, 225.0],
            [b, 225.0],
            [b, 250.0],
            [500.0, 250.0],
            [500.0, 350.0],
            [b, 350.0],
            [b, 375.0],
            [a, 375.0],
            [a, 350.0],
            [200.0, 350.0],
        ];
        draw(&mut file, 1.4, "none", &lines_of(&outline), &[]);
        let sides = [[a, 250.0, a, 350.0], [b, 250.0, b, 350.0]];
        draw(&mut file, 1.4, "none", &sides, &[]);
        for (from, to, y) in [(200.0, 500.0, 420.0), (200.0, a, 400.0), (a, b, 400.0)] {
            let mm = (to - from) / 5.0;
            size(&mut file, "length", mm, &[[from, y], [to, y]], None);
        }
        for mm in [20.0, 30.0] {
            let r = 2.5 * mm;
            let round = [[350.0 + r, 300.0], [350.0, 300.0 + r], [350.0 - r, 300.0]];
            size(&mut file, "diameter", mm, &round, None);
        }
        file["dimensions"][2]["words"] = words;
        file
    };
    built(&collar(20.0, json!(null)), "a turned part");
    built(&collar(10.0, json!(null)), "a turned part");
    built(&collar(20.0, json!("CENTERED")), "\"CENTERED\" beside ");
    let off = collar(10.0, json!("CENTERED"));
    asked(&off, "a size that is CENTERED");
    // How many times something is there is not checked on a turned part, and that is said.
    for at in [2, 4] {
        let mut file = collar(20.0, json!(null));
        assert!(!told(&file).contains("times"));
        file["dimensions"][at]["count"] = json!(3);
        built(&file, "is there 3 times");
    }
}

#[test]
fn a_count_that_the_view_does_not_have_is_a_question_with_all_sizes_too() {
    // Two ribs, and three sides with the gap between them.
    for (count, right) in [(2, true), (3, true), (4, false), (5, false)] {
        let mut file = shop();
        by(&mut file, "rib")["count"] = json!(count);
        if right {
            built(&file, "a stepped block");
        } else {
            asked(&file, "a size that counts more or fewer equal places");
            asked(&file, &format!("{count} times, and 2 in the view from"));
        }
    }
}

#[test]
fn a_count_and_another_size_at_the_equal_place_have_to_agree() {
    // The two ribs are drawn alike. One says 2X .50, and the other one has a number of its own.
    let mut file = shop();
    by(&mut file, "rib")["count"] = json!(2);
    let one = by(&mut file, "other rib");
    (one["text"], one["value"]) = (json!(".502"), json!(0.502));
    asked(&file, "do not add up");
}

#[test]
fn a_count_at_a_foot_beside_a_sloping_rib_holds_for_the_other_foot() {
    let mut file = shop();
    without(&mut file, &["right foot"]);
    asked(&file, "a place without a size");
    by(&mut file, "left foot")["count"] = json!(2);
    built(
        &file,
        "(.62 in) counts for 2 equal places of the front view",
    );
    // It says three.
    by(&mut file, "left foot")["count"] = json!(3);
    asked(&file, "3 times, and 2 in the front view");
    // With all sizes too.
    let mut file = shop();
    by(&mut file, "left foot")["count"] = json!(4);
    asked(&file, "4 times, and 2 in the front view");
}

#[test]
fn a_count_that_the_builder_cannot_place_is_named() {
    // From the middle of one hole to that of another: no line of the drawing says what else is so far apart.
    let mut file = shop();
    let is = |d: &Value| d["text"] == "4.00";
    let all = file["dimensions"].as_array_mut().unwrap();
    all.iter_mut().find(|d| is(d)).unwrap()["count"] = json!(2);
    built(&file, "is there 2 times");
    // Where a place has no size, the question names the count too.
    without(&mut file, &["left foot"]);
    asked(&file, "a place without a size, and a count");
    asked(&file, "2 times");
}

#[test]
fn a_sheet_without_hidden_lines_always_says_so() {
    let words = "the drawing shows no hidden lines";
    built(&shaft(), words);
    // The shop sheet without its holes and their middle lines.
    let mut file = shop();
    let all = file["drawing"]["lines"].as_array_mut().unwrap();
    all.retain(|g| g["dash"] == "none");
    let edges = edges(&mut file);
    let round = |a: &Value| a[4].as_f64().unwrap() > 6.0;
    edges["arcs"].as_array_mut().unwrap().retain(|a| !round(a));
    let walls = [771.0, 783.384, 812.616, 825.0];
    let in_hole = |l: &Value| {
        let at = |i: usize| l[i].as_f64().unwrap();
        let wall = |x: f64| walls.iter().any(|w| (w - x).abs() < 0.01);
        at(1) > 600.0 && at(3) > 600.0 && wall(at(0)) && wall(at(2))
    };
    let lines = edges["lines"].as_array_mut().unwrap();
    let before = lines.len();
    lines.retain(|l| !in_hole(l));
    assert_eq!(before - lines.len(), 5);
    let all = file["dimensions"].as_array_mut().unwrap();
    all.retain(|d| {
        let text = d["text"].as_str().unwrap();
        let place = ["4.00", "2.20", ".40", "2.50"].contains(&text);
        let small = d["points"][0][1] == 146.0 || d["points"][0][0] == 134.0;
        d["kind"] != "diameter" && d["kind"] != "note" && !place && !small
    });
    built(&file, words);
}

/// The end of the shaft as a hexagon, 0.7 wide.
fn hexagon() -> Vec<L> {
    lines_of(&[
        [600.0, 300.0],
        [625.0, 250.0],
        [675.0, 250.0],
        [700.0, 300.0],
        [675.0, 350.0],
        [625.0, 350.0],
    ])
}

fn shorter([a, b, c, d]: L, by: f64) -> L {
    let long = (c - a).hypot(d - b);
    let [x, y] = [(c - a) / long * by, (d - b) / long * by];
    [a + x, b + y, c - x, d - y]
}

#[test]
fn a_view_in_another_width_that_is_not_closed_is_named() {
    let words = "in other kinds of lines beside the views that close nothing and belong to no size";
    assert!(!told(&shaft()).contains(words));
    let whole = hexagon();
    let mut one = shaft();
    draw(&mut one, 0.7, "none", &whole[..5], &[]);
    built(&one, &format!("5 lines {words}"));
    built(
        &one,
        "the largest group is in the middle, 100 points of the page wide and 100 points",
    );
    for by in [0.35, 1.5, 4.0] {
        let mut file = shaft();
        let open: Vec<L> = whole.iter().map(|l| shorter(*l, by)).collect();
        draw(&mut file, 0.7, "none", &open, &[]);
        built(&file, &format!("6 lines {words}"));
    }
    let mut file = shaft();
    draw(&mut file, 0.7, "none", &whole[..3], &[]);
    draw(&mut file, 0.7, "dash", &whole[3..], &[]);
    built(&file, &format!("6 lines {words}"));
}

/// The dimension line and its two arrows, each a closed triangle.
fn with_arrows(file: &mut Value, a: [f64; 2], b: [f64; 2]) {
    let k = usize::from(a[0] == b[0]);
    let arrow = |tip: [f64; 2], way: f64| {
        let at = |along: f64, off: f64| {
            let mut p = tip;
            p[k] += along * way;
            p[1 - k] += off;
            p
        };
        lines_of(&[tip, at(10.0, 1.7), at(10.0, -1.7)])
    };
    let line = vec![[a[0], a[1], b[0], b[1]]];
    let all = [line, arrow(a, 1.0), arrow(b, -1.0)].concat();
    draw(file, 0.7, "none", &all, &[]);
}

#[test]
fn a_size_over_the_whole_view_with_outlined_arrows_is_no_view() {
    let mut file = shaft();
    with_arrows(&mut file, [200.0, 380.0], [500.0, 380.0]);
    built(&file, "a turned part");
    // The lines of a size that was read are not named; the arrows are counted as small shapes.
    assert!(!told(&file).contains("belong to no size"));
    let mut file = plate();
    let (left, right, low, high) = (413.575, 776.409, 212.598, 484.724);
    with_arrows(&mut file, [left, 540.0], [right, 540.0]);
    with_arrows(&mut file, [360.0, low], [360.0, high]);
    built(&file, "a plate of");
    // A view beside them with an edge inside of it is still found: both rules at once.
    let mut end = lines_of(&[
        [840.0, 212.598],
        [880.0, 212.598],
        [880.0, 348.661],
        [919.0, 348.661],
        [919.0, 484.724],
        [840.0, 484.724],
    ]);
    end.push([880.0, 348.661, 840.0, 348.661]);
    draw(&mut file, 0.7, "none", &end, &[]);
    asked(&file, "a view in another kind of line");
}

#[test]
fn what_a_size_for_reference_says_is_looked_at_or_named() {
    // One more size, for reference only, with the marks of another one.
    let with = |marks: [[f64; 2]; 2], inch: f64, fields: Value| {
        let mut file = shop();
        let i = size(&mut file, "length", inch, &marks, Some("for reference"));
        file["dimensions"][i]["role"] = json!("reference");
        file["dimensions"][i]["unit"] = json!("inch");
        common::set(&mut file["dimensions"][i], fields);
        file
    };
    let rib = |fields: Value| with([[744.0, 684.0], [780.0, 684.0]], 0.5, fields);
    let plain = told(&rib(json!({})));
    assert!(plain.starts_with("Will be built: ") && !plain.contains("times:"));
    // The view has two such ribs, and neither of them is in the middle.
    assert_eq!(told(&rib(json!({"count": 2}))), plain);
    asked(&rib(json!({"count": 5})), "5 times, and 2 in the view from");
    let word = json!({"words": "for reference CENTERED"});
    asked(&rib(word.clone()), "a size that is CENTERED");
    // The slot is in the middle; the word places nothing here.
    let slot = with([[780.0, 684.0], [816.0, 684.0]], 0.5, word);
    built(&slot, "\"CENTERED\" beside ");
    // What cannot be looked at is named: from hole to hole, a word that nobody knows, and a size that nobody confirmed.
    let holes = with([[226.0, 100.0], [514.0, 100.0]], 4.0, json!({"count": 3}));
    built(&holes, "is there 3 times: it is for reference only");
    let words = json!({"words": "for reference AFTER PLATING"});
    built(&rib(words), "\"AFTER PLATING\" beside ");
    let open = json!({"count": 5, "confirmed": false});
    built(&rib(open), "is there 5 times: it is for reference only");
    // The total height of the sheet itself.
    let mut file = shop();
    by(&mut file, "total height")["count"] = json!(2);
    asked(&file, "2 times, and 1 in the view from the right");
}

#[test]
fn a_count_for_reference_on_a_turned_part_is_named() {
    let mut file = shaft();
    let marks = [[200.0, 400.0], [500.0, 400.0]];
    let i = size(&mut file, "length", 60.0, &marks, Some("for reference"));
    file["dimensions"][i]["role"] = json!("reference");
    file["dimensions"][i]["count"] = json!(3);
    built(&file, "is there 3 times: it is for reference only");
}
