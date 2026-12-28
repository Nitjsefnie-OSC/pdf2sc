//! The glue to SolidCraft: it hands over the file that the person opened, builds the new design once for a look, and takes it.
//! Only the WebAssembly build has it. Provenance: original code against SolidCraft's plugin interface (wit/plugin.wit).

wit_bindgen::generate!({ path: "wit", world: "pdf2sc-importer" });

use crate::Want;
use crate::compare::Host;
use craft::plugin::types::PluginError;
use craft::plugin::{design, evaluate, source};
use exports::craft::plugin::importer::Guest;
use pdf2sc_reader::{MOST_BYTES, Refusal};
use serde_json::Value;

/// The most that SolidCraft hands over or takes at once.
const PART: u32 = 1 << 20;

struct Importer;

fn refused(why: Refusal) -> PluginError {
    PluginError::Unsupported(why.to_string())
}

/// What SolidCraft builds aside, apart from every open design.
struct Aside;

impl Host for Aside {
    fn stage(&mut self, design: &str) -> Result<(), String> {
        evaluate::reset();
        for part in design.as_bytes().chunks(PART as usize) {
            evaluate::stage(part).map_err(|_| "it takes no design to look at")?;
        }
        Ok(())
    }

    fn run(&mut self, command: &str, args: &Value) -> Result<Value, String> {
        let reply = evaluate::run(command, &args.to_string());
        let reply = reply.map_err(|_| format!("{command} gave no answer"))?;
        let reply: Value = serde_json::from_str(&reply).map_err(|e| e.to_string())?;
        match reply.get("error").and_then(Value::as_str) {
            Some(why) => Err(why.into()),
            None => Ok(reply),
        }
    }
}

impl Guest for Importer {
    fn import_file(
        _entry: String,
        file: source::FileInfo,
        options: String,
    ) -> Result<String, PluginError> {
        if file.size > MOST_BYTES {
            return Err(refused(Refusal::TooLarge));
        }
        let mut bytes = Vec::new();
        while (bytes.len() as u64) < file.size {
            // An empty path is the file itself. No other one is ever asked for.
            let part = source::read("", bytes.len() as u64, PART)?;
            if part.is_empty() {
                break;
            }
            bytes.extend(part);
        }
        let want = Want::new(&options);
        let opened = crate::open(bytes, &file.name, want, &mut Aside).map_err(refused)?;
        evaluate::reset();
        for part in opened.design.as_bytes().chunks(PART as usize) {
            design::write(part)?;
        }
        Ok(opened.report.to_string())
    }
}

export!(Importer);
