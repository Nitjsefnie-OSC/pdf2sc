//! Groups of level and upright lines that touch each other, as in a title block or a table, and the frame of the sheet.
//! Provenance: port of `grids` and `rimOf` in `web/page/read-sheet.js`, of this repository.

use super::geometry::{Area, box_of};
use crate::shapes::{Point, distance};
use std::collections::{BTreeMap, BTreeSet};

pub struct Grid {
    pub area: Area,
    pub flats: Vec<Area>,
    pub rows: usize,
    pub posts: usize,
}

const MOST_LINES: usize = 8000;

fn root(parent: &mut [usize], mut i: usize) -> usize {
    while parent[i] != i {
        parent[i] = parent[parent[i]];
        i = parent[i];
    }
    i
}

/// The long lines of the sheet's own frame are left out.
pub fn grids(lines: &[[Point; 2]], size: [f64; 2]) -> Vec<Grid> {
    let most = 0.62 * size[0].max(size[1]);
    let boxes: Vec<Area> = lines
        .iter()
        .filter(|[a, b]| {
            let long = distance(*a, *b);
            ((a[0] - b[0]).abs() < 0.4 || (a[1] - b[1]).abs() < 0.4) && long > 6.0 && long < most
        })
        .take(MOST_LINES)
        .map(|l| box_of(l))
        .collect();
    let mut parent: Vec<usize> = (0..boxes.len()).collect();
    let mut order = parent.clone();
    order.sort_by(|i, k| boxes[*i][0].total_cmp(&boxes[*k][0]));
    let is_flat = |b: &Area| b[2] - b[0] > b[3] - b[1];
    let mut open: Vec<usize> = Vec::new();
    for i in order {
        let o = boxes[i];
        open.retain(|k| boxes[*k][2] >= o[0] - 0.6);
        for k in &open {
            let c = boxes[*k];
            if is_flat(&o) != is_flat(&c) && c[1] <= o[3] + 0.6 && c[3] >= o[1] - 0.6 {
                let (a, b) = (root(&mut parent, i), root(&mut parent, *k));
                parent[a] = b;
            }
        }
        open.push(i);
    }
    let mut groups: BTreeMap<usize, Vec<Area>> = BTreeMap::new();
    for (i, b) in boxes.iter().enumerate() {
        groups.entry(root(&mut parent, i)).or_default().push(*b);
    }
    let steps = |list: &[Area], i: usize| {
        let all = list.iter().filter(|b| b[3 - i] - b[1 - i] < 0.5);
        let at: BTreeSet<i64> = all.map(|b| (b[1 - i] / 2.0).round() as i64).collect();
        at.len()
    };
    groups
        .into_values()
        .map(|list| {
            let corners: Vec<Point> = list
                .iter()
                .flat_map(|b| [[b[0], b[1]], [b[2], b[3]]])
                .collect();
            Grid {
                area: box_of(&corners),
                rows: steps(&list, 0),
                posts: steps(&list, 1),
                flats: list.into_iter().filter(|b| b[3] - b[1] < 0.5).collect(),
            }
        })
        .collect()
}

/// The sheet's frame: the longest lines, near the edge.
pub fn rim_of(lines: &[[Point; 2]], all: Area, size: [f64; 2]) -> Option<Area> {
    let (mut level, mut upright) = (Vec::new(), Vec::new());
    for [a, b] in lines {
        let (w, h) = ((a[0] - b[0]).abs(), (a[1] - b[1]).abs());
        let long = distance(*a, *b) > 0.8 * if w > h { size[0] } else { size[1] };
        if long && h < 1.0 {
            level.push(a[1]);
        }
        if long && w < 1.0 {
            upright.push(a[0]);
        }
    }
    if level.len() + upright.len() < 3 {
        return None;
    }
    let inner = |list: &[f64], i: usize| {
        let near = 0.12 * size[i % 2];
        let own = list.iter().copied();
        if i < 2 {
            let close = own.filter(|v| v - all[i] < near);
            close.reduce(f64::max).unwrap_or(all[i])
        } else {
            let close = own.filter(|v| all[i] - v < near);
            close.reduce(f64::min).unwrap_or(all[i])
        }
    };
    Some([
        inner(&upright, 0),
        inner(&level, 1),
        inner(&upright, 2),
        inner(&level, 3),
    ])
}
