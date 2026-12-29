//! What the web page asks before the save (#152): can the plugin build this drawing, and if not, why? The answer is
//! that of the plugin's own code. And the part as a SolidCraft file (#189). The page puts its question where `room` says, calls
//! `answer`, `look` or `save`, and finds what comes back at `said`.
//! Provenance: original code.

pub mod answer;
pub mod here;
pub mod make;
mod questions;

use std::cell::RefCell;

thread_local! {
    static ASKED: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static SAID: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Makes room for a file of `length` bytes, and says where the page has to put it.
#[unsafe(no_mangle)]
pub extern "C" fn room(length: usize) -> *mut u8 {
    ASKED.with_borrow_mut(|asked| {
        *asked = vec![0; length];
        asked.as_mut_ptr()
    })
}

fn keep(bytes: Vec<u8>) -> usize {
    SAID.with_borrow_mut(|said| {
        *said = bytes;
        said.len()
    })
}

/// Can the plugin build this file? Says how many bytes the answer has.
#[unsafe(no_mangle)]
pub extern "C" fn answer() -> usize {
    keep(answer::answer(&ASKED.take()).to_string().into())
}

/// Can the page save a part, and what does it have to ask before?
#[unsafe(no_mangle)]
pub extern "C" fn look() -> usize {
    keep(make::look(&ASKED.take()).to_string().into())
}

/// The SolidCraft file: it begins with `P`. Or JSON as from `look`, when there is none. `length`: that of the question; what
/// stands behind it is the picture of the drawing.
#[unsafe(no_mangle)]
pub extern "C" fn save(length: usize) -> usize {
    let asked = ASKED.take();
    let (question, picture) = asked.split_at(length.min(asked.len()));
    keep(make::save(question, picture))
}

/// Where the answer stands: JSON in UTF-8, or the file.
#[unsafe(no_mangle)]
pub extern "C" fn said() -> *const u8 {
    SAID.with_borrow(|said| said.as_ptr())
}
