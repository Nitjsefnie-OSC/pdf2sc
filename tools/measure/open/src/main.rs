//! Opens PDF drawings with the importer as a native program and prints one line of JSON for each: how long it took, how much
//! memory, how much of that SolidCraft took, and what came out (#328). For measuring only.
//!
//! measure-open [--host cli|none] [--repeat N] [--profile FILE] <file.pdf>...
//!
//! `same` in a line is a number made of the design and the report: it changes when one letter of them changes.
//! `--host cli`: what the importer asks of SolidCraft is asked of `solidcraft-cli` on the PATH, one start for each
//! question; `none`: nobody answers, so a sheet that would be a part ends where SolidCraft would look at it.
//! `--profile FILE` (feature `profile`): 997 samples a second of where the processor is, written as folded stacks,
//! `function@file;function@file count`, outermost first.
//! Provenance: original code; the interface is that of plugin/importer (src/lib.rs, src/compare.rs).

mod host;

use host::Asked;
use pdf2sc_importer::{Opened, Want};
use pdf2sc_reader::Drawing;
use serde_json::{Value, json};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::time::Instant;

/// The most memory that this program held since the last call, in KiB. Linux only: elsewhere None.
fn peak(reset: bool) -> Option<u64> {
    if reset {
        // "5" sets the peak back to what is held now.
        std::fs::write("/proc/self/clear_refs", "5").ok()?;
        return None;
    }
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|l| l.starts_with("VmHWM:"))?;
    line.split_whitespace().nth(1)?.parse().ok()
}

fn middle(mut all: Vec<f64>) -> f64 {
    all.sort_by(f64::total_cmp);
    all.get(all.len() / 2).copied().unwrap_or(0.0)
}

/// The public steps of the reader alone, each timed: opening, the page, its picture, the sizes. And what is on the page.
fn reader_alone(bytes: Vec<u8>) -> Value {
    let start = Instant::now();
    let Ok(drawing) = Drawing::open(bytes) else {
        return json!({"refused": true});
    };
    let open = start.elapsed().as_secs_f64();
    let start = Instant::now();
    let Ok((page, turn)) = drawing.read_upright(0) else {
        return json!({"open": open, "refused": true});
    };
    let read = start.elapsed().as_secs_f64();
    let start = Instant::now();
    let painted = drawing.paint_turned(0, turn).is_ok();
    let paint = start.elapsed().as_secs_f64();
    let start = Instant::now();
    let sizes = page.sizes_in(None).is_ok();
    let found = start.elapsed().as_secs_f64();
    json!({
        "open": open, "page": read, "paint": paint, "sizes": found, "painted": painted, "has_sizes": sizes,
        "lines": page.lines.len(), "arcs": page.arcs.len(), "texts": page.texts.len(), "fills": page.fills.len(),
        "pages": drawing.pages(),
    })
}

/// A number that is the same as long as the text is: to see whether a change of the code changes what comes out.
fn mark_of(text: &str) -> String {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

/// What came out: a part, the sheet alone, or nothing; and how many sizes say "check this".
fn outcome(opened: &Result<Opened, pdf2sc_reader::Refusal>) -> Value {
    let opened = match opened {
        Ok(opened) => opened,
        Err(why) => return json!({"outcome": "refused", "same": mark_of(&why.to_string())}),
    };
    let design: Value = serde_json::from_str(&opened.design).unwrap_or_default();
    let list = |name: &str| design.get(name).and_then(Value::as_array).cloned();
    let features = list("features").unwrap_or_default();
    let part = features.iter().any(|f| f["operation"] == "new_body");
    let marks = list("params").unwrap_or_default();
    let marked = |p: &&Value| {
        p["comment"]
            .as_str()
            .is_some_and(|c| c.contains("check this"))
    };
    let name = design["name"].as_str().unwrap_or_default();
    json!({
        "outcome": if part { "part" } else { "sheet" }, "features": features.len(), "marks": marks.iter().filter(marked).count(),
        "check_name": name.starts_with("CHECK:"), "design_bytes": opened.design.len(),
        "same": mark_of(&format!("{}{}", opened.design, opened.report)),
    })
}

fn one(path: &str, with_cli: bool, repeat: usize) -> Value {
    let Ok(bytes) = std::fs::read(path) else {
        return json!({"file": path, "outcome": "not read"});
    };
    let size = bytes.len();
    let (mut whole, mut ours, mut asked, mut calls, mut kib) = (vec![], vec![], vec![], 0, None);
    let mut out = json!({});
    for _ in 0..repeat.max(1) {
        let mut host = Asked::new(with_cli);
        peak(true);
        let start = Instant::now();
        let opened = pdf2sc_importer::open(bytes.clone(), "x.pdf", Want::default(), &mut host);
        let took = start.elapsed().as_secs_f64();
        kib = peak(false);
        whole.push(took);
        ours.push(took - host.seconds);
        asked.push(host.seconds);
        calls = host.calls;
        out = outcome(&opened);
        if let Some(why) = &host.failed {
            out["host_failed"] = json!(why);
        }
    }
    out["file"] = json!(path);
    out["bytes"] = json!(size);
    out["seconds"] = json!(middle(ours.clone()));
    out["slowest"] = json!(ours.iter().copied().fold(0.0, f64::max));
    out["with_host"] = json!(middle(whole));
    out["host_seconds"] = json!(middle(asked));
    out["host_calls"] = json!(calls);
    out["peak_kib"] = json!(kib);
    out["reader"] = reader_alone(bytes);
    out
}

#[cfg(feature = "profile")]
fn folded(report: &pprof::Report) -> String {
    let mut out = String::new();
    for (frames, count) in &report.data {
        let mut stack = Vec::new();
        for frame in frames.frames.iter().rev() {
            for symbol in frame.iter().rev() {
                let file = symbol.filename.as_ref().map(|f| f.display().to_string());
                let name = symbol.name().replace([';', ' '], "_");
                stack.push(format!(
                    "{name}@{}",
                    file.unwrap_or_default().replace([';', ' '], "_")
                ));
            }
        }
        out += &format!("{} {count}\n", stack.join(";"));
    }
    out
}

fn main() {
    let (mut with_cli, mut repeat, mut profile, mut files) = (false, 1, None::<String>, Vec::new());
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--host" => with_cli = args.next().as_deref() == Some("cli"),
            "--repeat" => repeat = args.next().and_then(|n| n.parse().ok()).unwrap_or(1),
            "--profile" => profile = args.next(),
            _ => files.push(arg),
        }
    }
    #[cfg(feature = "profile")]
    let guard = profile.as_ref().and_then(|_| {
        pprof::ProfilerGuardBuilder::default()
            .frequency(997)
            .build()
            .ok()
    });
    for file in &files {
        println!("{}", one(file, with_cli, repeat));
    }
    #[cfg(feature = "profile")]
    if let (Some(guard), Some(to)) = (guard, &profile) {
        match guard.report().build() {
            Ok(report) => drop(std::fs::write(to, folded(&report))),
            Err(why) => eprintln!("no profile: {why}"),
        }
    }
    #[cfg(not(feature = "profile"))]
    if profile.is_some() {
        eprintln!("no profile: build with --features profile");
    }
}
