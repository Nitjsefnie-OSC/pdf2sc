//! A text that nobody sees is never read, and never takes a visible one along (#166): the cases of
//! `web/tests/layers.mjs`, and what the page's reader does not have to look at. Original code.

mod common;

use common::{Sheet, stream, text, texts, with};

type Hide = (&'static str, fn(&str) -> String);

const HIDE: [Hide; 7] = [
    ("a layer that is off", |b| format!("/OC /Off BDC\n{b}EMC\n")),
    ("a layer that is off inside of one that is on", |b| {
        format!("/OC /On BDC /OC /Off BDC\n{b}EMC EMC\n")
    }),
    ("invisible text", |b| format!("q 3 Tr\n{b}Q\n")),
    ("text that is only a clip path", |b| {
        format!("q 7 Tr\n{b}Q\n")
    }),
    ("a clip path elsewhere", |b| {
        format!("q 500 300 20 20 re W n\n{b}Q\n")
    }),
    ("two clip paths that leave nothing", |b| {
        format!("q 0 0 300 400 re W n 300 0 300 400 re W n\n{b}Q\n")
    }),
    ("a color that lets all through", |b| {
        format!("q /Clear gs\n{b}Q\n")
    }),
];

fn read(content: &str) -> Vec<(String, bool)> {
    let sheet = Sheet {
        resources: "/Properties << /On 5 0 R /Off 6 0 R >> /ExtGState << /Clear << /ca 0 /CA 0 >> >>",
        ..with(content)
    };
    let page = sheet.read().expect("a drawing");
    texts(&page)
        .into_iter()
        .map(|(t, u)| (t.to_string(), u))
        .collect()
}

fn sure(texts: &[&str]) -> Vec<(String, bool)> {
    texts.iter().map(|t| ((*t).to_string(), false)).collect()
}

#[test]
fn a_hidden_text_at_the_place_of_a_visible_one_is_not_read() {
    for (visible, hidden) in [("60", "2.362"), ("6", "8"), ("60", "60"), ("H7", "H8")] {
        for (how, hide) in HIDE {
            for off in [0.0, 0.3, 0.8, -0.4] {
                let (on, not) = (
                    text(visible, 100.0, 200.0),
                    hide(&text(hidden, 100.0 + off, 200.0)),
                );
                let what = format!("{visible} over {hidden}, {how}, {off} beside it");
                assert_eq!(
                    read(&format!("{on}{not}")),
                    sure(&[visible]),
                    "{what}, last"
                );
                assert_eq!(
                    read(&format!("{not}{on}")),
                    sure(&[visible]),
                    "{what}, first"
                );
            }
        }
    }
}

#[test]
fn a_hidden_text_alone_is_not_read() {
    for (how, hide) in HIDE {
        assert_eq!(read(&hide(&text("60", 100.0, 200.0))), sure(&[]), "{how}");
    }
}

#[test]
fn a_text_beside_the_page_is_not_read() {
    let out = [(-300.0, 200.0), (100.0, 500.0), (700.0, 200.0)].map(|(x, y)| text("70", x, y));
    let inside = text("60", 100.0, 200.0);
    assert_eq!(read(&format!("{}{inside}", out.concat())), sure(&["60"]));
}

#[test]
fn a_text_with_a_hidden_part_is_unsure() {
    let behind = "BT /F1 10 Tf 1 0 0 1 100 200 Tm (60) Tj 3 Tr ( .004) Tj ET\n";
    assert_eq!(read(behind), [("60".to_string(), true)]);
    let before = "BT /F1 10 Tf 1 0 0 1 100 200 Tm 3 Tr (1) Tj 0 Tr (60) Tj ET\n";
    assert_eq!(read(before), [("60".to_string(), true)]);
    // Cut through the middle of a letter.
    let cut = format!("q 90 190 18 20 re W n\n{}Q\n", text("60", 100.0, 200.0));
    assert_eq!(read(&cut), [("60".to_string(), true)]);
}

#[test]
fn a_text_that_is_drawn_twice_is_read_once() {
    let one = text("60", 100.0, 200.0);
    assert_eq!(read(&format!("{one}{one}")), sure(&["60"]), "the same");
    let bold = text("60", 100.3, 200.0);
    assert_eq!(
        read(&format!("{one}{bold}")),
        sure(&["60"]),
        "as bold letters"
    );
    let outline = "BT /F1 10 Tf 2 Tr 1 0 0 1 100 200 Tm (6) Tj (0) Tj ET\n";
    assert_eq!(read(outline), sure(&["60"]), "filled, and with an outline");
    let other = text("60", 100.0, 220.0);
    assert_eq!(
        read(&format!("{one}{other}")),
        sure(&["60", "60"]),
        "two places"
    );
}

#[test]
fn letters_in_clip_paths_that_show_them_are_read_as_one_text() {
    // Helvetica: each digit is 5.56 points wide at 10 points.
    let letters: String = (0..3)
        .map(|i| {
            let x = 100.0 + 5.56 * f64::from(i);
            let clip = format!("q {x} 197 5.56 11 re W n\n");
            format!("{clip}{}Q\n", text(&(i + 4).to_string(), x, 200.0))
        })
        .collect();
    assert_eq!(read(&letters), sure(&["456"]));
}

#[test]
fn the_place_of_a_text_is_that_of_its_seen_part() {
    let page = with("BT /F1 10 Tf 1 0 0 1 100 200 Tm 3 Tr (1) Tj 0 Tr (60) Tj ET\n")
        .read()
        .expect("a drawing");
    let t = &page.texts[0];
    assert!(
        (t.at[0] - 105.56).abs() < 0.01 && (t.at[1] - 200.0).abs() < 0.01,
        "{t:?}"
    );
    assert!((t.width - 11.12).abs() < 0.01, "{t:?}");
    assert_eq!(page.unseen, 1);
}

/// What stands on a layer that goes by a rule: hidden when that is known, unsure when it is not, never sure by mistake.
#[test]
fn a_layer_with_a_rule() {
    let sheet = |rule: &str, direct: bool| {
        let mut sheet = with(&format!("/OC /Rule BDC\n{}EMC\n", text("60", 100.0, 200.0)));
        sheet.more.push(rule.into());
        if direct {
            sheet.resources = "/Properties << /Rule << /Type /OCMD /OCGs [6 0 R] >> >>";
        } else {
            sheet.resources = "/Properties << /Rule 7 0 R >>";
        }
        let page = sheet.read().expect("a drawing");
        page.texts.iter().map(|t| t.unsure).collect::<Vec<_>>()
    };
    let off = "<< /Type /OCMD /OCGs [6 0 R] >>";
    assert_eq!(sheet(off, false), [], "all of its layers are off");
    assert_eq!(sheet(off, true), [true], "a rule in the resources");
    let expression = "<< /Type /OCMD /VE [/Not 5 0 R] >>";
    assert_eq!(
        sheet(expression, false),
        [true],
        "a rule that is an expression"
    );
}

#[test]
fn a_form_on_a_layer_and_a_form_with_a_box() {
    let form = |entries: &str| {
        let mut sheet = with(&format!("/Form Do\n{}", text("60", 100.0, 200.0)));
        let entries = format!(
            "/Type /XObject /Subtype /Form /Resources << /Font << /F1 4 0 R >> >> {entries}"
        );
        sheet
            .more
            .push(stream(&entries, &text("2.362", 100.0, 200.0)));
        sheet.resources = "/XObject << /Form 7 0 R >>";
        let page = sheet.read().expect("a drawing");
        page.texts
            .iter()
            .map(|t| (t.text.clone(), t.unsure))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        form("/BBox [0 0 600 400] /OC 6 0 R"),
        sure(&["60"]),
        "its layer is off"
    );
    assert_eq!(
        form("/BBox [0 0 50 50]"),
        sure(&["60"]),
        "its box is elsewhere"
    );
    assert_eq!(
        form("/BBox [0 0 600 400] /OC 5 0 R"),
        sure(&["2.362", "60"])
    );
}

/// The rule of pdf.js, whose texts the rules of the page were made for.
#[test]
fn where_one_text_ends_and_the_next_one_begins() {
    let row = |tj: &str| read(&format!("BT /F1 10 Tf 1 0 0 1 100 200 Tm {tj} ET\n"));
    assert_eq!(row("(60 H7) Tj"), sure(&["60 H7"]), "a space");
    assert_eq!(
        row("(.XX   .XXX) Tj"),
        sure(&[".XX", ".XXX"]),
        "three spaces"
    );
    assert_eq!(row("[(60) -300 (H7)] TJ"), sure(&["60 H7"]), "a gap");
    assert_eq!(
        row("[(60) -700 (H7)] TJ"),
        sure(&["60", "H7"]),
        "a wide gap"
    );
    assert_eq!(
        row("(.01 X ) Tj 0.8 0 0 0.8 127 201 Tm (45) Tj"),
        sure(&[".01 X 45"]),
        "another size and height"
    );
    assert_eq!(
        row("(60) Tj 0 -12 Td (70) Tj"),
        sure(&["60", "70"]),
        "another line"
    );
    // Letters that are stretched to twice their width: the gap counts by the width too.
    assert_eq!(
        row("2 0 0 1 100 200 Tm [(60) -500 (H7)] TJ"),
        sure(&["60 H7"]),
        "stretched"
    );
}

/// The fill comes first, then the outline as a second text (#180).
#[test]
fn a_text_with_a_clear_fill_and_an_outline() {
    let states = "/ExtGState << /Fill << /ca 0 >> /Line << /CA 0 >> /Both << /ca 0 /CA 0 >> >>";
    let show = |content: &str| {
        let sheet = Sheet {
            resources: states,
            ..with(content)
        };
        let page = sheet.read().expect("a drawing");
        let found: Vec<String> = texts(&page).iter().map(|t| t.0.to_string()).collect();
        (found, page.unseen)
    };
    let read = |state: &str| show(&format!("{state} 2 Tr\n{}", text("R12", 100.0, 200.0)));
    let seen = vec!["R12".to_string()];
    assert_eq!(read("").0, seen);
    assert_eq!(read("/Fill gs").0, seen);
    assert_eq!(read("/Line gs").0, seen);
    assert_eq!(read("/Both gs"), (Vec::new(), 1));
    // In two pieces, each with its fill and its outline.
    let pieces = |state: &str| {
        show(&format!(
            "{state} 2 Tr\nBT /F1 10 Tf 1 0 0 1 100 200 Tm (12) Tj (5) Tj ET"
        ))
    };
    for state in ["", "/Fill gs", "/Line gs"] {
        assert_eq!(pieces(state), (vec!["125".to_string()], 0), "{state}");
    }
    assert_eq!(pieces("/Both gs"), (Vec::new(), 1));
    // A clear text before it has no outline: it stays one that nobody sees.
    let after = format!(
        "/Fill gs {} 2 Tr\n{}",
        text("CLEAR", 100.0, 300.0),
        text("R12", 100.0, 200.0)
    );
    assert_eq!(show(&after), (seen, 1));
}
