//! The glue to SolidCraft: it hands over the file that the person opened, and takes the new design. Only the WebAssembly
//! build has it. Provenance: original code against SolidCraft's plugin interface (wit/plugin.wit).

wit_bindgen::generate!({ path: "wit", world: "pdf2sc-importer" });

use craft::plugin::types::PluginError;
use craft::plugin::{design, source};
use exports::craft::plugin::importer::Guest;
use pdf2sc_reader::{MOST_BYTES, Refusal};

/// The most that SolidCraft hands over or takes at once.
const PART: u32 = 1 << 20;

struct Importer;

fn refused(why: Refusal) -> PluginError {
    PluginError::Unsupported(why.to_string())
}

impl Guest for Importer {
    fn import_file(
        _entry: String,
        file: source::FileInfo,
        _options: String,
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
        let opened = crate::open(bytes).map_err(refused)?;
        for part in opened.design.as_bytes().chunks(PART as usize) {
            design::write(part)?;
        }
        Ok(opened.report.to_string())
    }
}

export!(Importer);
