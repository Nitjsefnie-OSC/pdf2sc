//! What the web page asks before the save (#152): can the plugin build this drawing, and if not, why? The answer is
//! that of the plugin's own code. The page uses three functions: `room`, `answer` and `said`.
//! Provenance: original code.

pub mod answer;
pub mod here;

use std::cell::RefCell;

thread_local! {
    static ASKED: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static SAID: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Makes room for a file of `length` bytes, and says where the page has to put it.
#[unsafe(no_mangle)]
pub extern "C" fn room(length: usize) -> *mut u8 {
    ASKED.with_borrow_mut(|asked| {
        *asked = vec![0; length];
        asked.as_mut_ptr()
    })
}

/// Looks at the file, and says how many bytes the answer has.
#[unsafe(no_mangle)]
pub extern "C" fn answer() -> usize {
    let text = answer::answer(&ASKED.take()).to_string();
    SAID.with_borrow_mut(|said| {
        *said = text;
        said.len()
    })
}

/// Where the answer stands, as JSON in UTF-8.
#[unsafe(no_mangle)]
pub extern "C" fn said() -> *const u8 {
    SAID.with_borrow(|said| said.as_ptr())
}
