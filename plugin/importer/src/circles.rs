//! A circle with a number or a sign in it was taken as one of an inspection and left out (#366). When it stands inside of a view it can be
//! a hole of the part: then the name says "CHECK: ", and a row says which circle it was and where. With "Stop and tell me" it is a
//! question. Signs that are drawn as lines have a row too, because nobody has read them.
//! Provenance: original code; where the views are, `plugin/src/sketches.rs` says.

use crate::part::Why;
use pdf2sc_plugin::file::File;
use pdf2sc_plugin::sketches::Sketches;
use pdf2sc_reader::sizes::Numbered;
use std::collections::BTreeSet;

/// The reason of the importer itself (reasons.txt).
pub const CAN_BE_A_HOLE: &str = "a circle with a number in it that can be a hole";
/// So many are told one by one behind the row.
const MOST: usize = 12;

/// One of them. The view is not known when none was found on the sheet.
struct InView<'a> {
    number: &'a str,
    view: Option<usize>,
    /// From the left side of its view to the right one and from the lower one to the upper one, as shares.
    at: Option<[f64; 2]>,
}

impl InView<'_> {
    fn what(&self) -> &str {
        if self.number.is_empty() {
            "a sign"
        } else {
            self.number
        }
    }

    fn told(&self) -> String {
        let view = self.view.map_or("a view".into(), |n| format!("view {n}"));
        let place = self.at.map_or(String::new(), |[x, y]| {
            let [x, y] = [x, y].map(|n| (100.0 * n).round());
            format!(", {x} % of its width from the left and {y} % of its height from below")
        });
        format!("The circle with {} is in {view}{place}.", self.what())
    }
}

fn where_all(all: &[InView]) -> String {
    let views: BTreeSet<Option<usize>> = all.iter().map(|c| c.view).collect();
    match views.iter().copied().collect::<Vec<_>>()[..] {
        [Some(view)] => format!("view {view}"),
        [None] => "a view".into(),
        _ => format!("{} views", views.len()),
    }
}

/// The row about the circles that were left out inside of the views, and what stands behind it. `file`: with its views where they are
/// drawn.
pub fn in_views(file: &File, numbered: &[Numbered]) -> Option<[String; 2]> {
    if numbered.is_empty() {
        return None;
    }
    let views = Sketches::new(file, false);
    let one = |n: &'_ Numbered| match &views {
        Some(views) => views.place_of(n.centre).map(|(v, at)| (Some(v), Some(at))),
        // Another look at the sheet can still find some.
        None => (!n.outside).then_some((None, None)),
    };
    let all = numbered.iter().filter_map(|n| {
        let (view, at) = one(n)?;
        let number = n.number.as_str();
        Some(InView { number, view, at })
    });
    let all: Vec<InView> = all.collect();
    let place = where_all(&all);
    let row = match all.as_slice() {
        [] => return None,
        [one] => format!("The circle with {} in {place}: is it a hole?", one.what()),
        _ => {
            let unread = all.iter().filter(|c| c.number.is_empty()).count();
            let what = match unread {
                0 => "numbers",
                n if n == all.len() => "signs",
                _ => "numbers or signs",
            };
            format!(
                "{} circles with {what} in {place}: is one a hole?",
                all.len()
            )
        }
    };
    let mut more: Vec<String> = all.iter().take(MOST).map(InView::told).collect();
    if all.len() > MOST {
        more.push(format!("There are {} more.", all.len() - MOST));
    }
    more.push(
        "It was taken as a number that an inspector puts beside a size, so it is not in the part. If the drawing shows a hole there, cut it into the part."
            .into(),
    );
    Some([row, more.join(" ")])
}

/// Why there is no part when nothing may be guessed. `circles`: the row, and what stands behind it.
pub fn asked([row, more]: &[String; 2]) -> Why {
    Why {
        about: row.clone(),
        more: more.clone(),
        ..Why::new(CAN_BE_A_HOLE)
    }
}

/// The row about signs in circles whose digits are drawn as lines.
pub fn unread(numbered: &[Numbered]) -> Option<[String; 2]> {
    let n = numbered.iter().filter(|n| n.number.is_empty()).count();
    let row = format!("Assumed: {n} unread signs in circles are inspection numbers");
    let more = "They are drawn as lines, and nobody has read them. A letter in a circle, such as M or L, changes what the size beside it means. Compare these sizes with the drawing.";
    (n > 0).then(|| [row, more.into()])
}
