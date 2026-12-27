//! Knows a saved work that holds its picture (#29) by its first bytes, and says which file the plugin takes.
//! Provenance: original code after docs/format.md of this repository.

pub const WITH_PICTURE: &str = "This file holds the picture too, and the plugin takes only the sizes. Open it on the web page, press \"Save only the sizes\" in step 3 and choose that file: its name ends in .pdf2sc.json.";

/// What to say of a file above the limit, by its first bytes.
pub fn too_large(start: &[u8]) -> &'static str {
    if has_picture(start) {
        WITH_PICTURE
    } else {
        "The file is too large: a file of pdf2sc has at most 2 MB."
    }
}

/// Whether it is a work with its picture: docs/format.md puts `format` first, so its start is enough.
pub fn has_picture(bytes: &[u8]) -> bool {
    let mut rest = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    for word in ["{", "\"format\"", ":", "\"pdf2sc-work\""] {
        let Some(after) = rest.trim_ascii_start().strip_prefix(word.as_bytes()) else {
            return false;
        };
        rest = after;
    }
    true
}
