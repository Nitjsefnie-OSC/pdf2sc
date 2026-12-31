//! Is a shape that touches the frame of the sheet nothing but the frame and its title block (#358)? A view that hangs on them is one
//! shape with them. So each face between their lines has to be known: as a cell with a text that the reader found in a title block or a
//! table, or with the sign of the projection, as an empty cell among such cells, as the margin of the sheet, or as the place where the views stand.
//! Provenance: original code; plane geometry.

use super::Given;
use super::left_lines::Shape;
use super::page::{Bounds, P, TOUCH, View, near};
use std::collections::BTreeSet;

/// With more places than this between its lines nothing is known, and the shape stays a question.
const MOST: usize = 40_000;
/// Points: a mark of a size that is no farther away stands at the line.
const AT: f64 = 1.0;

/// A closed shape that stands where a frame or a title block does.
pub struct Block {
    pub shape: Shape,
    /// The box of each piece of its lines.
    pub pieces: Vec<Bounds>,
    /// The frame of the sheet, and whether there is room for something else beside it.
    pub frame: (Bounds, bool),
    /// Its lines are in `Left::frame`, which says that they are of the sheet.
    pub counted: bool,
}

/// What lies between lines and has none in it.
struct Face {
    bounds: Bounds,
    /// As [column, row].
    places: Vec<[usize; 2]>,
}

/// A step from one field to the next one: along the paper's x or y, over which line, and to which field.
type Step = (usize, usize, [usize; 2]);

/// The lines as a grid: the places of all upright and of all level ones, and between which of its fields a line runs.
struct Grid {
    at: [Vec<f64>; 2],
    /// The way across the line, its number there, and the field along it.
    walls: BTreeSet<[usize; 3]>,
}

impl Grid {
    /// None when a line is slanted or round, or when there are too many.
    fn new(pieces: &[Bounds]) -> Option<Self> {
        let straight = |b: &Bounds| (0..2).any(|k| b[k + 2] - b[k] < TOUCH);
        if pieces.is_empty() || !pieces.iter().all(straight) {
            return None;
        }
        let at = [0, 1].map(|k| {
            let mut all: Vec<f64> = pieces.iter().flat_map(|b| [b[k], b[k + 2]]).collect();
            all.sort_by(f64::total_cmp);
            all.dedup_by(|b, a| *b - *a < TOUCH);
            // A field more on each side: all of them together are what is outside.
            let ends = [all[0] - 9.0, all[all.len() - 1] + 9.0];
            [&ends[..1], &all, &ends[1..]].concat()
        });
        if at[0].len() * at[1].len() > MOST {
            return None;
        }
        // The first of some that are nearly one stands for all of them.
        let place = |k: usize, v: f64| at[k].iter().rposition(|a| *a <= v);
        let mut walls = BTreeSet::new();
        for b in pieces {
            // The coordinate that is the same along it.
            let k = usize::from(b[2] - b[0] >= b[3] - b[1]);
            let line = place(k, b[k])?;
            let (from, to) = (place(1 - k, b[1 - k])?, place(1 - k, b[3 - k])?);
            walls.extend((from..to).map(|i| [k, line, i]));
        }
        Some(Grid { at, walls })
    }

    fn field(&self, p: [usize; 2]) -> Bounds {
        let [x, y] = [0, 1].map(|k| [self.at[k][p[k]], self.at[k][p[k] + 1]]);
        [x[0], y[0], x[1], y[1]]
    }

    fn around(&self, p: [usize; 2]) -> Vec<Step> {
        let mut out = Vec::new();
        for k in 0..2 {
            let mut to = p;
            if p[k] > 0 {
                to[k] = p[k] - 1;
                out.push((k, p[k], to));
            }
            if p[k] + 2 < self.at[k].len() {
                to[k] = p[k] + 1;
                out.push((k, p[k] + 1, to));
            }
        }
        out
    }

    fn is_wall(&self, (k, line, p): &Step) -> bool {
        self.walls.contains(&[*k, *line, p[1 - k]])
    }

