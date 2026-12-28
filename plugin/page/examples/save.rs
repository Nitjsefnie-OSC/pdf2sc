//! Goes the way of the page without a browser, for the tests: `cargo run --example save -- <file of dimensions> <new file.sc>
//! [answers, such as 10,.5] [picture.png]`. A question with choices gets its first one as the answer, one for a length the next number. Prints what the page would show.
//! Provenance: original code.

use pdf2sc_page::make::{look, save};
use serde_json::{Value, json};
use std::process::ExitCode;

/// As web/page/make.js writes the answer of the person into the file.
fn answer(file: &mut Value, said: &Value, number: Option<&str>) -> Option<()> {
    if said["choices"].as_array().is_none_or(Vec::is_empty) {
        let text = number?;
        let thick = said["what"] == "thickness";
        let points = if thick {
            json!([])
        } else {
            said["points"].clone()
        };
        let n = file["dimensions"].as_array()?.len();
        let mut one = file["dimensions"].get(0)?.clone();
        let words = json!({
            "id": format!("typed{n}"), "key": format!("{:016x}", 0xaa00 + n), "kind": "length", "about": null, "name": thick.then_some("thickness"), "text": text,
            "words": null, "belongs_to": null, "value": text.parse::<f64>().ok()?, "unit": file["drawing"]["unit"], "tolerance": null,
            "count": 1, "points": points, "confidence": null, "doubtful": false, "other_readings": [], "corrected_from": null,
            "confirmed": true, "read_by": {"who": "person", "name": null},
        });
        for (key, value) in words.as_object()? {
            one[key] = value.clone();
        }
        one.as_object_mut()?.remove("role");
        file["dimensions"].as_array_mut()?.push(one);
        return Some(());
    }
    let choice = said["choices"].get(0)?;
    if let Some(projection) = choice.get("projection") {
        file["drawing"]["projection"] = projection.clone();
    }
    let word = choice.get("words").and_then(Value::as_str);
    for i in said["sizes"].as_array()? {
        let d = &mut file["dimensions"][i.as_u64()? as usize];
        let all = [d["words"].as_str(), word];
        d["words"] = json!(all.into_iter().flatten().collect::<Vec<_>>().join(", "));
    }
    Some(())
}

fn way(args: &[String]) -> Result<(), String> {
    let [from, to, more @ ..] = args else {
        return Err(
            "usage: save <file of dimensions> <new file.sc> [answers] [picture.png]".into(),
        );
    };
    let read = |path: &String| std::fs::read(path).map_err(|e| format!("{path}: {e}"));
    let mut file: Value = serde_json::from_slice(&read(from)?).map_err(|e| e.to_string())?;
    let mut numbers = more.first().map_or("", String::as_str).split(',');
    for _ in 0..8 {
        let asked = json!({"file": file}).to_string();
        let said = look(asked.as_bytes());
        println!("{said}");
        match said["state"].as_str() {
            Some("ask") => {
                let none = said["choices"].as_array().is_none_or(Vec::is_empty);
                let number = if none { numbers.next() } else { None };
                answer(&mut file, &said, number).ok_or("this question has no answer here")?;
            }
            Some("can") => {
                let picture = more.get(1).map(read).transpose()?.unwrap_or_default();
                let out = save(asked.as_bytes(), &picture);
                return std::fs::write(to, out).map_err(|e| format!("{to}: {e}"));
            }
            _ => return Ok(()),
        }
    }
    Err("it asks and asks".into())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match way(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}
