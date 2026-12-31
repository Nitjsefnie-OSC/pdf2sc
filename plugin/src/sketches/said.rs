//! What a person has to know of the dimensions in the sketches of a sheet without a part (#359), and how to go on with them.
//! The importer says it in its report and the page before it saves, with the same words.
//! Provenance: original code; which size drives a sketch is decided in held.rs beside it.

use super::sized::Told;
use crate::measure::tidy;

/// So many sizes that do not fit get a row of their own.
const EACH: usize = 6;

/// `size`: how a size is written, by its number in the file. `inch`: the unit of the drawing. Each row, and what stands behind it.
pub fn rows(told: &Told, size: &dyn Fn(usize) -> String, inch: bool) -> Vec<[String; 2]> {
    let mut out = Vec::new();
    let listed = |all: &[usize]| all.iter().map(|i| size(*i)).collect::<Vec<_>>().join(", ");
    let more = "The number does not agree with the lines of the drawing or with the other sizes. The sketch keeps its shape, and there this dimension only measures: correct the size that is wrong.";
    for off in told.off.iter().take(EACH) {
        let now = match (off.is_angle, inch) {
            (true, _) => format!("{} deg", tidy(off.now, 2)),
            (false, true) => format!("{} in", tidy(off.now / 25.4, 3)),
            (false, false) => format!("{} mm", tidy(off.now, 2)),
        };
        let row = format!("Check {}: the sketch has {now} there", size(off.size));
        out.push([row, more.into()]);
    }
    if let Some(rest) = told.off.get(EACH..).filter(|rest| !rest.is_empty()) {
        let rest: Vec<usize> = rest.iter().map(|o| o.size).collect();
        let row = format!(
            "Check {} more sizes: the sketch has others there",
            rest.len()
        );
        out.push([row, format!("They are {}. {more}", listed(&rest))]);
    }
    match told.follow.as_slice() {
        [] => {}
        [one] => out.push([
            format!("A change of {} moves nothing: the others say it", size(*one)),
            "It follows from the other sizes, so in the sketch it only measures. Change one of those.".into(),
        ]),
        all => out.push([
            format!("A change of {} sizes moves nothing: the others say them", all.len()),
            format!("They follow from the other sizes, so in the sketch they only measure: {}.", listed(all)),
        ]),
    }
    for (view, n) in &told.loose {
        let row = match n {
            1 => format!("1 place of view {view} has no size: it stays as it is drawn"),
            n => format!("{n} places of view {view} have no size: they stay as they are drawn"),
        };
        let more = "When you change a size, the rest of the outline moves, and what no size holds does not. In the sketch such a point is fixed: give it a dimension, and take the fixing away.";
        out.push([row, more.into()]);
    }
    if !told.without.is_empty() {
        let row = match told.without.as_slice() {
            [one] => format!(
                "{} is only in Parameters: it has no place in a sketch",
                size(*one)
            ),
            all => format!(
                "{} sizes are only in Parameters, and in no sketch",
                all.len()
            ),
        };
        let more = format!(
            "The two places that it measures were not found, or it does not fit the scale of its view: {}.",
            listed(&told.without)
        );
        out.push([row, more]);
    }
    if told.there == 0 {
        return out;
    }
    let more = "Its dimensions are the sizes in Parameters. Change a size there, and the outline follows. To make a part, choose Extrude and the outline.";
    out.push([
        "Or extrude the sketch: it has the dimensions of the drawing".into(),
        more.into(),
    ]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sketches::Off;

    /// So many signs of a row are seen in SolidCraft (plugin/importer/src/points.rs).
    const ROW: usize = 68;

    #[test]
    fn each_row_can_be_read_whole() {
        let size = |i: usize| ["1234.56 mm", "\u{d8}123.456 in"][i % 2].to_string();
        let told = Told {
            there: 20,
            off: (0..9)
                .map(|i| Off {
                    size: i,
                    is_angle: i == 3,
                    now: 1234.5678,
                })
                .collect(),
            follow: vec![1],
            without: vec![1],
            loose: vec![(12, 1), (13, 99)],
        };
        let rows = rows(&told, &size, true);
        assert_eq!(rows.len(), 6 + 1 + 1 + 2 + 1 + 1);
        for [row, _] in &rows {
            assert!(row.chars().count() <= ROW, "{row}");
        }
        assert!(rows[0][0].contains("the sketch has 48.605 in there"));
        assert!(rows[3][0].contains("1234.57 deg"), "{}", rows[3][0]);
        assert!(super::rows(&Told::default(), &size, false).is_empty());
    }
}
