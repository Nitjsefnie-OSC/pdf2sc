//! A table of the sizes that a drawing names by letters: the sheet says that it has one.
//! Provenance: original code.

use super::Sizes;
use super::areas::Why;
use super::asides::{Aside, Topic, plain};

/// A table with letters and numbers in its cells, which is no table of holes that was read: the sizes of the drawing that are
/// named by a letter stand there, and none of them is read yet.
pub fn tables(sizes: &Sizes) -> Option<Aside> {
    let cells = sizes.left.iter().filter(|l| l.why == Why::Table && !l.used);
    let cells: Vec<&str> = cells.map(|l| l.text.trim()).collect();
    let is_letter = |t: &&&str| t.len() == 1 && t.bytes().all(|c| c.is_ascii_uppercase());
    let mut letters: Vec<&str> = cells.iter().filter(is_letter).copied().collect();
    letters.sort_unstable();
    letters.dedup();
    let is_number = |t: &&&str| {
        t.contains(|c: char| c.is_ascii_digit()) && t.replace(',', ".").parse::<f64>().is_ok()
    };
    let numbers = cells.iter().filter(is_number).count();
    (letters.len() >= 2 && numbers >= 3).then(|| Aside {
        topic: Topic::Tables,
        text: format!(
            "This sheet has a table of sizes ({numbers} numbers). A size that the drawing names by a letter stands there, and is not read: take it from the table."
        ),
        each: plain(vec![numbers.to_string()]),
    })
}
