//! A part whose drawing goes on, on a sheet that was not read: the report says which pages are missing or what the sheet says of
//! them, and the name of the part begins with CHECK, because what the other sheet shows is not in the part.
//! Provenance: original code (#311); the count of the sheets is a fact of `reader/src/sizes/facts/sheets.rs`.

use pdf2sc_plugin::short;
use pdf2sc_reader::Page;
use pdf2sc_reader::sizes::{Sizes, Sure, sheet_facts};

/// Letters of the text of the sheet that is shown.
const LONG: usize = 80;
const MORE: &str = "What another sheet shows, such as a hole on the far side or a second view, is not in the part.";

/// The row of the report, and what stands behind it. `pages`: of the file, of which the first one is read.
pub fn row(page: &Page, sizes: &Sizes, pages: usize) -> Option<[String; 2]> {
    match pages {
        0 | 1 => {}
        2 => {
            return Some([
                "Check the part: page 2 of this PDF was not read".into(),
                MORE.into(),
            ]);
        }
        n => {
            let row = format!("Check the part: pages 2 to {n} of this PDF were not read");
            return Some([row, MORE.into()]);
        }
    }
    let fact = sheet_facts(page, sizes).sheets;
    let goes_on = match (&fact.value, fact.sure) {
        (Some(said), _) => said.of > 1 || said.at_least,
        (None, sure) => sure == Sure::Asked,
    };
    let said = fact
        .by
        .first()
        .map(|by| format!("The sheet says \"{}\". ", short(by, LONG)));
    goes_on.then(|| {
        let row = "Check the part: its drawing has more sheets than this one";
        [row.into(), format!("{}{MORE}", said.unwrap_or_default())]
    })
}