    /// All faces, the one outside first, and the number of the face of each field.
    fn faces(&self) -> (Vec<Face>, Vec<Vec<usize>>) {
        let [wide, high] = [0, 1].map(|k| self.at[k].len() - 1);
        let mut of = vec![vec![usize::MAX; high]; wide];
        let mut out = Vec::new();
        for first in (0..wide).flat_map(|x| (0..high).map(move |y| [x, y])) {
            if of[first[0]][first[1]] != usize::MAX {
                continue;
            }
            let (mut places, mut next) = (Vec::new(), vec![first]);
            of[first[0]][first[1]] = out.len();
            let mut bounds = self.field(first);
            while let Some(p) = next.pop() {
                let b = self.field(p);
                for k in 0..2 {
                    bounds[k] = bounds[k].min(b[k]);
                    bounds[k + 2] = bounds[k + 2].max(b[k + 2]);
                }
                places.push(p);
                for step in self.around(p) {
                    let [x, y] = step.2;
                    if !self.is_wall(&step) && of[x][y] == usize::MAX {
                        of[x][y] = out.len();
                        next.push([x, y]);
                    }
                }
            }
            out.push(Face { bounds, places });
        }
        (out, of)
    }
}

fn overlap(a: &Bounds, b: &Bounds) -> bool {
    (0..2).all(|k| a[k] < b[k + 2] && b[k] < a[k + 2])
}

fn holds(b: &Bounds, p: &P) -> bool {
    (0..2).all(|k| b[k] <= p[k] && p[k] <= b[k + 2])
}

/// Whether a size is measured at this face: it has a mark in it or at its edge, or two in line with its two sides.
fn is_measured(b: &Bounds, marks: &[&[P]]) -> bool {
    let wide = [b[0] - AT, b[1] - AT, b[2] + AT, b[3] + AT];
    marks.iter().any(|points| {
        let level = |k: usize, v: f64| points.iter().any(|p| near(p[k], v, AT));
        points.iter().any(|p| holds(&wide, p))
            || (0..2).any(|k| level(k, b[k]) && level(k, b[k + 2]))
    })
}

