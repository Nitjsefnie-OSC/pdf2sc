//! The strokes of a page as lines and arcs. Single straight ones that go on end to end are put together first.
//! Provenance: original code, moved out of page.rs.

use crate::Page;
use crate::pen::Pen;
use crate::shapes::{self, Found, Run, distance};

impl Page {
    fn stroked(&mut self, run: &Run, pen: &Pen) {
        let mut found = Found::default();
        shapes::split(run, self.fine, &mut found);
        self.lines
            .extend(found.lines.into_iter().map(|l| (l, Some(pen.clone()))));
        self.arcs
            .extend(found.arcs.into_iter().map(|a| (a, pen.clone())));
    }

    pub(crate) fn flush(&mut self) {
        if let Some((run, pen)) = self.row.take() {
            self.stroked(&run, &pen);
        }
    }

    /// Single straight strokes that go on end to end are one run: a round can be written like that (#89).
    pub(crate) fn stroke(&mut self, run: Run, pen: Pen) {
        let one = run.points.len() == 2 && !run.bent[0];
        if one
            && let Some((row, with)) = &mut self.row
            && *with == pen
            && row
                .points
                .last()
                .is_some_and(|p| distance(*p, run.points[0]) < 0.01)
        {
            row.points.push(run.points[1]);
            row.bent.push(false);
            return;
        }
        self.flush();
        if one {
            self.row = Some((run, pen));
        } else {
            self.stroked(&run, &pen);
        }
    }
}
