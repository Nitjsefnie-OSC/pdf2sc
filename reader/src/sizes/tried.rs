//! Remembers which steps of a pattern were tried at which letter, so that none is tried there twice.
//! Provenance: original code; the way is the textbook one of Thompson and Pike.

/// Which steps were tried at which letter, from the letter `first` on. It grows only as far as the steps come.
pub struct Tried {
    bits: Vec<u64>,
    wide: usize,
    first: usize,
}

impl Tried {
    pub fn new(steps: usize, first: usize) -> Self {
        Self {
            bits: Vec::new(),
            wide: steps / 64 + 1,
            first,
        }
    }

    pub fn is_new(&mut self, step: usize, at: usize) -> bool {
        let row = (at - self.first) * self.wide;
        if self.bits.len() < row + self.wide {
            self.bits.resize(row + self.wide, 0);
        }
        let bit = 1 << (step % 64);
        let word = &mut self.bits[row + step / 64];
        let is_new = *word & bit == 0;
        *word |= bit;
        is_new
    }

    /// For the search behind a place that ends here. A step that was tried behind this letter led to nothing, and never will: the
    /// way to the end of that place has no letter there.
    pub fn forget(&mut self, at: usize) {
        let row = (at - self.first) * self.wide;
        self.bits
            .iter_mut()
            .skip(row)
            .take(self.wide)
            .for_each(|w| *w = 0);
    }
}
