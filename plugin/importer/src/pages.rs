//! The pages and sheets of the drawing that nobody has read (#301): only the first page of a file is. What the others show is not in the
//! part, so its name says "CHECK: ", and a row names them.
//! Provenance: original code; what the title block says of its sheets, `reader/src/sizes/sheets.rs` reads.

use crate::points::ROW;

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
/// many the file has; `said`: the number of this sheet and how many there are, as the sheet says it.
pub fn not_read(pages: usize, said: Option<[u32; 2]>) -> Vec<[String; 2]> {
    let mut out = Vec::new();
    if pages > 1 {
        let more = format!("Only page 1 of the {pages} pages of this file was read. {SHOW}");
        out.push([row("page", 1, pages), more]);
    }
    let said = said.map(|s| s.map(|n| n as usize));
    if let Some([number, of]) = said.filter(|s| s[1] > pages) {
        let has = match pages {
            1 => "1 page".to_string(),
            n => format!("{n} pages"),
        };
        let more = format!(
            "The drawing says that it is sheet {number} of {of}, and this file has {has}. {SHOW}"
        );
        out.push([row("sheet", number, of), more]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_not_read_is_named() {
        let rows = |pages, said| -> Vec<String> {
            let all = not_read(pages, said).into_iter();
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
    fn a_row_is_short_enough_to_be_read_whole() {
        for said in [[1, 999], [500, 999], [999, 999], [0, 2]] {
            for [row, more] in not_read(9999, None).iter().chain(&not_read(1, Some(said))) {
                assert!(row.chars().count() <= ROW, "{row}");
                assert!(more.chars().count() < 900, "{more}");
            }
        }
    }
}
