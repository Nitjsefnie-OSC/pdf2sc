//! Table-driven test for one part with several views vs several parts (#360): reads
//! tests/one-or-several/truth.json, runs the importer on every PDF and 150 dpi PNG, and checks
//! outcomes against known.json.
//! Provenance: original code.

mod inspect;

use inspect::{Outcome, Seen, Truth, inspect, judge};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

const WORKERS: usize = 3;

struct Row {
    file: String,
    is_png: bool,
    clue: String,
    truth: Truth,
}

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/one-or-several")
}

fn load_truth(folder: &Path) -> Vec<Row> {
    let text = std::fs::read_to_string(folder.join("truth.json")).expect("truth.json");
    let map: serde_json::Map<String, Value> = serde_json::from_str(&text).expect("truth JSON");
    assert!(map.len() >= 35, "expected ~40 sheets, got {}", map.len());
    let mut rows = Vec::new();
    let mut expected_files = BTreeSet::new();
    for (name, v) in &map {
        let verdict = v["verdict"].as_str().expect("verdict");
        let parts = v["parts"].as_u64().map(|n| n as usize);
        let views = v["views"].as_u64().expect("views") as usize;
        let reason = v["reason"].as_str().expect("reason");
        let clue = v["clue"].as_str().expect("clue").to_string();
        assert!(!reason.is_empty() && views >= 2, "{name}");
        let truth = match verdict {
            "one part" => {
                assert_eq!(parts, Some(1), "{name}");
                assert_eq!(v["part_views"].as_array().map(Vec::len), Some(1), "{name}");
                Truth::OnePart
            }
            "several parts" => {
                let n = parts.expect("parts count");
                assert!(n >= 2, "{name}");
                assert_eq!(v["part_views"].as_array().map(Vec::len), Some(n), "{name}");
                Truth::SeveralParts(n)
            }
            "not sure" => {
                assert!(parts.is_none() && v["part_views"].is_null(), "{name}");
                Truth::NotSure
            }
            other => panic!("{name}: unknown verdict {other}"),
        };
        let pdf = format!("{name}.pdf");
        expected_files.insert(pdf.clone());
        rows.push(Row {
            file: pdf,
            is_png: false,
            clue: clue.clone(),
            truth,
        });
        if v["png"].as_bool().unwrap_or(false) {
            let png = format!("{name}.png");
            expected_files.insert(png.clone());
            rows.push(Row {
                file: png,
                is_png: true,
                clue,
                truth,
            });
        }
    }
    let mut actual_files = BTreeSet::new();
    for entry in std::fs::read_dir(folder).expect("dir") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|e| e == "pdf" || e == "png") {
            let name = path.file_name().expect("name").to_string_lossy().into();
            actual_files.insert(name);
        }
    }
    assert_eq!(actual_files, expected_files, "files on disk vs truth.json");
    rows
}

fn tally(results: &[(&Row, Seen, Outcome)], only_png: Option<bool>) -> [usize; 3] {
    let mut counts = [0; 3];
    for (r, _, o) in results {
        if only_png.is_some_and(|p| r.is_png != p) {
            continue;
        }
        match o {
            Outcome::Right => counts[0] += 1,
            Outcome::Wrong => counts[1] += 1,
            Outcome::WrongAndSilent => counts[2] += 1,
        }
    }
    counts
}

fn check_known(folder: &Path, results: &[(&Row, Seen, Outcome)]) {
    let text = std::fs::read_to_string(folder.join("known.json")).expect("known.json");
    let map: BTreeMap<String, Value> = serde_json::from_str(&text).expect("known.json JSON");
    let mut known: BTreeMap<String, (Outcome, String)> = map
        .iter()
        .map(|(k, v)| {
            let name = v["outcome"].as_str().expect("outcome");
            let o = Outcome::parse(name).unwrap_or_else(|| panic!("{k}: bad outcome {name}"));
            assert!(
                v["why"].as_str().is_some_and(|w| !w.is_empty()),
                "{k}: missing why"
            );
            let today = v["today"].as_str().expect("today");
            (k.clone(), (o, today.to_string()))
        })
        .collect();
    let (mut new_faults, mut changed) = (Vec::new(), Vec::new());
    for (r, seen, now) in results {
        let before = known.remove(&r.file);
        match (before, *now) {
            (None, Outcome::Right) => {}
            (None, fault) => new_faults.push(format!(
                "  {:?}: {{\"outcome\": {:?}, \"today\": {:?}, \"why\": \"...\"}}",
                r.file,
                fault.name(),
                seen.describe()
            )),
            (Some((was, _)), Outcome::Right) => changed.push(format!(
                "  {} is RIGHT now (was {}): remove it from known.json",
                r.file,
                was.name()
            )),
            // Also when it stays wrong: from no part to one merged part is worse for the person.
            (Some((was, today)), now) if was != now || today != seen.describe() => {
                changed.push(format!(
                    "  {} changed from {} ({today}) to {} ({}): update known.json",
                    r.file,
                    was.name(),
                    now.name(),
                    seen.describe()
                ))
            }
            (Some(_), _) => {}
        }
    }
    for extra in known.keys() {
        changed.push(format!("  {extra}: no such sheet; remove from known.json"));
    }
    assert!(
        new_faults.is_empty() && changed.is_empty(),
        "\n{} new faults (add to known.json if expected today):\n{}\n\n{} known faults changed or fixed:\n{}\n",
        new_faults.len(),
        new_faults.join("\n"),
        changed.len(),
        changed.join("\n")
    );
}

#[test]
fn one_part_or_several_matches_truth_and_known_faults() {
    let folder = dir();
    let rows = load_truth(&folder);
    let results: Vec<(&Row, Seen, Outcome)> = std::thread::scope(|scope| {
        let step = rows.len().div_ceil(WORKERS).max(1);
        let jobs: Vec<_> = rows
            .chunks(step)
            .map(|chunk| {
                let folder = &folder;
                scope.spawn(move || {
                    chunk
                        .iter()
                        .map(|r| {
                            let seen = inspect(folder, &r.file, r.is_png);
                            let out = judge(r.truth, &seen);
                            (r, seen, out)
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        jobs.into_iter()
            .flat_map(|j| j.join().expect("worker"))
            .collect()
    });
    println!("| sheet | truth | today | result |");
    println!("|---|---|---|---|");
    for (r, seen, out) in &results {
        println!(
            "| {} | {} | {} | {} |",
            r.file,
            r.truth.label(),
            seen.describe(),
            out.name()
        );
    }
    let pdf = tally(&results, Some(false));
    let png = tally(&results, Some(true));
    let all = tally(&results, None);
    println!(
        "\nPDF ({}): right={}, wrong={}, wrong and silent={}",
        pdf[0] + pdf[1] + pdf[2],
        pdf[0],
        pdf[1],
        pdf[2]
    );
    println!(
        "PNG ({}): right={}, wrong={}, wrong and silent={}",
        png[0] + png[1] + png[2],
        png[0],
        png[1],
        png[2]
    );
    println!(
        "ALL ({}): right={}, wrong={}, wrong and silent={}",
        all[0] + all[1] + all[2],
        all[0],
        all[1],
        all[2]
    );
    let mut missed: BTreeMap<&str, usize> = BTreeMap::new();
    for (r, _, o) in &results {
        if *o != Outcome::Right {
            *missed.entry(r.clue.as_str()).or_default() += 1;
        }
    }
    if !missed.is_empty() {
        println!("\nMissed clues:");
        for (clue, n) in missed {
            println!("  {n}x {clue}");
        }
    }
    check_known(&folder, &results);
}
