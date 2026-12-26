//! The SolidCraft plugin of pdf2sc (#7): it reads the file of dimensions that the web page saves, shows
//! the sizes in a table and makes the ticked ones named parameters of the open design. It draws nothing.
//! Provenance: original code; the file is docs/format.md, the interface is SolidCraft's (wit/plugin.wit).

#[cfg(target_arch = "wasm32")]
mod component;

pub mod comment;
pub mod design;
pub mod file;
pub mod kept;
pub mod manifest;
pub mod names;
pub mod number;
pub mod panel;
pub mod rules;
pub mod table;

/// The most entries of a file that the table takes. With it a run stays within SolidCraft's 256 calls
/// (one for each parameter) and within the 64 KiB that a plugin may keep.
pub const MAX_ROWS: usize = 200;

/// `text` on one line, without control characters, and at most `max` characters long.
pub fn short(text: &str, max: usize) -> String {
    let clean: String = text
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let words = clean.split_whitespace().collect::<Vec<_>>().join(" ");
    if words.chars().count() <= max {
        return words;
    }
    let cut: String = words.chars().take(max.saturating_sub(3)).collect();
    format!("{cut}...")
}
