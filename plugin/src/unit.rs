//! The unit of the file, who said it, and how large the part is with it, in both units: a wrong unit makes a part
//! 25.4 times too large or too small, so the person sees this before anything is made.
//! Provenance: original code, the same rules as web/page/unit.js of this repository.

use crate::file::{Dimension, File, Kind, Unit, UnitFrom, Who};
use crate::measure::tidy;

/// Whether somebody said the unit: a person chose it, or it was read on the drawing. What a program filled in is a guess.
pub fn is_known(file: &File) -> bool {
    let said = [UnitFrom::Person, UnitFrom::Drawing];
    file.drawing.unit.is_some() && file.drawing.unit_from.is_some_and(|f| said.contains(&f))
}

/// The largest size that is known: "50 mm wide (1.97 in)". Numbers that a program joined to no line, and
/// radii, count only when there is nothing else. A length that lies level on the drawing is a width; of others nobody knows.
fn overall(file: &File, unit: Unit) -> Option<String> {
    let known = |loose: bool, radius: bool| {
        let fits = move |d: &&Dimension| match d.kind {
            Kind::Length | Kind::Diameter => {
                loose || !d.points.is_empty() || d.read_by.who == Who::Person
            }
            Kind::Radius => radius,
            Kind::Angle | Kind::Note => false,
        };
        let sizes = file.dimensions.iter().filter(fits);
        sizes
            .filter_map(|d| Some((d, d.value?)))
            .reduce(|a, b| if b.1 > a.1 { b } else { a })
    };
    let (d, value) = known(false, false)
        .or_else(|| known(true, false))
        .or_else(|| known(true, true))?;
    let level = |p: [f64; 2], q: [f64; 2]| {
        let way = (q[1] - p[1]).atan2(q[0] - p[0]) + file.drawing.turn.to_radians();
        way.sin().abs() < 0.1
    };
    let way = match (d.kind, d.points.as_slice()) {
        (Kind::Diameter, _) => "across",
        (Kind::Radius, _) => "in radius",
        (_, &[p, q]) if level(p, q) => "wide",
        _ => "long",
    };
    let (other, sign) = if unit == Unit::Inch {
        (value * 25.4, "mm")
    } else {
        (value / 25.4, "in")
    };
    let places = if other < 0.1 { 4 } else { 2 };
    Some(format!(
        "{} {} {way} ({} {sign})",
        tidy(value, 4),
        unit.sign(),
        tidy(other, places)
    ))
}

/// One line for the person; none when the file names no unit.
pub fn line(file: &File) -> Option<String> {
    let unit = file.drawing.unit?;
    let word = if unit == Unit::Inch {
        "inches"
    } else {
        "millimeters"
    };
    let from = match file.drawing.unit_from {
        Some(UnitFrom::Person) => ", chosen by a person",
        Some(UnitFrom::Drawing) => ", from the drawing",
        Some(UnitFrom::LastTime) => {
            ", filled in as last time: please check. If it is wrong, change it on the web page"
        }
        Some(UnitFrom::Default) => {
            ", filled in: please check. If it is wrong, change it on the web page"
        }
        None => "",
    };
    let size = overall(file, unit).map_or(String::new(), |s| format!(" Largest size: {s}."));
    Some(format!("The drawing is in {word}{from}.{size}"))
}
