//! Which stretches of the lines only join two shapes (#113): the dimension line between two arrows that are drawn as closed
//! triangles closes nothing itself. A line is looked at in stretches, from one place where another one meets it to the next.
//! Provenance: original code; the usual walk through a graph that finds its bridges.

/// An end of one item that lies on another one. The two ends of item i have the numbers 2i and 2i + 1.
pub struct Met {
    pub end: usize,
    pub on: usize,
    /// Whether it is at the first and at the last end of that one too.
    pub at: [bool; 2],
    /// Else how far along that one, as a share of it.
    pub along: f64,
}

/// A piece of an item, from one share of it to another, and the numbers of the places where it begins and ends.
#[derive(Clone, Copy)]
pub struct Stretch {
    pub item: usize,
    pub places: [usize; 2],
    pub reach: [f64; 2],
}

pub fn root(of: &mut [usize], mut i: usize) -> usize {
    while of[i] != i {
        of[i] = of[of[i]];
        i = of[i];
    }
    i
}

pub fn join(of: &mut [usize], a: usize, b: usize) {
    let (a, b) = (root(of, a), root(of, b));
    of[a.max(b)] = a.min(b);
}

/// The stretches of the items that stay, and which places are one. `open`: whether an item has ends; a whole circle has none,
/// and all that meets it is at its one place 2i.
pub fn stretches(open: &[bool], stays: &[bool], met: &[Met]) -> (Vec<Stretch>, Vec<usize>) {
    let ends = 2 * open.len();
    let mut place: Vec<usize> = (0..ends + met.len()).collect();
    let mut stops: Vec<Vec<(f64, usize)>> = vec![Vec::new(); open.len()];
    for (n, m) in met.iter().enumerate() {
        if !stays[m.end / 2] || !stays[m.on] {
            continue;
        }
        if !open[m.on] {
            join(&mut place, m.end, 2 * m.on);
        } else if m.at != [false; 2] {
            for k in (0..2).filter(|k| m.at[*k]) {
                join(&mut place, m.end, 2 * m.on + k);
            }
        } else {
            join(&mut place, m.end, ends + n);
            stops[m.on].push((m.along, ends + n));
        }
    }
    let mut out = Vec::new();
    for (item, mut stops) in stops.into_iter().enumerate() {
        if !stays[item] || !open[item] {
            continue;
        }
        stops.sort_by(|a, b| a.0.total_cmp(&b.0));
        let last = (1.0, 2 * item + 1);
        stops.push(last);
        let mut from = (0.0, 2 * item);
        for to in stops {
            let places = [root(&mut place, from.1), root(&mut place, to.1)];
            // Several ends at one place are one stop.
            if places[0] == places[1] && to.1 != last.1 {
                continue;
            }
            out.push(Stretch {
                item,
                places,
                reach: [from.0, to.0],
            });
            from = to;
        }
    }
    (out, place)
}

/// Which of the stretches only join two others: without such a one they would hang together no more. `n`: how many places
/// there are. With a list in place of calls, so that a long row of lines is no deep one.
pub fn bridges(all: &[Stretch], n: usize) -> Vec<bool> {
    // The ways out of each place, one place after the other in one list.
    let mut first = vec![0_usize; n + 1];
    for p in all.iter().flat_map(|s| s.places) {
        first[p + 1] += 1;
    }
    for p in 0..n {
        first[p + 1] += first[p];
    }
    let mut free = first.clone();
    let mut ways = vec![(0_usize, 0_usize); 2 * all.len()];
    for (i, s) in all.iter().enumerate() {
        let [a, b] = s.places;
        for (from, to) in [(a, b), (b, a)] {
            ways[free[from]] = (to, i);
            free[from] += 1;
        }
    }
    let (mut order, mut low) = (vec![0_usize; n], vec![0_usize; n]);
    let (mut count, mut out) = (0, vec![false; all.len()]);
    for s in all {
        let start = s.places[0];
        if order[start] > 0 {
            continue;
        }
        count += 1;
        (order[start], low[start]) = (count, count);
        let mut walk = vec![(start, usize::MAX, first[start])];
        while let Some((node, came, next)) = walk.last_mut() {
            let (node, came) = (*node, *came);
            if *next == first[node + 1] {
                walk.pop();
                if let Some((before, ..)) = walk.last() {
                    low[*before] = low[*before].min(low[node]);
                    out[came] = low[node] > order[*before];
                }
                continue;
            }
            let (to, by) = ways[*next];
            *next += 1;
            if by == came {
                continue;
            }
            if order[to] == 0 {
                count += 1;
                (order[to], low[to]) = (count, count);
                walk.push((to, by, first[to]));
            } else {
                low[node] = low[node].min(order[to]);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(places: &[[usize; 2]]) -> Vec<bool> {
        let stretch = |p: &[usize; 2]| Stretch {
            item: 0,
            places: *p,
            reach: [0.0, 1.0],
        };
        let all: Vec<Stretch> = places.iter().map(stretch).collect();
        bridges(&all, 8)
    }

    #[test]
    fn only_what_joins_two_rounds_is_a_bridge() {
        // Two triangles, and the line between them.
        let mut all = vec![[0, 1], [1, 2], [2, 0], [2, 3], [3, 4], [4, 5], [5, 3]];
        let line = |i: usize| i == 3;
        assert_eq!(found(&all), (0..7).map(line).collect::<Vec<_>>());
        // A second way between them, also between the same two places: none is.
        for more in [[0, 5], [2, 3]] {
            all.push(more);
            assert_eq!(found(&all), [false; 8]);
            all.pop();
        }
        // A tail, and one that comes back to its own place.
        assert_eq!(found(&[[0, 1], [1, 1]]), [true, false]);
    }
}
