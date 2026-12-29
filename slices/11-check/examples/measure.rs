//! Measures the check as a detector, on a folder of cases that tools/truth.py wrote:
//!
//! cargo run --release --example measure -- target/cases [--scan] [--say <a kind of fault>]
//!
//! First each sheet as it is, with the true answer of all slices before the check. Then each sheet broken on purpose
//! (src/trial.rs). For each it counts: right, right and marked, right and asked, wrong and asked, wrong and marked, and
//! WRONG WITHOUT A MARK. Ends with 1 when the last count is not 0. `--scan`: each stroke and each place lies up to 0.4
//! points beside where it should, as after a scan, and lines are compared to 1.5 points.
//! Provenance: original code.

use pdf2sc_check::check::{check, words};
use pdf2sc_check::compare::Fine;
use pdf2sc_check::damage::{damaged, latent, wrong_sizes};
use pdf2sc_check::flat::Path;
use pdf2sc_check::given::{Given, Place};
use pdf2sc_check::same::same;
use pdf2sc_check::told::{Case, read};
use pdf2sc_check::trial::{Broken, wrong_parts};
use pdf2sc_check::verdict::State;

const HEADS: [&str; 6] = [
    "right",
    "right, marked",
    "right, asked",
    "wrong, asked",
    "wrong, marked",
    "WRONG WITHOUT A MARK",
];

#[derive(Default, Clone)]
struct Row {
    name: String,
    counts: [usize; 6],
    silent: Vec<String>,
}

impl Row {
    fn add(&mut self, right: bool, state: State, about: impl Fn() -> String) {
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

    fn line(&self) -> String {
        let all: usize = self.counts.iter().sum();
        format!(
            "| {} | {all} | {} |",
            self.name,
            self.counts.map(|c| c.to_string()).join(" | ")
        )
    }
}

/// A number between -1 and 1 that is the same on each computer for the same count.
struct Luck(u64);

impl Luck {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 33) as f64 / (1u64 << 31) as f64) * 2.0 - 1.0
    }
}

/// The sheet as after a scan: each end of a stroke and each place of a size up to `by` points beside where it was.
fn shaken(given: &Given, by: f64, luck: &mut Luck) -> Given {
    let mut g = given.clone();
    let mut shake = |p: &mut [f64; 2]| {
        p[0] += by * luck.next();
        p[1] += by * luck.next();
    };
    for stroke in &mut g.strokes {
        match &mut stroke.path {
            Path::Line { a, b } => {
                shake(a);
                shake(b);
            }
            Path::Arc { c, r, .. } => {
                shake(c);
                *r = (*r + by * 0.5).max(0.1);
            }
        }
    }
    for size in &mut g.sizes {
        match &mut size.place {
            Place::Between { from, to, .. } => {
                shake(from);
                shake(to);
            }
            Place::Round { middle, .. } => shake(middle),
        }
    }
    g
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(folder) = args.first() else {
        eprintln!("measure <folder of cases> [--scan] [--say <a kind of fault>]");
        std::process::exit(2);
    };
    let scan = args.iter().any(|a| a == "--scan");
    let say = args
        .iter()
        .position(|a| a == "--say")
        .and_then(|i| args.get(i + 1))
        .cloned();
    let fine = if scan {
        Fine { near: 1.5 }
    } else {
        Fine::default()
    };
    let Ok(entries) = std::fs::read_dir(folder) else {
        eprintln!("{folder}: no folder that can be read");
        std::process::exit(2);
    };
    let mut paths: Vec<_> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "case"))
        .collect();
    paths.sort();
    let mut luck = Luck(319);
    let mut cases: Vec<Case> = Vec::new();
    for path in &paths {
        match std::fs::read_to_string(path)
            .map_err(|e| e.to_string())
            .and_then(|text| read(&text))
        {
            Ok(mut case) => {
                if scan {
                    case.given = shaken(&case.given, 0.4, &mut luck);
                }
                cases.push(case);
            }
            Err(why) => eprintln!("{}: {why}", path.display()),
        }
    }
    let mut rows: Vec<Row> = Vec::new();
    let mut row = |name: &str| -> usize {
        rows.iter().position(|r| r.name == name).unwrap_or_else(|| {
            rows.push(Row {
                name: name.to_string(),
                ..Row::default()
            });
            rows.len() - 1
        })
    };
    let (as_it_is, must_ask) = (
        row("the sheet as it is"),
        row("a sheet that must not give a part in silence"),
    );
    let mut tallies: Vec<(usize, bool, State, String)> = Vec::new();
    for case in &cases {
        let verdict = check(&case.given, &fine);
        let state = verdict.state();
        if case.must_ask.is_some() {
            // No part is right for such a sheet: a part without a mark is the fault.
            tallies.push((
                must_ask,
                state != State::Fits,
                if state == State::Fits {
                    State::Fits
                } else {
                    State::Asked
                },
                case.name.clone(),
            ));
            continue;
        }
        tallies.push((
            as_it_is,
            true,
            state,
            format!("{}: {}", case.name, words(&case.given, &verdict).join(" ")),
        ));
        let sizes = case.given.values();
        let truth = case.given.part.made(&sizes);
        // A thousandth of a mm, as the judge of the made-up sheets has it.
        let near = 1e-3 / if case.unit == "inch" { 25.4 } else { 1.0 };
        let all: Vec<Broken> = [
            wrong_parts(&case.given),
            wrong_sizes(&case.given),
            damaged(&case.given),
            latent(&case.given),
        ]
        .into_iter()
        .flatten()
        .collect();
        for broken in all {
            let verdict = check(&broken.given, &fine);
            let right = same(
                &truth,
                &broken.given.part.made(&broken.given.values()),
                near,
            );
            if say.as_deref() == Some(broken.kind) {
                println!(
                    "{} | {} | {} | {:?}\n    {}",
                    case.name,
                    broken.kind,
                    broken.about,
                    verdict.state(),
                    words(&broken.given, &verdict).join("\n    ")
                );
            }
            tallies.push((
                row(broken.kind),
                right,
                verdict.state(),
                format!("{} | {}", case.name, broken.about),
            ));
        }
    }
    for (r, right, state, about) in tallies {
        rows[r].add(right, state, || about.clone());
    }
    println!(
        "{} sheets{}\n",
        cases.len(),
        if scan { ", each as after a scan" } else { "" }
    );
    println!(
        "| | cases | {} |\n|---|---|{}",
        HEADS.join(" | "),
        "---|".repeat(HEADS.len())
    );
    rows.iter().for_each(|r| println!("{}", r.line()));
    let broken: usize = rows
        .iter()
        .skip(2)
        .map(|r| r.counts.iter().sum::<usize>())
        .sum();
    let silent: usize = rows.iter().map(|r| r.counts[5]).sum();
    println!("\n{broken} sheets broken on purpose; WRONG WITHOUT A MARK: {silent}");
    for r in rows.iter().filter(|r| !r.silent.is_empty()) {
        println!("\n{}, wrong without a mark, the first ones:", r.name);
        r.silent.iter().for_each(|s| println!("    {s}"));
    }
    if silent > 0 {
        std::process::exit(1);
    }
}
