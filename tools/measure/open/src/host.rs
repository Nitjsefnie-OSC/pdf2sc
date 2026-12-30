//! SolidCraft for the importer, outside of SolidCraft: the design that it builds aside is written to a file, and each
//! question about it is one run of `solidcraft-cli run <script> --in <design> --results`. The time of that is counted
//! apart, because it is SolidCraft's and not ours.
//! Provenance: original code; the script and its reply as plugin/ci/clicks.py uses them.

use pdf2sc_importer::compare::Host;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::process::Command;
use std::time::Instant;

pub struct Asked {
    with_cli: bool,
    folder: PathBuf,
    pub seconds: f64,
    pub calls: usize,
    /// The first thing that went wrong with the program itself, not with the part.
    pub failed: Option<String>,
}

impl Asked {
    pub fn new(with_cli: bool) -> Self {
        let folder = std::env::temp_dir().join(format!("measure-open-{}", std::process::id()));
        Self {
            with_cli,
            folder,
            seconds: 0.0,
            calls: 0,
            failed: None,
        }
    }

    fn ask(&mut self, command: &str, args: &Value) -> Result<Value, String> {
        let script = self.folder.join("script.json");
        let text = json!({"commands": [{"command": command, "params": args}]}).to_string();
        std::fs::write(&script, text).map_err(|e| e.to_string())?;
        let done = Command::new("solidcraft-cli")
            .arg("run")
            .arg(&script)
            .arg("--in")
            .arg(self.folder.join("design.sc"))
            .arg("--results")
            .env("SOLIDCRAFT_SETTINGS_DIR", self.folder.join("settings"))
            .output()
            .map_err(|e| format!("solidcraft-cli did not start: {e}"))?;
        let reply: Value = serde_json::from_slice(&done.stdout).unwrap_or_default();
        let first = match &reply {
            Value::Array(all) => all.first(),
            other => other.get("results").and_then(|r| r.get(0)),
        };
        match first {
            Some(one) => Ok(one.get("result").unwrap_or(one).clone()),
            None => Err(String::from_utf8_lossy(&done.stderr).into_owned()),
        }
    }
}

impl Host for Asked {
    fn stage(&mut self, design: &str) -> Result<(), String> {
        if !self.with_cli {
            return Err("nobody is here".into());
        }
        let start = Instant::now();
        let made = std::fs::create_dir_all(self.folder.join("settings"));
        let written = made.and_then(|()| std::fs::write(self.folder.join("design.sc"), design));
        self.seconds += start.elapsed().as_secs_f64();
        written.map_err(|e| e.to_string())
    }

    fn run(&mut self, command: &str, args: &Value) -> Result<Value, String> {
        if !self.with_cli {
            return Err("nobody is here".into());
        }
        let start = Instant::now();
        let reply = self.ask(command, args);
        self.seconds += start.elapsed().as_secs_f64();
        self.calls += 1;
        match reply {
            Ok(reply) => match reply.get("error").and_then(Value::as_str) {
                Some(why) => Err(why.into()),
                None => Ok(reply),
            },
            Err(why) => {
                self.failed.get_or_insert(why.chars().take(300).collect());
                Err("solidcraft-cli gave no answer".into())
            }
        }
    }
}
