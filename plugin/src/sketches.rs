//! What a person gets when no part can be made (#201): the outline of each view as a sketch in true size, on its place of the
//! sheet. It is no part, and its name says so. Whether the scale is sure is said at each view, never guessed in silence.
//! Provenance: original code; the fields of a sketch are those of SolidCraft's design format (crates/doc, v0.75.0).

use crate::build::by_kind::groups;
use crate::build::given::Turn;
use crate::build::heaps::{Heap, heaps, line_up, numbered};
use crate::build::page::{Arc, Group, Line, P, bounds, circle, dist, outlines};
use crate::build::pictures::{pictures, specks};
use crate::build::views::{at_places, marks, owners};
use crate::build::{Given, frame::without_frame, scale::scale};
use crate::file::{Drawing, File, Kind};
use crate::size_lines::{Counted, still_goes_around};
use crate::unit::is_known;
use crate::{CHECK, short};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// The first words of a design without a part.
pub const NO_PART: &str = "NOT A FINISHED PART";

/// More lines than this in the outlines, or in one view with its dashed ones, are a picture or an engraving.
const MOST: usize = 4000;
/// Points of the page: ends that are one corner. Files round their places, and an outline with gaps encloses nothing.
const CORNER: f64 = 0.1;
/// So near is the length of a line to its number, with a slip of so many points.
const NEAR: f64 = 0.01;
const SLIP: f64 = 0.6;
/// mm for a point of the paper.
const POINT: f64 = 25.4 / 72.0;

struct Drawn {
    /// Its number, as the reasons for no part have it.
    number: usize,
    shape: Heap,
    /// Dashed: they are no outline.
    hidden: (Vec<Line>, Vec<Arc>),
    sure: bool,
}

impl Drawn {
    fn many(&self) -> usize {
        let (lines, arcs) = &self.hidden;
        self.shape.lines.len() + self.shape.arcs.len() + lines.len() + arcs.len()
    }
}

/// The views of a drawing, to be written as sketches.
pub struct Sketches {
    views: Vec<Drawn>,
    /// All shapes with their numbers, also those that are taken for no view: left, upper, right and lower end.
    shapes: Vec<(usize, [f64; 4])>,
    /// mm of the part for one unit of the page.
    pub by: f64,
    /// Left, upper, right and lower end of the page as it is turned.
    page: [f64; 4],
    /// The lines of the sizes that are no real lines of these sketches.
    pub of_sizes: Counted,
}

/// Where a circle with a number in it stands that can be a hole.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hole {
    /// In the view of this number, or in a shape that was taken for no view: from its left side to the right one and from the lower one
    /// to the upper one, as shares.
    In(usize, P),
    /// In no view that was found, but something around it can be an outline.
    Unknown,
}

/// Can a circle that was taken as a number of an inspection be a hole of the part (#366)? This is the one judgement about that, for the
/// importer and for the lines that the web page saves. `views`: found without these circles. `outside`: the reader saw that nothing can
/// be an outline around it. That counts only in no view, because the reader does not know the views.
pub fn can_be_hole(views: Option<&Sketches>, circle: P, outside: bool) -> Option<Hole> {
    let found = views.and_then(|v| v.place_of(circle));
    let found = found.map(|(number, at)| Hole::In(number, at));
    found.or_else(|| (!outside).then_some(Hole::Unknown))
}

/// The name of a design without a part. `name`: that of the drawing's file.
pub fn title(name: Option<&str>) -> String {
    let what = format!("{NO_PART}, only sketches and sizes");
    name.map_or(what.clone(), |n| format!("{what}: {}", short(n, 80)))
}

/// The name of a design whose part has a guess in it, or a size that is not sure. `name`: that of the drawing's file.
pub fn check_title(name: Option<&str>) -> String {
    let bare = |n: &str| {
        let ends = [".json", ".pdf2sc", ".pdf", ".PDF"];
        ends.iter().fold(n.to_string(), |n, end| {
            n.strip_suffix(end).map(String::from).unwrap_or(n)
        })
    };
    format!("CHECK: {}", short(&name.map_or("part".into(), bare), 80))
}

