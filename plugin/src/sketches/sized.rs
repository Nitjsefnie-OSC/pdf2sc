//! The sizes of the drawing on the sketches of its views (#359): to which view each belongs, and what a person has to know of them.
//! Provenance: original code.

use super::held::{Exact, Held, How};
use super::solve::{Rule, Shape, System, miss};
use super::ties::{Finder, Size};
use super::written::{Called, Pen};
use super::{NEAR, SLIP, Sketches};
use crate::build::flat::slack;
use crate::build::given::Turn;
use crate::build::page::{MARK_OFF, bounds};
use crate::build::views::marks;
use crate::file::{File, Kind};
use crate::general::Role;
use crate::holds::role;

/// Units of the page: how far a mark can be from its place, and how level a line is in a file that was drawn.
const MARK: f64 = 0.5;
const LEVEL: f64 = 0.05;

/// A size that the sketch does not have as the drawing says it.
pub struct Off {
    pub size: usize,
    pub is_angle: bool,
    /// What the sketch has, in mm or degrees.
    pub now: f64,
}

/// What a person has to know of the dimensions.
#[derive(Default)]
pub struct Told {
    /// How many sizes are dimensions.
    pub there: usize,
    pub off: Vec<Off>,
    /// A change of these changes nothing.
    pub follow: Vec<usize>,
    /// These have no place in a sketch.
    pub without: Vec<usize>,
    /// The number of a view, and how many of its places no size holds.
    pub loose: Vec<(usize, usize)>,
}

impl Sketches {
    fn fits(&self, is: f64, wanted: f64) -> bool {
        wanted > 0.0 && (is / wanted - 1.0).abs() < NEAR + SLIP * self.by / wanted
    }

    /// The sizes in mm and radians: those that are to drive the sketch first. One that is only for reference comes last. A size
    /// that is not in Parameters is none here: the report says why it is not, and nothing would say what drives the sketch.
    fn sizes(&self, file: &File) -> Vec<Size> {
        let Ok(turn) = Turn::new(file.drawing.turn) else {
            return Vec::new();
        };
        let pen = Pen::new(self.page, self.by);
        let factor = file.drawing.unit.map_or(1.0, |u| u.factor());
        let one = |s: crate::build::Given| {
            let d = &file.dimensions[s.size];
            self.called.names.get(s.size)?.as_ref()?;
            let value = d.value.filter(|v| *v > 0.0)?;
            let value = match s.kind {
                Kind::Length | Kind::Diameter | Kind::Radius => value * factor,
                Kind::Angle => value.to_radians(),
                Kind::Note => return None,
            };
            Some(Size {
                size: s.size,
                kind: s.kind,
                value,
                count: d.count as usize,
                marks: s.points.iter().map(|p| pen.at(*p)).collect(),
            })
        };
        let mut out: Vec<Size> = marks(file, &turn).into_iter().filter_map(one).collect();
        out.retain(|s| !s.marks.is_empty());
        out.sort_by_key(|s| {
            let last = matches!(role(&file.dimensions[s.size]), Some(Role::Reference));
            (last, self.called.asked.contains_key(&s.size), s.size)
        });
        out
    }

    /// The view of a size: the nearest one that has its two places. When it does not fit the lines there, it can be of another
    /// view, so only the nearest one of all counts.
    fn view_of(&self, s: &Size, shapes: &[(Shape, usize)], exact: Exact) -> Option<usize> {
        let mine = bounds(&s.marks);
        let far = |shape: &Shape| {
            let b = bounds(&shape.spots);
            let along = |k: usize| (mine[k] - b[k + 2]).max(b[k] - mine[k + 2]).max(0.0);
            along(0).hypot(along(1))
        };
        let least = shapes.iter().map(|v| far(&v.0)).fold(f64::MAX, f64::min);
        let one = |(i, (shape, outline)): (usize, &(Shape, usize))| {
            let mut system = System::new(shape.clone());
            let tie = Finder {
                system: &mut system,
                outline: *outline,
                off: exact.mark,
            }
            .tie(s)?;
            let is = system.shape.measure(tie.rule)?.abs();
            let fits = match tie.rule {
                Rule::Turn(..) => miss(tie.rule, is, s.value).abs() < 0.1,
                _ => self.fits(is, s.value),
            };
            let away = far(shape);
            (fits || away <= least).then_some((!fits, away, i))
        };
        let all = shapes.iter().enumerate().filter_map(one);
        all.min_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)))
            .map(|a| a.2)
    }

    /// The same sketches with the sizes of the drawing that are in Parameters. Those that are not sure drive a sketch only behind
    /// the others.
    pub fn with_sizes(mut self, file: &File, called: Called) -> Self {
        self.called = called;
        let level = if file.drawing.is_picture() {
            MARK_OFF
        } else {
            LEVEL
        };
        let exact = Exact {
            mark: MARK * self.by,
            level: level * self.by,
            slack: [slack(file, false), slack(file, true).to_radians()],
        };
        let shape = |v| {
            let (pen, [_, outline]) = self.pen(v);
            (pen.shape, outline)
        };
        let shapes: Vec<(Shape, usize)> = self.views.iter().map(shape).collect();
        let mut each: Vec<Vec<Size>> = vec![Vec::new(); shapes.len()];
        for s in self.sizes(file) {
            match self.view_of(&s, &shapes, exact) {
                Some(i) => each[i].push(s),
                None => self.without.push(s.size),
            }
        }
        let fits = |is: f64, wanted: f64| self.fits(is, wanted);
        let held: Vec<Held> = shapes
            .into_iter()
            .zip(&each)
            .map(|((shape, outline), sizes)| Held::new(shape, outline, sizes, exact, &fits))
            .collect();
        for (v, held) in self.views.iter_mut().zip(held) {
            let long = |r: Rule| !matches!(r, Rule::Turn(..));
            let long = held.dims.iter().filter(|d| long(d.tie.rule)).count();
            let same = held.dims.iter().all(|d| !matches!(d.how, How::Off(_)));
            // Two sizes that agree with their lines say how large the view is, and so does one with the others of the sheet.
            let scale = long > 1 && self.can_be_known || long > 0 && self.is_known;
            v.sure |= scale && same && !held.other_scale && !v.against;
            v.held = Some(held);
        }
        self
    }

    pub fn told(&self) -> Told {
        let mut out = Told {
            without: self.without.clone(),
            ..Told::default()
        };
        for v in &self.views {
            let Some(held) = &v.held else { continue };
            out.there += held.dims.len();
            out.without.extend(&held.untied);
            for dim in &held.dims {
                match dim.how {
                    How::Drives => {}
                    How::Follows => out.follow.push(dim.size),
                    How::Off(now) => {
                        let is_angle = matches!(dim.tie.rule, Rule::Turn(..));
                        let now = if is_angle { now.to_degrees() } else { now };
                        let size = dim.size;
                        out.off.push(Off {
                            size,
                            is_angle,
                            now,
                        });
                    }
                }
            }
            if held.loose > 0 && !held.dims.is_empty() {
                out.loose.push((v.number, held.loose));
            }
        }
        out
    }
}
