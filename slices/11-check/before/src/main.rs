//! "Before": what main does today with the same true input. Main compares the part that SolidCraft built with the sheet
//! in plugin/src/build/look.rs (`unlike`). Here it gets the same sheets and the same parts broken on purpose as the check
//! of slice 11. It has two answers and no mark: the part looks like the sheet, or it does not and nothing is built.
//!
//! cargo run --release -- <folder of cases> [--why]
//!
//! What stands in for SolidCraft is the projector of slice 11, so this measures main's rule of comparing, not its drawing.
//! What main's rule is not told here, because the true input has no word for it: the centre lines, threads, and which
//! view is the side view of a turned part. Views of a detail and their sizes are left out, as are depths and sizes
//! without a number: main compares those in other places.
//! Provenance: original code; the form of the sheet and of the pictures is read from plugin/src/build/sheet.rs and look.rs.

mod sheet;

use pdf2sc_check::damage::{damaged, latent, wrong_sizes};
use pdf2sc_check::given::Given;
use pdf2sc_check::same::same;
use pdf2sc_check::tally::{Row, table};
use pdf2sc_check::told::{Case, read};
use pdf2sc_check::trial::{Broken, wrong_parts};
use pdf2sc_check::verdict::State;
use pdf2sc_plugin::build::look::unlike;

/// Main's answer, and what it says where it refuses. None where the projector cannot draw the part, so that nothing
/// can be said.
fn answer(given: &Given, mm: f64) -> Option<(State, String)> {
    let (sheet, shots) = sheet::of(given, mm)?;
    Some(match unlike(&sheet, &shots) {
        Ok(()) => (State::Fits, String::new()),
        Err(why) => (State::Asked, why),
    })
}

fn main() {
    let Some(folder) = std::env::args().nth(1) else {
        eprintln!("before <folder of cases>");
        std::process::exit(2);
    };
    let Ok(entries) = std::fs::read_dir(&folder) else {
        eprintln!("{folder}: no folder that can be read");
        std::process::exit(2);
    };
    let mut paths: Vec<_> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "case"))
        .collect();
    paths.sort();
    let mut cases: Vec<Case> = Vec::new();
    for path in &paths {
        let text = std::fs::read_to_string(path).map_err(|e| e.to_string());
        match text.and_then(|text| read(&text)) {
            Ok(case) => cases.push(case),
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
    let mut not_drawn = 0;
    let why_too = std::env::args().any(|a| a == "--why");
    for case in &cases {
        let mm = if case.unit == "inch" { 25.4 } else { 1.0 };
        let Some((state, why)) = answer(&case.given, mm) else {
            not_drawn += 1;
            continue;
        };
        if why_too && state != State::Fits {
            println!("{}: {why}", case.name);
        }
        if case.must_ask.is_some() {
            tallies.push((must_ask, state != State::Fits, state, case.name.clone()));
            continue;
        }
        tallies.push((as_it_is, true, state, case.name.clone()));
        let truth = case.given.part.made(&case.given.values());
        let near = 1e-3 / mm;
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
            let Some((state, _)) = answer(&broken.given, mm) else {
                not_drawn += 1;
                continue;
            };
            let made = broken.given.part.made(&broken.given.values());
            let about = format!("{} | {}", case.name, broken.about);
            tallies.push((row(broken.kind), same(&truth, &made, near), state, about));
        }
    }
    for (r, right, state, about) in tallies {
        rows[r].add(right, state, || about.clone());
    }
    println!("{} sheets, as main compares them today\n", cases.len());
    println!("{}", table(&rows).0);
    println!("{not_drawn} sheets are not counted: the projector cannot draw their part.");
}
