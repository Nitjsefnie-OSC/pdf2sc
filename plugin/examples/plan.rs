//! Prints the plan of a part for each file of dimensions: what the plugin would build, or why not.
//! `cargo run --example plan -- [--views=1,3] <file>...`
//! Provenance: original code.

use pdf2sc_plugin::build::advice::why;
use pdf2sc_plugin::build::plan::plan;
use pdf2sc_plugin::build::views::typed;
use pdf2sc_plugin::kept::Kept;
use pdf2sc_plugin::part::Part;
use pdf2sc_plugin::{file, table, tolerated};
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut code = ExitCode::SUCCESS;
    let mut picked = Vec::new();
    for path in std::env::args().skip(1) {
        if let Some(views) = path.strip_prefix("--views=") {
            picked = typed(views).unwrap_or_default();
            continue;
        }
        let read = std::fs::read(&path).map_err(|e| e.to_string());
        let read = read.and_then(|b| file::read(&b).map_err(|e| format!("{e:?}")));
        let mut file = match read {
            Ok(file) => file,
            Err(e) => {
                eprintln!("{path}: {e}");
                code = ExitCode::FAILURE;
                continue;
            }
        };
        file.picked = picked.clone();
        let name = |i: usize| {
            let text = file.dimensions.get(i).and_then(|d| d.text.clone());
            format!("{} ({})", i + 1, text.unwrap_or_default())
        };
        println!("{path}");
        match plan(&file) {
            Ok(plan) => {
                println!("  {}", plan.told(&name).join("\n  "));
                let steps = serde_json::to_string(&plan.steps).map_or(0, |s| s.len());
                let sheet = serde_json::to_string(&plan.sheet).map_or(0, |s| s.len());
                println!("  {} calls, {steps} + {sheet} bytes", plan.steps.len());
            }
            Err(stop) => println!("  {}", why(&stop, &name)),
        }
        let mut kept = Kept::new(file, None);
        table::start(&mut kept, &[]);
        if let Part::Can(plan) = &kept.part {
            let rows = table::rows(&kept, &[]);
            println!("  {}", tolerated::before(&kept, plan, &rows));
        }
    }
    code
}
