//! How often the marks and lines of a page may be compared: a drawing is hostile input, and thousands of slashes on one line
//! would take minutes. A count and no clock, so the same sheet gives the same answer.
//! Provenance: original code.

/// So many looks a page may take, about a second. With more it is refused, with a sentence.
const MOST: usize = 300_000_000;

/// The looks that are left for a page.
pub struct Looks(usize);

impl Looks {
    pub fn new() -> Self {
        Self(MOST)
    }

    /// Takes so many looks off. None: there are not so many left.
    pub fn spend(&mut self, looks: usize) -> Option<()> {
        self.0 = self.0.checked_sub(looks)?;
        Some(())
    }
}
