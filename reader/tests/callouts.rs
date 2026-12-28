//! What belongs to a size and what is a size of its own, where texts stand close to each other (#201). All sheets are made here.
//! Original code.

mod common;

use common::drawn::{one, read, two};
use common::{text, with};
use pdf2sc_reader::sizes::{Kind, Sizes};

fn notes(all: &Sizes) -> Vec<&str> {
    all.notes.iter().map(|n| n.text.as_str()).collect()
}

/// A level line below the first row, with a slash at each end.
const DIMENSION: &str =
    "95 196.5 m 170 196.5 l S 93 194.5 m 97 198.5 l S 168 194.5 m 172 198.5 l S\n";

/// TYP below or behind a chamfer counts for it. Near two of them nobody knows for which.
#[test]
fn typ_belongs_to_the_one_chamfer_beside_it() {
    let note = |x: f64| text("1.25 X 45\\260", x, 200.0);
    for typ in ["\\(TYP\\)", "TYP", "TYP.", "TYPICAL"] {
        let below = read(&(note(100.0) + &text(typ, 105.0, 187.0)));
        assert_eq!(notes(&below), ["1.25 X 45° TYP"], "{typ}");
    }
    // The landing of its leader ends beside the note and runs through no letter.
    let landing = "60 195 m 98 195 l S\n";
    let led = read(&(note(100.0) + landing + &text("\\(TYP\\)", 105.0, 187.0)));
    assert_eq!(notes(&led), ["1.25 X 45° TYP"]);
    for more in [
        // A dimension line between the two rows, a second note, another kind of note.
        note(100.0) + DIMENSION + &text("TYP", 105.0, 187.0),
        note(100.0) + &text("1.00 X 45\\260", 100.0, 174.0) + &text("TYP", 105.0, 187.0),
        text("SEE NOTE 5", 100.0, 200.0) + &text("TYP", 105.0, 187.0),
        // It stands above.
        note(100.0) + &text("TYP", 105.0, 213.0),
    ] {
        let all = read(&more);
        let joined = notes(&all).iter().any(|n| n.ends_with(" TYP"));
        assert!(!joined, "{more}: {:?}", notes(&all));
    }
}

/// A Ø as lines, before a number that begins at x: a round of short strokes, and a line through it.
fn sign(x: f64, y: f64) -> String {
    let (x, y) = (x - 6.0, y + 3.5);
    let at = |i: i32| {
        let turn = f64::from(i) * std::f64::consts::TAU / 24.0;
        format!("{:.3} {:.3}", x + 3.1 * turn.cos(), y + 3.1 * turn.sin())
    };
    let round: String = (1..=24).map(|i| format!("{} l ", at(i))).collect();
    let line = format!("{} {} m {} {} l S\n", x - 2.0, y - 4.8, x + 2.0, y + 4.8);
    format!("{} m {round}S\n{line}", at(0))
}

/// Two diameters on one line, each at its own dimension line: the second sign is that of the second number.
#[test]
fn two_drawn_signs_are_two_sizes() {
    let number = |said: &str, x: f64| sign(x, 200.0) + &text(said, x, 200.0);
    let page = with(&(two() + &number("6.20", 100.0) + &number("8.40", 136.0)));
    let all = page.read().unwrap().sizes().unwrap();
    for (said, value) in [("Ø6.20", 6.2), ("Ø8.40", 8.4)] {
        let size = one(&all, said);
        assert_eq!((size.kind, size.value), (Kind::Diameter, Some(value)));
    }
}
