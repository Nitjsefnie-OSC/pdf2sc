//! The pages and sheets of the drawing that nobody has read (#301): only the first page of a file is. What the others show is not in the
//! part, so its name says "CHECK: ", and a row names them.
//! Provenance: original code; what the title block says of its sheets, `reader/src/sizes/facts/sheets.rs` reads.

use crate::points::ROW;
use pdf2sc_plugin::short;
use pdf2sc_reader::sizes::{Fact, SheetsSaid, Sure};

/// Letters of a text of the sheet that is shown.
const LONG: usize = 80;

/// `2 to 4`, `1 and 3`: all numbers from 1 to `of` but this one, and how many they are.
fn others(number: usize, of: usize) -> (String, usize) {
    let range = |from: usize, to: usize| match to.checked_sub(from) {
        None => None,
        Some(0) => Some(from.to_string()),
        Some(1) => Some(format!("{from} and {to}")),
        Some(_) => Some(format!("{from} to {to}")),
    };
    let both = [range(1, number.saturating_sub(1)), range(number + 1, of)];
    let both: Vec<String> = both.into_iter().flatten().collect();
    // "1 and 2 and 4" is read wrongly.
    let list = match both.as_slice() {
        [a, b] => format!("{}, {b}", a.replace(" and ", ", ")),
        _ => both.concat(),
    };
    let many = of - usize::from((1..=of).contains(&number));
    (list, many)
}

/// `what`: page or sheet.
fn row(what: &str, number: usize, of: usize) -> String {
    let (list, many) = others(number, of);
    if many == 1 {
        return format!("Look here: {what} {list} was not read and is not in the part");
    }
    let row = format!("Look here: {what}s {list} were not read and are not in the part");
    if row.chars().count() <= ROW {
        row
    } else {
        format!("Look here: {many} {what}s were not read and are not in the part")
    }
}

const SHOW: &str = "What the others show is not in the part, and it can change the part: another view, a hole, a cut. Compare the part with them. A parts list or a cover counts as not read too.";

/// The rows, each with what stands behind it: none when the drawing has one page and does not say that there are more. `pages`: how
/// many the file has; `said`: what the texts of the sheet say about it.
pub fn not_read(pages: usize, said: &Fact<SheetsSaid>) -> Vec<[String; 2]> {
    let mut out = Vec::new();
    if pages > 1 {
        let more = format!("Only page 1 of the {pages} pages of this file was read. {SHOW}");
        out.push([row("page", 1, pages), more]);
    }
    let has = match pages {
        0 | 1 => "1 page".to_string(),
        n => format!("{n} pages"),
    };
    let text = said.by.first().map_or("", String::as_str);
    let text = short(text, LONG);
    match said.value.map(|s| (s.this, s.of as usize)) {
        Some((_, of)) if of <= pages.max(1) => {}
        Some((Some(number), of)) => {
            let more = format!(
                "The drawing says that it is sheet {number} of {of}, and this file has {has}. {SHOW}"
            );
            out.push([row("sheet", number as usize, of), more]);
        }
        // SEE SHEET 2: nobody knows which one this is.
        Some((None, of)) => {
            let row = format!("Look here: sheet {of} was not read and is not in the part");
            out.push([row, format!("The drawing says \"{text}\". {SHOW}")]);
        }
        None if said.sure == Sure::Asked => {
            let row = "Look here: the drawing has more sheets, and only this one was read";
            let texts: Vec<String> = said.by.iter().take(3).map(|t| short(t, LONG)).collect();
            let more = format!(
                "It counts them in ways that do not agree: {}. {SHOW}",
                texts.join("; ")
            );
            out.push([row.into(), more]);
        }
        None => {}
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fact(said: Option<[u32; 2]>) -> Fact<SheetsSaid> {
        Fact {
            value: said.map(|[this, of]| SheetsSaid {
                this: Some(this),
                of,
                at_least: false,
            }),
            sure: said.map_or(Sure::Unsaid, |_| Sure::Sure),
            by: Vec::new(),
            why: String::new(),
        }
    }

    #[test]
    fn what_was_not_read_is_named() {
        let rows = |pages, said| -> Vec<String> {
            let all = not_read(pages, &fact(said)).into_iter();
            all.map(|[row, _]| row).collect()
        };
        assert!(rows(1, None).is_empty());
        assert!(rows(1, Some([1, 1])).is_empty());
        let one = "Look here: page 2 was not read and is not in the part";
        assert_eq!(rows(2, None), [one]);
        assert_eq!(rows(2, Some([1, 2])), [one], "said once");
        for (pages, said, is) in [
            (3, None, "pages 2 and 3 were"),
            (9, None, "pages 2 to 9 were"),
            (1, Some([1, 2]), "sheet 2 was"),
            (1, Some([2, 2]), "sheet 1 was"),
            (1, Some([2, 3]), "sheets 1, 3 were"),
            (1, Some([3, 7]), "sheets 1, 2, 4 to 7 were"),
            (1, Some([5, 3]), "sheets 1 to 4 were"),
        ] {
            let all = rows(pages, said);
            assert_eq!(all.len(), 1);
            assert!(all[0].contains(is), "{all:?}");
        }
        assert_eq!(rows(2, Some([1, 5])).len(), 2);
    }

    #[test]
    fn a_sheet_that_does_not_count_itself_is_said_once_too() {
        let mut said = fact(None);
        said.value = Some(SheetsSaid {
            this: None,
            of: 2,
            at_least: true,
        });
        let sheet = "Look here: sheet 2 was not read and is not in the part";
        let rows = not_read(1, &said);
        assert!(rows.len() == 1 && rows[0][0] == sheet, "{rows:?}");
        let page = "Look here: page 2 was not read and is not in the part";
        let rows = not_read(2, &said);
        assert!(rows.len() == 1 && rows[0][0] == page, "{rows:?}");
        (said.value, said.sure) = (None, Sure::Asked);
        said.by = vec!["SHEET 1 OF 2".into(), "SHEET 1 OF 3".into()];
        let [[row, more]] = &not_read(1, &said)[..] else {
            panic!("one row")
        };
        assert!(row.chars().count() <= ROW && more.contains("SHEET 1 OF 3"));
    }

    #[test]
    fn a_row_is_short_enough_to_be_read_whole() {
        for said in [[1, 999], [500, 999], [999, 999], [0, 2]] {
            for [row, more] in not_read(9999, &fact(None))
                .iter()
                .chain(&not_read(1, &fact(Some(said))))
            {
                assert!(row.chars().count() <= ROW, "{row}");
                assert!(more.chars().count() < 900, "{more}");
            }
        }
    }
}