/// What one unit of the page is on the part, by each size that has a line or a round.
fn says(file: &File, sizes: &[Given]) -> Vec<(usize, f64, f64)> {
    let unit = file.drawing.unit.map_or(1.0, |u| u.factor());
    let one = |s: &Given| {
        let value = file.dimensions[s.size].value.filter(|v| *v > 0.0)? * unit;
        let long = match (s.kind, s.points.as_slice()) {
            (Kind::Length, &[p, q]) => dist(p, q),
            (Kind::Diameter, all) => 2.0 * circle(all)?.1,
            (Kind::Radius, all) => circle(all)?.1,
            _ => return None,
        };
        (long > 1.0).then_some((s.size, value / long, long))
    };
    sizes.iter().filter_map(one).collect()
}

fn fits(by: f64, (_, ratio, long): &(usize, f64, f64)) -> bool {
    (ratio / by - 1.0).abs() < NEAR + SLIP / long
}

/// The scale that most sizes say, when two or more do. A longer line says it more exactly.
fn by_sizes(all: &[(usize, f64, f64)]) -> Option<f64> {
    let group = |by: f64| all.iter().filter(move |s| fits(by, s));
    let best = all.iter().map(|s| s.1);
    let best = best.max_by_key(|by| group(*by).count())?;
    let n = group(best).count();
    let long: f64 = group(best).map(|s| s.2).sum();
    let mean = group(best).map(|s| s.1 * s.2).sum::<f64>() / long;
    (n >= 2 && 2 * n > all.len()).then_some(mean)
}

/// `1:2` and `1/2` of the title block, for one unit of the page.
fn by_title(drawing: &Drawing) -> Option<f64> {
    let said = drawing.title_block.scale.as_deref()?;
    let (paper, part) = said.split_once([':', '/'])?;
    let number = |t: &str| t.trim().replace(',', ".").parse::<f64>().ok();
    let (paper, part) = (number(paper)?, number(part)?);
    let by = POINT * part / paper;
    (!drawing.is_picture() && paper > 0.0 && (1e-4..1e4).contains(&by)).then_some(by)
}

/// The kind of line of the outlines; when no size points at one, the widest.
fn outline<'a>(groups: &'a [Group], sizes: &[Given]) -> Option<&'a Group> {
    let whole = groups.iter().filter(|g| !g.dash && g.lines.len() > 2);
    let widest = || whole.max_by(|a, b| a.width.total_cmp(&b.width));
    let found = outlines(groups, sizes).ok().or_else(widest)?;
    (found.lines.len() + found.arcs.len() <= MOST).then_some(found)
}

