//! What nobody looks into on a page (#88): its pictures, and filled shapes of many corners. Only their boxes are kept.
//! Provenance: port of `web/page/opaque.js`, of this repository.

/// A page with more boxes has the rest in one.
const MOST: usize = 2000;

/// Left, top, right and bottom, in points of the page.
type Area = [f64; 4];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Opaque(pub Vec<Area>);

/// Do these two go on in each other, as the bands and the tiles of one picture do?
fn goes_on(a: &Area, b: &Area) -> bool {
    [0, 1].into_iter().any(|i| {
        (a[i] - b[i]).abs() < 1.0
            && (a[i + 2] - b[i + 2]).abs() < 1.0
            && a[1 - i] < b[3 - i] + 1.0
            && b[1 - i] < a[3 - i] + 1.0
    })
}

impl Opaque {
    pub fn add(&mut self, boxes: impl IntoIterator<Item = Area>) {
        for one in boxes {
            if one[0] < one[2] && one[1] < one[3] {
                self.put(one);
            }
        }
    }

    fn put(&mut self, mut one: Area) {
        while let Some(last) = self.0.last() {
            if self.0.len() < MOST && !goes_on(last, &one) {
                break;
            }
            one = [
                one[0].min(last[0]),
                one[1].min(last[1]),
                one[2].max(last[2]),
                one[3].max(last[3]),
            ];
            self.0.pop();
        }
        self.0.push(one);
    }
}

#[cfg(test)]
mod tests {
    use super::Opaque;

    #[test]
    fn bands_and_tiles_are_one_picture() {
        let mut all = Opaque::default();
        for (j, i) in (0..4).flat_map(|j| (0..3).map(move |i| (f64::from(j), f64::from(i)))) {
            all.add([[50.0 * i, 20.0 * j, 50.0 * i + 50.0, 20.0 * j + 20.0]]);
        }
        assert_eq!(all.0, [[0.0, 0.0, 150.0, 80.0]]);
        all.add([[300.0, 0.0, 310.0, 10.0], [400.0, 5.0, 400.0, 9.0]]);
        assert_eq!(all.0.len(), 2, "one apart, and one that covers nothing");
    }
}
