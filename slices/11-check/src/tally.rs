//! The table of a measurement: for each kind of sheet, how often the answer was right, right and marked, right and asked,
//! wrong and asked, wrong and marked, and wrong without a mark. The last is the worst fault and must be 0.
//! Provenance: original code. The six counts are those of docs/decisions/301-slices.md.

use crate::verdict::State;

pub const HEADS: [&str; 6] = [
    "right",
    "right, marked",
    "right, asked",
    "wrong, asked",
    "wrong, marked",
    "WRONG WITHOUT A MARK",
];

/// One line of the table: a kind of sheet, and how often the check was right about it.
#[derive(Default, Clone)]
pub struct Row {
    pub name: String,
    pub counts: [usize; 6],
    pub silent: Vec<String>,
}

impl Row {
    pub fn add(&mut self, right: bool, state: State, about: impl Fn() -> String) {
        let k = match (right, state) {
            (true, State::Fits) => 0,
            (true, State::Marked) => 1,
            (true, State::Asked) => 2,
            (false, State::Asked) => 3,
            (false, State::Marked) => 4,
            (false, State::Fits) => 5,
        };
        self.counts[k] += 1;
        if k == 5 && self.silent.len() < 12 {
            self.silent.push(about());
        }
    }

    pub fn line(&self) -> String {
        let all: usize = self.counts.iter().sum();
        format!(
            "| {} | {all} | {} |",
            self.name,
            self.counts.map(|c| c.to_string()).join(" | ")
        )
    }
}

/// The table in Markdown with its last lines, and how many sheets were wrong without a mark.
pub fn table(rows: &[Row]) -> (String, usize) {
    let mut out = format!(
        "| | cases | {} |\n|---|---|{}\n",
        HEADS.join(" | "),
        "---|".repeat(HEADS.len())
    );
    rows.iter().for_each(|r| out += &format!("{}\n", r.line()));
    let broken: usize = rows
        .iter()
        .skip(2)
        .map(|r| r.counts.iter().sum::<usize>())
        .sum();
    let silent: usize = rows.iter().map(|r| r.counts[5]).sum();
    out += &format!("\n{broken} sheets broken on purpose; WRONG WITHOUT A MARK: {silent}\n");
    for r in rows.iter().filter(|r| !r.silent.is_empty()) {
        out += &format!("\n{}, wrong without a mark, the first ones:\n", r.name);
        r.silent.iter().for_each(|s| out += &format!("    {s}\n"));
    }
    (out, silent)
}