impl Block {
    /// `words`: the middles of the texts that the reader found in the title block, in a table and at the edge of the sheet, and of the
    /// sign of the projection.
    pub fn is_sure(&self, words: &[P], views: &[View], sizes: [&[Given]; 2]) -> bool {
        let marks = sizes.into_iter().flatten().map(|s| s.points.as_slice());
        let marks: Vec<&[P]> = marks.collect();
        let Some(grid) = Grid::new(&self.pieces) else {
            return false;
        };
        let (faces, of) = grid.faces();
        let (frame, has_room) = &self.frame;
        let views: Vec<Bounds> = views.iter().map(|v| [v.x0, v.y0, v.x1, v.y1]).collect();
        // Outside of the shape, or where the views stand.
        let is_open = |(n, f): (usize, &Face)| {
            let shows = |p: &[usize; 2]| views.iter().any(|v| overlap(&grid.field(*p), v));
            n == 0 || f.places.iter().any(shows)
        };
        let open: Vec<bool> = faces.iter().enumerate().map(is_open).collect();
        let has_word = |f: &Face| {
            let mut near = words.iter().filter(|w| holds(&f.bounds, w));
            near.any(|w| f.places.iter().any(|p| holds(&grid.field(*p), w)))
        };
        let said: Vec<bool> = faces.iter().map(has_word).collect();
        let is_cell = |n: &usize| !open[*n] && said[*n];
        let cells: Vec<Bounds> = (0..faces.len())
            .filter(is_cell)
            .map(|n| faces[n].bounds)
            .collect();
        let known = |n: usize| {
            let (f, b) = (&faces[n], &faces[n].bounds);
            let beyond = |k: usize| b[k + 2] < frame[k] + TOUCH || frame[k + 2] - TOUCH < b[k];
            if !has_room && (0..2).any(beyond) {
                return true;
            }
            // The strip between the two lines of a frame.
            let goes_around = |v: &Bounds| (0..2).all(|k| b[k] < v[k] && v[k + 2] < b[k + 2]);
            if !views.is_empty() && views.iter().all(goes_around) {
                return true;
            }
            if is_measured(b, &marks) {
                return false;
            }
            // An empty cell: it is as wide or as high as one with a text, or it is closed in by cells and the frame. A view that
            // hangs on a block has a side where the block ends.
            let same =
                |c: &Bounds| (0..2).any(|k| near(b[k], c[k], AT) && near(b[k + 2], c[k + 2], AT));
            let ends = |p: &[usize; 2]| {
                grid.around(*p).iter().any(|(k, line, [x, y])| {
                    let v = grid.at[*k][*line];
                    let on_frame = near(v, frame[*k], TOUCH) || near(v, frame[k + 2], TOUCH);
                    open[of[*x][*y]] && !on_frame
                })
            };
            said[n] || cells.iter().any(same) || !cells.is_empty() && !f.places.iter().any(ends)
        };
        (0..faces.len()).all(|n| open[n] || known(n))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: Bounds = [20.0, 20.0, 780.0, 580.0];
    const WORDS: [P; 3] = [[550.0, 520.0], [700.0, 520.0], [550.0, 560.0]];

    /// A frame with a block of two rows in its lower right corner, and more lines.
    fn sure(more: &[Bounds], words: &[P]) -> bool {
        let own = [
            [20.0, 20.0, 780.0, 20.0],
            [780.0, 20.0, 780.0, 580.0],
            [20.0, 580.0, 780.0, 580.0],
            [20.0, 20.0, 20.0, 580.0],
            [500.0, 500.0, 780.0, 500.0],
            [500.0, 540.0, 780.0, 540.0],
            [500.0, 500.0, 500.0, 580.0],
            [640.0, 500.0, 640.0, 580.0],
        ];
        let block = Block {
            shape: Shape {
                bounds: FRAME,
                around_a_view: true,
            },
            pieces: [&own[..], more].concat(),
            frame: (FRAME, false),
            counted: false,
        };
        let view = View::new(vec![([100.0, 100.0], [300.0, 200.0])], &[]);
        block.is_sure(words, &[view], [&[], &[]])
    }

    #[test]
    fn a_frame_with_its_title_block_is_known_and_an_empty_cell_of_it_too() {
        assert!(sure(&[], &WORDS));
        assert!(!sure(&[], &[]), "cells without a text");
        // A line around it, and a mark between the two.
        let margin = [
            [10.0, 10.0, 790.0, 10.0],
            [790.0, 10.0, 790.0, 590.0],
            [10.0, 590.0, 790.0, 590.0],
            [10.0, 10.0, 10.0, 590.0],
            [400.0, 10.0, 400.0, 20.0],
        ];
        assert!(sure(&margin, &WORDS));
        // One more row of empty cells above it, as in a list of changes.
        let row = [
            [500.0, 460.0, 780.0, 460.0],
            [500.0, 460.0, 500.0, 500.0],
            [640.0, 460.0, 640.0, 500.0],
        ];
        assert!(sure(&row, &WORDS));
    }

    #[test]
    fn what_hangs_on_a_title_block_or_on_the_frame_is_not_known() {
        let on_top = [
            [560.0, 420.0, 620.0, 420.0],
            [560.0, 420.0, 560.0, 500.0],
            [620.0, 420.0, 620.0, 500.0],
        ];
        assert!(!sure(&on_top, &WORDS));
        let on_the_frame = [
            [20.0, 300.0, 90.0, 300.0],
            [20.0, 360.0, 90.0, 360.0],
            [90.0, 300.0, 90.0, 360.0],
        ];
        assert!(!sure(&on_the_frame, &WORDS));
        assert!(!sure(&[[560.0, 420.0, 600.0, 500.0]], &WORDS), "slanted");
    }

    #[test]
    fn a_cell_at_which_a_size_is_measured_is_none() {
        let cell = [500.0, 500.0, 640.0, 540.0];
        let is = |p: P, q: P| is_measured(&cell, &[&[p, q]]);
        assert!(is([500.0, 440.0], [640.0, 440.0]), "its width");
        assert!(is([640.0, 520.0], [700.0, 520.0]), "from its side");
        assert!(!is([500.0, 440.0], [600.0, 440.0]), "something else");
    }
}
