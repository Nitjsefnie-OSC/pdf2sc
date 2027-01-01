//! A made-up part of three steps with the size over all of them, for the chains that add up only nearly (#301, #431).
//! Provenance: original code.

use super::sheet::{Drawing, across, box_of, down};
use serde_json::{Value, json};

/// Three steps with a total, seen from the front and from above, 300 points long. `lines`: how long they are on the paper; the last
/// one goes to the end. The sizes are the three steps, the total, the first height, the depth and the other two heights.
pub fn stepped(wide: [f64; 3], lines: [f64; 3], high: [f64; 3], total: f64) -> Value {
    let (x, y) = (100.0, 450.0);
    let by = 300.0 / total;
    let mut d = Drawing::new();
    d.solid.extend(box_of(x, 200.0, x + 300.0, 248.0));
    let mut outline = vec![[x, y]];
    let mut from = x;
    for (i, mm) in lines.into_iter().enumerate() {
        let to = if i == 2 { x + 300.0 } else { from + by * mm };
        let up = y - by * high[i];
        outline.extend([[from, up], [to, up]]);
        d.sizes.push(across(wide[i], from, to, 480.0));
        if i > 0 {
            d.solid.push([from, 200.0, from, 248.0]);
        }
        from = to;
    }
    outline.push([from, y]);
    for (i, a) in outline.iter().enumerate() {
        let b = outline[(i + 1) % outline.len()];
        d.solid.push([a[0], a[1], b[0], b[1]]);
    }
    d.sizes.push(across(total, x, x + 300.0, 500.0));
    d.sizes.push(down(high[0], y - by * high[0], y, 440.0));
    d.sizes.push(down(48.0 / by, 200.0, 248.0, 440.0));
    for (i, side) in [(1, 460.0), (2, 480.0)] {
        d.sizes.push(down(high[i], y - by * high[i], y, side));
    }
    d.file()
}

/// Three steps of 1.5 with a total of 4.8, in the unit of the file: the last one is 1.8 long when the part goes by the total.
/// `uneven`: drawn in other lengths, and the sheet calls itself not to scale.
pub fn rounded(unit: &str, uneven: bool) -> Value {
    let lines = if uneven {
        [2.2, 1.0, 1.6]
    } else {
        [1.5, 1.5, 1.8]
    };
    let mut file = stepped([1.5; 3], lines, [0.5, 1.25, 2.25], 4.8);
    file["drawing"]["unit"] = json!(unit);
    for size in file["dimensions"].as_array_mut().unwrap() {
        size["unit"] = json!(unit);
        size["confirmed"] = json!(true);
    }
    if uneven {
        file["drawing"]["title_block"]["scale"] = json!("NOT TO SCALE");
    }
    file
}
