//! A flat part from its outline and its thickness (#31): what the plugin says before it builds, for good and bad files.
//! That SolidCraft builds the right one is tested in ci/flat.py.
//! Provenance: original code.

mod common;

use common::open;
use pdf2sc_plugin::part;
use serde_json::{Value, json};

fn plate() -> Value {
    serde_json::from_str(include_str!("../../format/examples/flat-plate.pdf2sc.json")).unwrap()
}

fn holes() -> Value {
    serde_json::from_str(include_str!("../../format/examples/flat-holes.pdf2sc.json")).unwrap()
}

fn told(file: &Value) -> String {
    let (kept, rows) = open(file, &[]);
    part::lines(&kept, &rows).join("\n")
}

fn change(by: impl Fn(&mut Value)) -> String {
    let mut file = plate();
    by(&mut file);
    told(&file)
}

fn sizes(file: &mut Value) -> &mut Vec<Value> {
    file["dimensions"].as_array_mut().unwrap()
}

/// The size with this text: each text stands once on a drawing of these tests, but `12` in the one with holes.
fn size<'a>(file: &'a mut Value, text: &str) -> &'a mut Value {
    let mine = sizes(file).iter_mut().find(|d| d["text"] == text);
    mine.unwrap()
}

fn without(file: &mut Value, texts: &[&str]) {
    sizes(file).retain(|d| !texts.contains(&d["text"].as_str().unwrap()));
}

fn say(d: &mut Value, text: &str, value: f64) {
    d["text"] = json!(text);
    d["value"] = json!(value);
}

/// Every point of the file goes through `to`: the same drawing, mirrored or turned on the page.
fn moved(file: &mut Value, to: impl Fn(f64, f64) -> [f64; 2]) {
    for d in sizes(file) {
        for p in d["points"].as_array_mut().unwrap() {
            *p = json!(to(p[0].as_f64().unwrap(), p[1].as_f64().unwrap()));
        }
    }
    for line in file["drawing"]["lines"][0]["lines"].as_array_mut().unwrap() {
        let v: Vec<f64> = line
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_f64().unwrap())
            .collect();
        let ([a, b], [c, d]) = (to(v[0], v[1]), to(v[2], v[3]));
        *line = json!([a, b, c, d]);
    }
}

const BUILT: &str =
    "Will be built: a flat plate of total_width (80 mm) x total_height (58 mm) x thickness (10 mm)";

#[test]
fn it_says_what_it_builds_and_which_sizes_it_does_not_go_by() {
    let text = told(&plate());
    for words in [
        BUILT,
        "with 8 corners",
        "corner_angle (135 deg), slope (33.94 mm): that follows",
    ] {
        assert!(text.contains(words), "{words}: {text}");
    }
    assert!(!text.contains("picture"), "{text}");
}

#[test]
fn a_mirrored_outline_is_solved_too() {
    let sideways = change(|f| moved(f, |x, y| [1100.0 - x, y]));
    let upside = change(|f| moved(f, |x, y| [x, 900.0 - y]));
    for text in [sideways, upside] {
        assert!(text.contains(BUILT), "{text}");
    }
}

#[test]
fn the_angle_alone_gives_the_slope_in_a_mirrored_outline_too() {
    for flip in [false, true] {
        let text = change(|f| {
            without(f, &["33.94", "44"]);
            if flip {
                moved(f, |x, y| [1100.0 - x, y]);
            }
        });
        assert!(text.contains(BUILT), "{flip}: {text}");
        assert!(!text.contains("picture"), "{flip}: {text}");
    }
}

