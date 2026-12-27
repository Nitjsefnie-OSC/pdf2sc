//! The answer to a file that is not saved yet. A size that nobody has confirmed stops the plugin; the page asks
//! earlier, so then the answer is for the case that all of them are right as they stand.
//! Provenance: original code.

use crate::here::{here, on_the_page};
use pdf2sc_plugin::build::num::{named, sizes_in};
use pdf2sc_plugin::build::{Stop, stop};
use pdf2sc_plugin::file::{self, File, Refused};
use pdf2sc_plugin::kept::Kept;
use pdf2sc_plugin::part::{self, Part};
use pdf2sc_plugin::row::Row;
use pdf2sc_plugin::table;
use serde_json::{Value, json};

const UNCONFIRMED: &str = "a size that nobody has confirmed";

/// The table as the plugin makes it for a new, empty design.
fn opened(file: File) -> (Kept, Vec<Row>) {
    let kept = table::opened(file, None, &[]);
    let rows = table::rows(&kept, &[]);
    (kept, rows)
}

/// A size as the list of the page counts it: `size 3: Ø9 mm`.
fn called(rows: &[Row], i: usize) -> String {
    match rows.get(i).map(|r| r.size.as_str()) {
        None | Some("" | "?") => format!("size {}", i + 1),
        Some(size) => format!("size {}: {}", i + 1, pdf2sc_plugin::short(size, 40)),
    }
}

/// The plugin does not even open the file.
fn refused(why: Refused) -> Value {
    let (Refused::Broken(why) | Refused::NotForUs(why)) = why;
    json!({"state": "cannot", "rule": "the plugin does not take this file", "about": "",
        "advice": on_the_page(&why), "sizes": [], "open": 0})
}

/// `state` is one of:
/// - `can`: it can be built. `look`: the sizes that the plugin does not tick by itself.
/// - `cannot`: `rule` says why, `about` where, `advice` what to do on the page. `sizes`: which ones, from 0.
/// - `open`: nobody can say before the open sizes are looked at.
///
/// `open` is how many dimensions the person still has to look at before the plugin builds.
pub fn answer(bytes: &[u8]) -> Value {
    let read = || file::read(bytes);
    let file = match read() {
        Ok(file) => file,
        Err(why) => return refused(why),
    };
    let all = file.dimensions.iter().enumerate();
    let open: Vec<usize> = all.filter(|(_, d)| !d.confirmed).map(|(i, _)| i).collect();
    if file.dimensions.is_empty() {
        return json!({"state": "open", "open": 0});
    }
    let (kept, rows) = opened(file);
    match &kept.part {
        Part::Cannot(why) if why.rule == UNCONFIRMED => {}
        Part::Cannot(_) => return told(&kept, &rows, &open, open.len()),
        // What is still open, such as a note about the material, does not stop the plugin.
        Part::Can(_) => return told(&kept, &rows, &open, 0),
    }
    let mut file = match read() {
        Ok(file) => file,
        Err(why) => return refused(why),
    };
    for d in &mut file.dimensions {
        d.confirmed = true;
    }
    let (kept, rows) = opened(file);
    told(&kept, &rows, &open, open.len())
}

/// `waits`: how many dimensions are still open, when that matters.
fn told(kept: &Kept, rows: &[Row], open: &[usize], waits: usize) -> Value {
    let cannot = |why: &Stop| {
        let sizes: Vec<usize> = sizes_in(&why.about).collect();
        if sizes.iter().any(|i| open.contains(i)) {
            // The person looks at this size anyway, and the answer can be another one then.
            return json!({"state": "open", "open": open.len()});
        }
        json!({"state": "cannot", "rule": why.rule, "about": named(&why.about, |i| called(rows, i)),
            "advice": here(&why.rule), "sizes": sizes, "open": waits})
    };
    let plan = match &kept.part {
        Part::Cannot(why) => return cannot(why),
        Part::Can(plan) => plan,
    };
    if part::room(plan, 0).is_err() {
        return cannot(&stop("more steps than SolidCraft allows for one click", ""));
    }
    let look = part::waiting(plan, rows);
    // Where no tick is possible, the number has to be made right first.
    let never = |i: &&usize| rows.get(**i).is_none_or(|r| r.call.is_none());
    if let Some(i) = look.iter().find(never) {
        return cannot(&stop("a size that the plugin cannot take", &named_size(*i)));
    }
    let look: Vec<String> = look.iter().map(|i| called(rows, *i)).collect();
    json!({"state": "can", "look": look, "assumed": !plan.assumed.is_empty(), "open": waits})
}

/// How the text of a stop names a size.
fn named_size(i: usize) -> String {
    format!("{{{i}}}")
}