impl Sketches {
    /// None when the file has no lines that make a view. `against`: something on the drawing speaks against the unit of the file,
    /// or it is only a guess. Then no view is sure, whoever chose the unit. The file does not say it, so who calls has to.
    pub fn new(file: &File, against: bool) -> Option<Self> {
        let d = &file.drawing;
        let turn = Turn::new(d.turn).ok()?;
        let groups = groups(d, &turn);
        let page = bounds(&[[0.0, 0.0], turn.at([d.page.width, d.page.height])]);
        let sizes = marks(file, &turn);
        let outline = outline(&groups, &sizes)?;
        let shapes = numbered(
            heaps(&without_frame(outline, &groups, &sizes, page).0),
            page,
        );
        let all = says(file, &sizes);
        let known = by_sizes(&all);
        let by = known.or_else(|| scale(d)).or_else(|| by_title(d));
        let by = by.filter(|by| by.is_finite() && *by > 0.0).unwrap_or(POINT);
        // A view can have a scale of its own: only its sizes show that it has not, or those of a view in line with it. A size
        // whose ends are at no place of the view can be one of another view: it speaks against the scale, never for it.
        let mut votes = vec![(0, 0); shapes.len()];
        for one in &all {
            let its = sizes.iter().find(|s| s.size == one.0);
            if let Some(&[i]) = its.map(|s| owners(s, &shapes)).as_deref() {
                let fits = fits(by, one);
                let its = its.is_some_and(|s| at_places(s, &shapes[i]));
                votes[i].0 += usize::from(fits && its);
                votes[i].1 += usize::from(!fits || its);
            }
        }
        // In a wrong unit the sizes agree with each other just as well.
        let known = known.is_some() && is_known(file) && !against;
        let own = |i: usize| known && votes[i].0 > 0 && 2 * votes[i].0 > votes[i].1;
        let sure = |i: usize| {
            let beside = |k: usize| own(k) && line_up(&shapes[k].bounds, &shapes[i].bounds);
            own(i) || votes[i].1 == 0 && (0..shapes.len()).any(beside)
        };
        let sure: Vec<bool> = (0..shapes.len()).map(sure).collect();
        let dashed = || groups.iter().filter(|g| g.dash && !g.chain);
        let hidden = |b: &[f64; 4]| {
            let holds = |p: &P| (0..2).all(|k| b[k] - 1.0 < p[k] && p[k] < b[k + 2] + 1.0);
            let lines = dashed().flat_map(|g| &g.lines);
            let arcs = dashed().flat_map(|g| &g.arcs);
            let lines = lines.filter(|l| holds(&l.0) && holds(&l.1)).copied();
            let arcs = arcs.filter(|c| c.extremes().iter().all(holds)).copied();
            (lines.collect(), arcs.collect())
        };
        // Numbers and scales are found by now. What is left of a shape without the lines of its sizes says whether it is a view.
        let size_lines = file.size_lines.placed(&turn, &outline.lines);
        let mut shapes = shapes;
        let mut counted = vec![Counted::default(); shapes.len()];
        let all = shapes.iter_mut().zip(&mut counted);
        let doubtful: Vec<_> = all.map(|(s, n)| size_lines.taken_out(s, n)).collect();
        let all = shapes.iter().zip(&doubtful);
        let is_view: Vec<bool> = all.map(|(s, d)| still_goes_around(s, d)).collect();
        let mut gone = pictures(&shapes, &sizes);
        gone.extend(specks(&shapes, &sizes));
        // Without the pictures the person would have nothing.
        if !(0..shapes.len()).any(|i| is_view[i] && !gone.contains(&i)) {
            gone.clear();
        }
        let every = (1..).zip(shapes.iter().map(|s| s.bounds)).collect();
        let views = shapes.into_iter().zip(sure).zip(doubtful).enumerate();
        let views: Vec<Drawn> = views
            .filter(|(i, _)| is_view[*i] && !gone.contains(i))
            .map(|(i, ((shape, sure), (lines, arcs)))| {
                let mut hidden: (Vec<Line>, Vec<Arc>) = hidden(&shape.bounds);
                hidden.0.extend(lines);
                hidden.1.extend(arcs);
                Drawn {
                    number: i + 1,
                    hidden,
                    shape,
                    sure,
                }
            })
            .filter(|v| v.many() <= MOST)
            .collect();
        let its = views.iter().map(|v| counted[v.number - 1]);
        let of_sizes = its.fold(Counted::default(), |a, b| Counted {
            left_out: a.left_out + b.left_out,
            doubtful: a.doubtful + b.doubtful,
        });
        (!views.is_empty()).then_some(Sketches {
            views,
            shapes: every,
            by,
            page,
            of_sizes,
        })
    }

    pub fn count(&self) -> usize {
        self.views.len()
    }

    /// The number of the view at this place of the page as it is turned.
    pub fn number_at(&self, p: P) -> Option<usize> {
        let views = self.views.iter().map(|v| (v.number, v.shape.bounds));
        smallest(views, p).map(|its| its.0)
    }

    /// The same, and where it is in that view: from its left side to the right one and from the lower one to the upper one, as shares.
    /// In no view, it is looked for in the shapes that were taken for none.
    fn place_of(&self, p: P) -> Option<(usize, P)> {
        let views = self.views.iter().map(|v| (v.number, v.shape.bounds));
        let (number, b) =
            smallest(views, p).or_else(|| smallest(self.shapes.iter().copied(), p))?;
        let share = |k: usize| ((p[k] - b[k]) / (b[k + 2] - b[k]).max(1e-9)).clamp(0.0, 1.0);
        Some((number, [share(0), 1.0 - share(1)]))
    }

    /// How many views are marked, because nothing shows that their scale is right.
    pub fn unsure(&self) -> usize {
        self.views.iter().filter(|v| !v.sure).count()
    }