#[test]
fn what_is_missing_or_does_not_fit_is_refused_with_its_name() {
    type Change = fn(&mut Value);
    let cases: [(Change, &str); 9] = [
        (|f| without(f, &["9"]), "a corner without a size"),
        (
            |f| {
                say(size(f, "14"), "15", 15.0);
            },
            "do not add up",
        ),
        (
            |f| {
                say(size(f, "33.94"), "34.6", 34.6);
            },
            "do not add up (slope (34.6 mm)",
        ),
        (
            |f| size(f, "10")["confirmed"] = json!(false),
            "nobody has confirmed (thickness (10 mm))",
        ),
        (
            |f| size(f, "12")["points"] = json!([[200, 762], [298.184, 762]]),
            "a size that ends at no edge (width_between_corners",
        ),
        (
            |f| size(f, "12")["points"] = json!([]),
            "a size without a place on the drawing (width_between_corners",
        ),
        (
            |f| size(f, "12")["count"] = json!(2),
            "more than one place (width_between_corners",
        ),
        (
            |f| {
                f["drawing"]["lines"][0]["lines"]
                    .as_array_mut()
                    .unwrap()
                    .pop();
            },
            "not one closed line",
        ),
        (
            |f| {
                size(f, "12")["kind"] = json!("diameter");
                size(f, "12")["points"] = json!([[200, 762], [220, 742], [240, 762]]);
            },
            "a circle that is neither THRU nor has a depth",
        ),
    ];
    for (by, words) in cases {
        let text = change(by);
        assert!(text.starts_with("The part cannot be built: "), "{text}");
        assert!(text.contains(words), "{words}: {text}");
    }
}

/// The sizes agree with each other, but the picture is another one: that is said before anything is built.
#[test]
fn a_picture_that_is_off_from_the_sizes_is_told() {
    let text = change(|f| {
        without(f, &["33.94", "44", "135°"]);
        let mut foot = size(f, "12").clone();
        foot["id"] = json!("d12");
        foot["key"] = json!("000000000000000c");
        foot["name"] = json!("lower edge");
        foot["text"] = json!("30");
        foot["value"] = json!(30);
        foot["points"] = json!([[298.184, 761.997], [693.845, 761.997]]);
        sizes(f).push(foot);
    });
    assert!(text.contains("the picture of the outline"), "{text}");
    assert!(text.contains("mm off from what the sizes say"), "{text}");
}

#[test]
fn edges_that_would_cross_are_no_part() {
    // The left edge would end above the upper one.
    let text = change(|f| {
        say(size(f, "9"), "60", 60.0);
    });
    assert!(text.starts_with("The part cannot be built: "), "{text}");
    assert!(text.contains("the edges would cross"), "{text}");
}

fn bored(by: impl Fn(&mut Value)) -> String {
    let mut file = holes();
    by(&mut file);
    told(&file)
}

#[test]
fn a_plate_with_holes_names_each_hole_and_how_many() {
    let text = told(&holes());
    for words in [
        "Will be built: a flat plate of total_width (90 mm) x total_height (60 mm) x thickness (10 mm)",
        "with 4 corners",
        "hole 1 (4 times): ",
        "hole 2: ",
    ] {
        assert!(text.contains(words), "{words}: {text}");
    }
    let typical = bored(|f| {
        size(f, "Ø9")["count"] = json!(1);
        size(f, "Ø9")["words"] = json!("THRU TYP");
    });
    assert!(typical.contains("hole 1 (4 times): "), "{typical}");
    // The page asks about every other word, by the same rules (web/page/flat-next.js).
    for words in ["THRU HOLES", "thru all", "H7, THRU"] {
        let text = bored(|f| size(f, "Ø9")["words"] = json!(words));
        assert!(text.contains("hole 1 (4 times): "), "{words}: {text}");
    }
    for words in ["M6 THRU", "C2 THRU", "H19 THRU", "h7 THRU", "H7 H8 THRU"] {
        let text = bored(|f| size(f, "Ø9")["words"] = json!(words));
        assert!(text.contains("a word beside a hole"), "{words}: {text}");
    }
}

