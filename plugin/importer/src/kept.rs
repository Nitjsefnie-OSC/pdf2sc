//! The first line of the report for a file of sizes that gives no part: which sizes the person has to draw with, and what to do.
//! Provenance: original code; the reasons and their next steps are those of reasons.txt.

use crate::words::Next;

/// The sizes of the file, when there is no part.
#[derive(Default)]
pub struct Kept {
    /// How many are in Parameters.
    pub there: usize,
    /// The others, and why.
    pub not: Vec<String>,
}

impl Kept {
    /// How it stands. Nobody should look for sizes that are not there.
    fn how(&self) -> String {
        let all = self.there + self.not.len();
        let what = match self.there {
            _ if all == 0 => "and the file has no sizes".into(),
            0 => "and none of its sizes could go into Parameters".into(),
            n if n == all => "but its sizes are in Parameters".into(),
            n => format!("and only {n} of its {all} sizes are in Parameters"),
        };
        format!("There is no part yet, {what}.")
    }

    pub fn line(&self, next: Next) -> String {
        let next = match next {
            Next::Yourself if self.there == 0 => "draw the part yourself.".into(),
            Next::Yourself => "draw the part yourself with them.".into(),
            Next::There(what) if what.contains("which views to use") => {
                "open this file again, and type which views to use.".into()
            }
            // The page reads the drawing again, not the file.
            next => next
                .said()
                .replace("open this PDF again", "open this file again")
                .replace("open this PDF on", "open your drawing on"),
        };
        format!("{} Next: {next}", self.how())
    }
}
