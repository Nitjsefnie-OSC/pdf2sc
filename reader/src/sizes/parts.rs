//! A list of parts without lines around it: a row of heads such as ITEM, PART NO and NAME, and rows of cells below or above it. No
//! number in it is a size. A list with lines around it is a table (`blocks.rs`).
//! Provenance: port of `web/page/read-parts.js`, of this repository.

use super::pattern::patterns;
use super::run::{Run, over};
use std::collections::HashSet;

patterns! {
    /// What only a list of parts or a title block has as a head, and what stands beside it there.
    KEY = any_case(r"^(?:ITEM|POS\.?|QTY\.?|QUANTITY|REQ'?D|MENGE|(?:ITEM|PART|FIND|STOCK|TEILE?|SACH)[ -]?(?:NO|NR|NUMBER|NUMMER)\.?|P/N|PN)$");
    HEAD = any_case(r"^(?:DESCRIPTION|(?:PART )?NAME|PART|TITLE|MATERIAL|MAT'?L|REMARKS|VENDOR|BENENNUNG|BEZEICHNUNG|WERKSTOFF)$");
}

/// No page takes long because of them.
const KEYS: usize = 20;
const ROWS: usize = 100;

/// The runs of all such lists. A row has a cell in the column of `key` and at least one more under the heads.
pub fn in_parts(runs: &[Run]) -> HashSet<usize> {
    let mut out = HashSet::new();
    let keys = runs.iter().filter(|r| KEY.is(&r.text)).take(KEYS);
    for key in keys {
        let alike = |r: &Run| r.same_way(key) && (r.size - key.size).abs() < 0.15 * key.size;
        let near: Vec<usize> = (0..runs.len()).filter(|i| alike(&runs[*i])).collect();
        let row = |y: f64| {
            let level = move |i: &usize| (runs[*i].y - y).abs() < 0.3 * key.size;
            near.iter().copied().filter(level)
        };
        let is_head = |i: &usize| KEY.is(&runs[*i].text) || HEAD.is(&runs[*i].text);
        let heads: Vec<usize> = row(key.y).filter(is_head).collect();
        if heads.len() < 2 {
            continue;
        }
        let column: Vec<f64> = near
            .iter()
            .map(|i| &runs[*i])
            .filter(|r| over(r, key) > 0.0)
            .map(|r| r.y)
            .collect();
        for way in [-1.0, 1.0] {
            let mut last = key.y;
            for _ in 0..ROWS {
                let away = |y: &f64| way * (y - last);
                let close = |y: &&f64| away(y) > 0.8 * key.size && away(y) < 3.0 * key.size;
                let next = column.iter().filter(close);
                let Some(next) = next.min_by(|a, b| away(a).total_cmp(&away(b))) else {
                    break;
                };
                let under = |i: &usize| heads.iter().any(|h| over(&runs[*h], &runs[*i]) > 0.0);
                let cells: Vec<usize> = row(*next).filter(under).collect();
                if cells.len() < 2 {
                    break;
                }
                out.extend(heads.iter().chain(&cells));
                last = *next;
            }
        }
    }
    out
}