#[test]
fn a_hole_that_the_drawing_leaves_open_is_refused_with_its_reason() {
    type Change = fn(&mut Value);
    let cases: [(Change, &str); 11] = [
        (
            |f| size(f, "Ø9")["count"] = json!(3),
            "a hole without a size of its own",
        ),
        (
            |f| size(f, "Ø9")["count"] = json!(5),
            "a size for another number of holes",
        ),
        (|f| without(f, &["Ø20"]), "a hole without a size of its own"),
        (
            |f| size(f, "Ø20")["words"] = json!(null),
            "a circle that is neither THRU nor has a depth",
        ),
        (
            |f| {
                let hole = size(f, "Ø20");
                hole["words"] = json!(null);
                let mut deep = hole.clone();
                for (field, value) in [
                    ("id", json!("d12")),
                    ("key", json!("000000000000000c")),
                    ("kind", json!("note")),
                    ("about", json!("depth")),
                    ("belongs_to", hole["id"].clone()),
                    ("name", json!(null)),
                    ("text", json!("5 DEEP")),
                    ("value", json!(null)),
                    ("unit", json!(null)),
                    ("points", json!([[620, 330]])),
                ] {
                    deep[field] = value;
                }
                sizes(f).push(deep);
            },
            "a hole that does not go through a flat part",
        ),
        (
            |f| size(f, "Ø20")["words"] = json!("THRU HEX"),
            "a word beside a hole that the builder does not know",
        ),
        (|f| without(f, &["45"]), "a hole without a place"),
        (
            |f| say(size(f, "Ø20"), "Ø80", 80.0),
            "a hole would run into an edge or into another hole",
        ),
        (
            |f| size(f, "Ø20")["points"] = json!([[469.8, 300], [549.8, 220], [629.8, 300]]),
            "a size that ends at no edge",
        ),
        (
            |f| {
                let mut twice = size(f, "Ø20").clone();
                twice["id"] = json!("d12");
                twice["key"] = json!("000000000000000c");
                sizes(f).push(twice);
            },
            "two sizes for one hole",
        ),
        (
            |f| f["drawing"]["lines"][0]["arcs"][4][4] = json!(3.0),
            "a round corner on a flat part",
        ),
    ];
    for (by, words) in cases {
        let text = bored(by);
        assert!(text.starts_with("The part cannot be built: "), "{text}");
        assert!(text.contains(words), "{words}: {text}");
    }
}

/// All lines of a PDF are of one kind: a hole without a word about its depth goes through, and that is said (#200, #207). One
/// with such a word stays what it is, and in a picture it is still a question (#31, above).
#[test]
fn a_hole_of_a_pdf_without_a_word_about_its_depth_goes_through() {
    let of_a_pdf = |words: Value| {
        bored(|f| {
            f["drawing"]["kind"] = json!("pdf");
            f["drawing"]["page"]["unit"] = json!("pt");
            size(f, "Ø20")["words"] = words.clone();
        })
    };
    let told = "goes through: nothing beside its size says so, and its one view shows no depth";
    let text = of_a_pdf(json!(null));
    assert!(text.starts_with("Will be built: "), "{text}");
    assert_eq!(text.matches(told).count(), 1, "{text}");
    let text = of_a_pdf(json!("THRU"));
    assert!(text.starts_with("Will be built: "), "{text}");
    assert!(!text.contains(told), "{text}");
    // A note that nobody can place speaks against it.
    let text = bored(|f| {
        f["drawing"]["kind"] = json!("pdf");
        f["drawing"]["page"]["unit"] = json!("pt");
        size(f, "Ø20")["words"] = json!(null);
        let mut note = size(f, "Ø20").clone();
        for (field, value) in [
            ("id", json!("d12")),
            ("key", json!("000000000000000c")),
            ("kind", json!("note")),
            ("about", json!("other")),
            ("name", json!(null)),
            ("text", json!("BORE DEPTH 5")),
            ("value", json!(null)),
            ("unit", json!(null)),
            ("points", json!([[620, 330]])),
        ] {
            note[field] = value;
        }
        sizes(f).push(note);
    });
    assert!(text.contains("stands \"BORE DEPTH 5\""), "{text}");
    for words in ["BLIND", "COUNTERBORE", "NOT THRU"] {
        let text = of_a_pdf(json!(words));
        assert!(
            text.starts_with("The part cannot be built: "),
            "{words}: {text}"
        );
    }
}

/// The turns of a thread that somebody drew on the plate are no edges, and they are named (#367).
#[test]
fn turns_that_are_left_out_of_a_flat_part_are_named() {
    let text = change(|file| {
        let at = |i: usize, k: usize| {
            let turn = std::f64::consts::PI * k as f64 / 12.0;
            let along = i as f64 + turn / std::f64::consts::TAU;
            [500.0 + 3.0 * along, 400.0 - 20.0 * turn.cos()]
        };
        let lines = file["drawing"]["lines"][0]["lines"].as_array_mut().unwrap();
        for (i, k) in (0..8).flat_map(|i| (0..12).map(move |k| (i, k))) {
            let ([a, b], [c, d]) = (at(i, k), at(i, k + 1));
            lines.push(json!([a, b, c, d]));
        }
    });
    let row = "96 lines of the turns of a thread that are drawn one by one";
    assert!(text.contains("Will be built: "), "{text}");
    assert!(text.contains(row), "{text}");
}
