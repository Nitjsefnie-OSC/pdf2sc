//! Counts on the first page of each PDF where the unit by the statements of the sheet differs from the unit as the importer
//! decided it before (src/unit_facts.rs). It prints counts only, and no name or text of a drawing.
//! Usage: cargo run --release -p pdf2sc-importer --example unit_ways -- [--stop] <file.pdf>... Provenance: original code.

use pdf2sc_importer::unit_facts::differs;
use pdf2sc_reader::Drawing;
use std::collections::BTreeMap;

fn one(path: &str, stops: bool) -> String {
    let Ok(bytes) = std::fs::read(path) else {
        return "not read: no such file".into();
    };
    let page = Drawing::open(bytes).and_then(|d| d.read(0));
    match page.and_then(|p| differs(&p, stops)) {
        Ok(None) => "the same".into(),
        Ok(Some(line)) => line,
        Err(_) => "not read: the reader refused it".into(),
    }
}

fn main() {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let stops = args.iter().any(|a| a == "--stop");
    for path in args.iter().filter(|a| *a != "--stop") {
        *counts.entry(one(path, stops)).or_default() += 1;
    }
    println!("{} drawings", counts.values().sum::<usize>());
    for (line, count) in counts {
        println!("{count:5}  {line}");
    }
}