    /// One sketch for each view, with the ids from `first` on.
    pub fn features(&self, first: u64) -> Vec<Value> {
        let one = |(id, v): (u64, &Drawn)| {
            let name = if v.sure {
                format!("View {} (no part)", v.number)
            } else {
                format!("{CHECK}size of view {} (no part)", v.number)
            };
            json!({
                "id": id, "name": name, "type": "sketch", "plane": {"type": "origin", "name": "XY"},
                "sketch": self.sketch(v),
            })
        };
        (first..).zip(&self.views).map(one).collect()
    }

    /// The outline is real lines, so that a person can make a solid of it. What is hidden is only for construction.
    fn sketch(&self, v: &Drawn) -> Value {
        let mut pen = Pen {
            all: self,
            spots: Vec::new(),
            cells: BTreeMap::new(),
            curves: Vec::new(),
        };
        pen.draw(&v.shape.lines, &v.shape.arcs, false);
        pen.draw(&v.hidden.0, &v.hidden.1, true);
        let mut points = vec![json!({"id": "origin", "pos": [0.0, 0.0], "fixed": true})];
        for (i, p) in pen.spots.iter().enumerate() {
            points.push(json!({"id": format!("p{}", i + 1), "pos": self.at(*p), "fixed": true}));
        }
        json!({"points": points, "curves": pen.curves, "constraints": []})
    }

    /// The page has y down, the sketch y up.
    fn at(&self, p: P) -> P {
        [
            (p[0] - self.page[0]) * self.by,
            (self.page[3] - p[1]) * self.by,
        ]
    }
}

/// The smallest one that holds this place.
fn smallest(all: impl Iterator<Item = (usize, [f64; 4])>, p: P) -> Option<(usize, [f64; 4])> {
    let holds = |b: &[f64; 4]| (0..2).all(|k| b[k] - 1.0 < p[k] && p[k] < b[k + 2] + 1.0);
    let area = |b: &[f64; 4]| (b[2] - b[0]) * (b[3] - b[1]);
    all.filter(|(_, b)| holds(b))
        .min_by(|a, b| area(&a.1).total_cmp(&area(&b.1)))
}

struct Pen<'a> {
    all: &'a Sketches,
    spots: Vec<P>,
    /// Which of them are in a square of the page as wide as `CORNER`.
    cells: BTreeMap<[i64; 2], Vec<usize>>,
    curves: Vec<Value>,
}

impl Pen<'_> {
    /// The number of this place in the sketch. The first one is the origin.
    fn spot(&mut self, p: P) -> usize {
        let [x, y] = p.map(|v| (v / CORNER).floor() as i64);
        let near = |v: i64| [v.saturating_sub(1), v, v.saturating_add(1)];
        let cells = near(x).into_iter().flat_map(|x| near(y).map(|y| [x, y]));
        let here = cells.filter_map(|c| self.cells.get(&c)).flatten();
        let there = here.filter(|i| dist(self.spots[**i], p) < CORNER).min();
        there.copied().unwrap_or_else(|| {
            self.cells.entry([x, y]).or_default().push(self.spots.len());
            self.spots.push(p);
            self.spots.len() - 1
        }) + 1
    }

    fn draw(&mut self, lines: &[Line], arcs: &[Arc], construction: bool) {
        for (a, b) in lines {
            let (a, b) = (self.spot(*a), self.spot(*b));
            if a != b {
                self.add(json!({"type": "line", "a": a, "b": b}), construction);
            }
        }
        for arc in arcs {
            let c = self.spot(arc.centre);
            if arc.whole() {
                let r = arc.radius * self.all.by;
                self.add(json!({"type": "circle", "c": c, "r": r}), construction);
                continue;
            }
            // With y up the arc runs the other way round.
            let [b, a] = arc.ends().map(|p| self.spot(p));
            if a != b && a != c && b != c {
                self.add(json!({"type": "arc", "c": c, "a": a, "b": b}), construction);
            }
        }
    }

    fn add(&mut self, mut curve: Value, construction: bool) {
        curve["id"] = json!(format!("c{}", self.curves.len() + 1));
        curve["construction"] = json!(construction);
        self.curves.push(curve);
    }
}
