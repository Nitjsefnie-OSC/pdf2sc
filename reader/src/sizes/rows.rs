//! What stands around a text about tolerances: the list of changes, the name of a value in a table, and lines that go on.
//! Provenance: port of `changesOf`, `namesOf`, `goesOn` and `under` in `web/page/read-general.js`, of this repository.

use super::letters::tidy;
use super::pattern::patterns;
use super::run::Run;
use super::statement::{For, Statement, statement};

/// Texts that can be the head of a list of changes.
const MOST: usize = 400;

patterns! {
    HEAD = any_case(r"^(?:REV(?:ISIONS?)?\.?|LTR\.?|ZONE|DESCRIPTION|DATE|APPROVED|APPR?D?\.?|BY|EC[NO]\.?|CHANGES?|ÄNDERUNG(?:EN)?|DATUM|NAME|INDEX|ZUST\.?)$");
    CHANGE = any_case(r"^(?:REV|LTR|ZONE|CHANGE|EC[NO]|ÄNDERUNG|INDEX|ZUST)");
    DATE = any_case(r"^\d{{1,4}}[-./]\d{{1,2}}[-./]\d{{1,4}}$|^\d{{1,2}}[ -]?[A-ZÄ]{{3,9}}\.?[ ,-]*\d{{2,4}}$");
    /// 12/2026 says when a sheet was drawn (#115). Behind the word SCALE the same numbers are a scale.
    MONTH = new(r"^(?:0?[1-9]|1[0-2]) ?/ ?(?:19|20)\d\d$");
    MARK = any_case(r"^(?:[A-Z]|\d{{1,2}})$");
    /// Words that go on can say that it holds for something else: ON HOLES ONLY.
    ON = any_case(r"^\(?(?:ON|FOR|OF|AT|TO|FROM|ONLY|BETWEEN|EXCEPT|FÜR|AN|BEI|NUR|AUSSER)\b");
    GENERAL = any_case(r"GENERAL|ALLGEMEIN|FREIMA");
}

/// A month and its year, and nothing else.
pub fn is_month(text: &str) -> bool {
    MONTH.is(text.trim())
}

/// The list of changes of a sheet: its heads, and the dates and letters of its rows.
#[derive(Default)]
pub struct Changes {
    heads: Vec<Vec<usize>>,
    marks: Vec<usize>,
}

impl Changes {
    pub fn of(runs: &[Run]) -> Self {
        let mut rows: Vec<Vec<usize>> = Vec::new();
        let is_head = |i: &usize| HEAD.is(&tidy(&runs[*i].text));
        for i in (0..runs.len()).filter(is_head).take(MOST) {
            let same = |row: &&mut Vec<usize>| {
                let o = &runs[row[0]];
                (o.y - runs[i].y).abs() < 0.6 * o.size
            };
            match rows.iter_mut().find(same) {
                Some(row) => row.push(i),
                None => rows.push(vec![i]),
            }
        }
        rows.retain(|row| row.len() >= 3 && row.iter().any(|i| CHANGE.is(&tidy(&runs[*i].text))));
        let is_mark = |i: &usize| {
            let text = tidy(&runs[*i].text);
            DATE.is(&text) || MARK.is(&text)
        };
        let marks = match rows.is_empty() {
            true => Vec::new(),
            false => (0..runs.len()).filter(is_mark).collect(),
        };
        Self { heads: rows, marks }
    }

    /// Does this text stand in a row of the list? Its row has a date or the letter of a change, and a head reaches over it.
    pub fn has(&self, runs: &[Run], i: usize) -> bool {
        let r = &runs[i];
        let x = (r.x0 + r.x1) / 2.0;
        let over = |row: &Vec<usize>| {
            let from = row
                .iter()
                .map(|k| runs[*k].x0)
                .fold(f64::INFINITY, f64::min);
            let to = row
                .iter()
                .map(|k| runs[*k].x1)
                .fold(f64::NEG_INFINITY, f64::max);
            !row.contains(&i) && x > from - 2.0 * r.size && x < to + 6.0 * r.size
        };
        let in_row = |k: &usize| *k != i && (runs[*k].y - r.y).abs() < 0.6 * r.size;
        self.heads.iter().any(over) && self.marks.iter().any(in_row)
    }
}

/// The names that a value can belong to, as places in `labels`: the text on its row to the left, or what stands right above it. When
/// the text on its left is no known name (HOLES ±.002 below TOLERANCES) it has none.
pub fn names_of(i: usize, labels: &[(usize, Statement)], runs: &[Run]) -> Vec<usize> {
    let v = &runs[i];
    let row = |k: &usize| {
        let r = &runs[*k];
        *k != i && (r.y - v.y).abs() < 0.5 * v.size && r.same_way(v)
    };
    let label = |k: usize| labels.iter().position(|l| l.0 == k);
    let left = (0..runs.len()).filter(row).filter(|k| {
        let r = &runs[*k];
        r.x1 < v.x0 + 0.2 * v.size && v.x0 - r.x1 < 15.0 * v.size
    });
    let mut out = Vec::new();
    if let Some(beside) = left.reduce(|a, b| if runs[b].x1 > runs[a].x1 { b } else { a }) {
        let Some(name) = label(beside) else {
            return out;
        };
        out.push(name);
    } else {
        // A name can also stand on the right: ±0.5 | .XX below TOLERANCES.
        let right = (0..runs.len()).filter(row).filter(|k| {
            let r = &runs[*k];
            r.x0 > v.x1 - 0.2 * v.size && r.x0 - v.x1 < 4.0 * v.size
        });
        let next = right.reduce(|a, b| if runs[b].x0 < runs[a].x0 { b } else { a });
        let is_other = |k| label(k).is_some() || statement(&runs[k].text).unknown > 0;
        if next.is_some_and(is_other) {
            return out;
        }
    }
    let above = labels.iter().enumerate().filter(|(_, l)| {
        let r = &runs[l.0];
        let up = (r.y - v.y) / v.size;
        up > 0.7 && up < 2.6 && r.x0 < v.x1 && r.x1 > v.x0 && r.same_way(v)
    });
    out.extend(above.map(|(n, _)| n));
    out
}

/// Do words in the next line, or close beside, say that it holds for something else?
pub fn goes_on(i: usize, runs: &[Run]) -> bool {
    let r = &runs[i];
    runs.iter().enumerate().any(|(k, o)| {
        let down = (r.y - o.y) / r.size;
        k != i
            && o.x0 < r.x1 + 2.0 * r.size
            && o.x1 > r.x0 - 2.0 * r.size
            && down > -0.5
            && down < 2.2
            && o.same_way(r)
            && ON.is(&tidy(&o.text))
            && statement(&o.text).unknown > 0
    })
}

/// Does it give a value for a number of decimals?
pub fn is_placed(s: &Statement) -> bool {
    let placed = |of: &For| matches!(of, For::Decimals(Some(_)));
    s.rules.iter().any(|r| placed(&r.of))
}

/// TOLERANCE ±.002 below HOLE POSITIONS can belong to that line. Not when it says itself that it is general.
pub fn is_under(i: usize, s: &Statement, runs: &[Run]) -> bool {
    let r = &runs[i];
    if s.unless || s.standard.is_some() || is_placed(s) || GENERAL.is(&r.text) {
        return false;
    }
    runs.iter().enumerate().any(|(k, o)| {
        let up = (o.y - r.y) / r.size;
        k != i
            && o.x0 < r.x1
            && o.x1 > r.x0
            && up > 0.7
            && up < 2.6
            && o.same_way(r)
            && statement(&o.text).unknown > 0
    })
}
