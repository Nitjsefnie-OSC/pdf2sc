//! A sheet on which an inspector put a number in a circle beside each size (#366), all the way to the part. The plate is the made-up
//! one of `color_tests`. Original code.

use crate::both_tests::common::{drawn::round, text};
use crate::color_tests::{VOLUME, with};
use crate::tests::{MODEL, StandIn};
use crate::{Opened, open};
use serde_json::Value;

/// Circles in black, as the edges are, at the sizes of the plate: 5 points from the 100, the 50, the 25 and the 10.
fn marks() -> String {
    let places = [
        ("7", 200.0, 104.0),
        ("8", 150.0, 305.0),
        ("12", 40.0, 178.0),
        ("14", 468.0, 120.0),
    ];
    let one = |(number, x, y): (&str, f64, f64)| {
        let wide = number.len() as f64;
        round(x, y, 4.0 + 1.8 * wide) + &text(number, x - 2.78 * wide, y - 3.5)
    };
    places.map(one).concat()
}

fn opened(more: &str) -> (Value, Value) {
    let plain = crate::color_tests::built(with("0.6 0 0", "")).expect("a part");
    let volume = plain.solid.volume();
    assert!((volume / VOLUME - 1.0).abs() < 1e-3, "{volume}");
    let mut host = StandIn::new(&plain.solid);
    let bytes = with("0.6 0 0", more);
    let Opened { design, report } = open(bytes, "x.pdf", MODEL, &mut host).expect("opened");
    (serde_json::from_str(&design).expect("a design"), report)
}

#[test]
fn a_sheet_with_circles_gives_the_same_part() {
    let ((plain, _), (design, report)) = (opened(""), opened(&marks()));
    let summary = report["summary"].as_str().unwrap_or_default();
    assert!(summary.starts_with("The part is built"), "{report:#}");
    assert_eq!(design["name"], plain["name"]);
    assert_eq!(design["parameters"], plain["parameters"]);
    let rows = report["items"].to_string();
    assert!(
        rows.contains("4 numbers in circles were taken as an inspection plan"),
        "{rows}"
    );
}
