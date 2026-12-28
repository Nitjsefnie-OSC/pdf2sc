//! What a formula of the plan comes to. SolidCraft's file has beside each formula of a sketch the place that it gives.
//! Provenance: original code; the formulas are those that `plugin/src/build/num.rs` of this repository writes.

/// A formula with `{3}` for size 3, and what it comes to: mm, or degrees.
#[derive(Clone, Debug, PartialEq)]
pub struct Formula {
    pub text: String,
    pub value: f64,
}

impl Formula {
    /// `sizes`: how large each size is. None when it is no formula, or gives no number.
    pub fn new(text: &str, sizes: &[f64]) -> Option<Self> {
        let mut read = Reader {
            rest: text.trim_start(),
            sizes,
            deep: 0,
        };
        let value = read.sum()?;
        let text = text.to_string();
        (read.rest.is_empty() && value.is_finite()).then_some(Formula { text, value })
    }
}

/// More brackets in brackets than any formula of the plan has.
const DEEPEST: usize = 200;

struct Reader<'a> {
    rest: &'a str,
    sizes: &'a [f64],
    deep: usize,
}

impl Reader<'_> {
    fn take(&mut self, sign: &str) -> bool {
        match self.rest.strip_prefix(sign) {
            Some(rest) => {
                self.rest = rest.trim_start();
                true
            }
            None => false,
        }
    }

    fn sum(&mut self) -> Option<f64> {
        self.deep += 1;
        if self.deep > DEEPEST {
            return None;
        }
        let mut out = if self.take("-") {
            -self.product()?
        } else {
            self.product()?
        };
        loop {
            if self.take("+") {
                out += self.product()?;
            } else if self.take("-") {
                out -= self.product()?;
            } else {
                self.deep -= 1;
                return Some(out);
            }
        }
    }

    fn product(&mut self) -> Option<f64> {
        let mut out = self.power()?;
        loop {
            if self.take("*") {
                out *= self.power()?;
            } else if self.take("/") {
                out /= self.power()?;
            } else {
                return Some(out);
            }
        }
    }

    fn power(&mut self) -> Option<f64> {
        let one = self.one()?;
        Some(if self.take("^2") { one * one } else { one })
    }

    fn one(&mut self) -> Option<f64> {
        for (name, of) in [
            ("sqrt(", f64::sqrt as fn(f64) -> f64),
            ("cos(", |a| a.to_radians().cos()),
            ("sin(", |a| a.to_radians().sin()),
            ("tan(", |a| a.to_radians().tan()),
            ("(", |a| a),
        ] {
            if self.take(name) {
                let inner = self.sum()?;
                return self.take(")").then(|| of(inner));
            }
        }
        if self.take("{") {
            let (number, _) = self.rest.split_once('}')?;
            let size = self.sizes.get(number.parse::<usize>().ok()?).copied()?;
            self.rest = self.rest[number.len() + 1..].trim_start();
            return Some(size);
        }
        let end = self
            .rest
            .find(|c: char| !c.is_ascii_digit() && c != '.')
            .unwrap_or(self.rest.len());
        let value = self.rest[..end].parse().ok()?;
        self.rest = self.rest[end..].trim_start();
        // mm and degrees are what SolidCraft counts in. `0 mm^2` is a zero, whatever its unit.
        let _ = self.take("mm") || self.take("deg");
        Some(value)
    }
}

#[cfg(test)]
mod tests {
    use super::Formula;
    use pdf2sc_plugin::build::num::Num;

    #[test]
    fn a_formula_comes_to_what_the_plan_counted() {
        let sizes = [120.0, 15.0, 9.0, 30.0];
        let size = |i: usize| Num::size(i, sizes[i]);
        let (a, b, d) = (size(0), size(1), size(2).times(0.5));
        let root = Num::root(&[(-1.0, &d), (1.0, &a), (-1.0, &a.sub(&b))]);
        for n in [
            a.sub(&b).add(&d),
            b.times(-1.0),
            a.add(&Num::plain(1.5)),
            a.sub(&root),
            a.mul(&b).div(&root),
            root.times(-2.5),
            a.by("* cos({3})", 30.0_f64.to_radians().cos()),
            Num::zero(),
        ] {
            let is = Formula::new(&n.text(), &sizes).expect("a formula").value;
            assert!((is - n.value).abs() < 1e-9, "{}: {is}", n.text());
        }
    }

    #[test]
    fn what_is_no_formula_gives_nothing() {
        for text in ["", "{7}", "1 +", "(1", "1 / 0", "sqrt(0 - 1)", "2 x", "}"] {
            assert_eq!(Formula::new(text, &[1.0]), None, "{text}");
        }
        assert_eq!(Formula::new(&"(".repeat(100_000), &[]), None);
    }
}
