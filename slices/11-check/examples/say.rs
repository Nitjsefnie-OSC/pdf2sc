//! Says what the check finds on each sheet of a folder of cases (tools/truth.py writes them):
//! cargo run --release --example say -- target/cases [a part of a name]
//! Provenance: original code.

use pdf2sc_check::check::{check, words};
use pdf2sc_check::compare::Fine;
use pdf2sc_check::told::read;
use pdf2sc_check::verdict::State;

fn main() {
    let mut args = std::env::args().skip(1);
    let (Some(folder), only) = (args.next(), args.next().unwrap_or_default()) else {
        eprintln!("say <folder of cases> [a part of a name]");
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
    let mut counts = [0usize; 3];
    for path in paths.iter().filter(|p| p.to_string_lossy().contains(&only)) {
        let case = match std::fs::read_to_string(path)
            .map_err(|e| e.to_string())
            .and_then(|text| read(&text))
        {
            Ok(case) => case,
            Err(why) => {
                println!("{}: {why}", path.display());
                continue;
            }
        };
        let verdict = check(&case.given, &Fine::default());
        let state = verdict.state();
        counts[match state {
            State::Fits => 0,
            State::Marked => 1,
            State::Asked => 2,
        }] += 1;
        if state != State::Fits || !only.is_empty() {
            println!(
                "{}: {state:?}{}",
                case.name,
                case.must_ask
                    .as_ref()
                    .map_or_else(String::new, |why| format!(" (must ask: {why})"))
            );
            for line in words(&case.given, &verdict) {
                println!("    {line}");
            }
        }
    }
    println!(
        "{} fit, {} marked, {} asked",
        counts[0], counts[1], counts[2]
    );
}
