//! Goes through the letters of a text piece by piece: a number, a unit, a tolerance, a count. Each piece is taken as a whole or
//! not at all, so that no number is cut into another one.
//! Provenance: the patterns of `web/page/read-words.js`, of this repository, written as small steps, so that no package for
//! patterns is needed.

#[derive(Clone, Debug)]
pub struct Scan {
    chars: Vec<char>,
    pub at: usize,
}

pub const COUNTED: [&str; 6] = ["HOLES", "HOLE", "PLACES", "PLACE", "PLCS", "PLC"];

impl Scan {
    pub fn new(text: &str) -> Self {
        Self {
            chars: text.chars().collect(),
            at: 0,
        }
    }

    pub fn at_end(&self) -> bool {
        self.at >= self.chars.len()
    }

    pub fn peek(&self) -> Option<char> {
        self.chars.get(self.at).copied()
    }

    pub fn before(&self) -> Option<char> {
        self.at.checked_sub(1).map(|i| self.chars[i])
    }

    pub fn since(&self, from: usize) -> String {
        self.chars[from..self.at].iter().collect()
    }

    pub fn rest(&self) -> String {
        self.chars[self.at..].iter().collect()
    }

    /// One of these letters.
    pub fn any(&mut self, of: &str) -> Option<char> {
        let c = self.peek().filter(|c| of.contains(*c))?;
        self.at += 1;
        Some(c)
    }

    /// At most one blank.
    pub fn space(&mut self) {
        let _ = self.any(" ");
    }

    pub fn word(&mut self, word: &str) -> bool {
        let long = word.chars().count();
        let here = self.chars.get(self.at..self.at + long);
        let is = here.is_some_and(|h| h.iter().copied().eq(word.chars()));
        if is {
            self.at += long;
        }
        is
    }

    /// One of these words, the longest first, with no letter behind it. A point behind it goes along.
    pub fn any_word(&mut self, words: &[&'static str]) -> Option<&'static str> {
        let from = self.at;
        for word in words {
            if self.word(word) {
                let _ = self.any(".");
                if !self.peek().is_some_and(|c| c.is_ascii_uppercase()) {
                    return Some(word);
                }
            }
            self.at = from;
        }
        None
    }

    /// Runs a step, and goes back when it finds nothing.
    pub fn maybe<T>(&mut self, step: impl FnOnce(&mut Self) -> Option<T>) -> Option<T> {
        let from = self.at;
        let out = step(self);
        if out.is_none() {
            self.at = from;
        }
        out
    }

    pub fn digits(&mut self) -> Option<String> {
        let from = self.at;
        while self.peek().is_some_and(|c| c.is_ascii_digit()) {
            self.at += 1;
        }
        (self.at > from).then(|| self.since(from))
    }

    /// 40, 1.375, .375, 12,5
    pub fn plain_number(&mut self) -> Option<String> {
        let from = self.at;
        let whole = self.digits();
        let part = self.maybe(|s| {
            s.any(".,")?;
            s.digits()
        });
        (whole.is_some() || part.is_some()).then(|| self.since(from))
    }

    fn fraction(&mut self) -> Option<String> {
        self.maybe(|s| {
            let top = s.digits()?;
            s.space();
            s.any("/\u{2044}")?;
            s.space();
            Some(format!("{top}/{}", s.digits()?))
        })
    }

    /// Also 3 7/16 and 3-7/16, as `3 7/16`; 40. and 1.234.567 as they stand.
    pub fn number(&mut self) -> Option<String> {
        let mixed = self.maybe(|s| {
            let whole = s.digits()?;
            s.any(" -")?;
            Some(format!("{whole} {}", s.fraction()?))
        });
        if let Some(n) = mixed.or_else(|| self.fraction()) {
            return Some(n);
        }
        let from = self.at;
        let n = self.plain_number()?;
        let more = self.maybe(|s| {
            s.any(".,")?;
            if n.contains(['.', ',']) {
                s.digits()
            } else {
                Some(String::new())
            }
        });
        Some(if more.is_some() { self.since(from) } else { n })
    }

    /// The unit at a number: `true` for millimeters.
    pub fn unit(&mut self) -> Option<bool> {
        self.maybe(|s| {
            s.space();
            if s.any("\"").is_some() {
                return Some(false);
            }
            let word = s.any_word(&["MM", "INCH", "IN"])?;
            Some(word == "MM")
        })
    }

    pub fn degree(&mut self) -> bool {
        self.maybe(|s| {
            s.space();
            (s.any("°").is_some() || s.any_word(&["DEG"]).is_some()).then_some(())
        })
        .is_some()
    }

    fn signed(&mut self) -> Option<()> {
        self.any("+-")?;
        self.space();
        self.number().map(|_| ())
    }

    fn zero(&mut self) -> Option<()> {
        self.maybe(|s| {
            let n = s.plain_number()?;
            (n.starts_with('0') && n.chars().all(|c| matches!(c, '0' | '.' | ','))).then_some(())
        })
    }

    /// ±0.1, +0.1 -0.05, +0.021 0 or 0 -0.02. With `one` also a single limit, which has a point: 1.21-.02.
    pub fn tolerance(&mut self, one: bool) -> bool {
        let both = self.maybe(|s| {
            if s.any("±").is_some() {
                s.space();
                return s.number().map(|_| ());
            }
            let first = s.maybe(Self::signed).is_some();
            if !first {
                s.zero()?;
            }
            s.space();
            let slash = s.any("/").is_some();
            s.space();
            if s.maybe(Self::signed).is_some() {
                return Some(());
            }
            (first && (slash || s.before() == Some(' '))).then(|| s.zero())?
        });
        both.is_some()
            || (one
                && self
                    .maybe(|s| {
                        s.any("+-")?;
                        s.space();
                        let n = s.plain_number()?;
                        let ends = !s.peek().is_some_and(|c| ".,/\u{2044}".contains(c));
                        (n.contains(['.', ',']) && ends).then_some(())
                    })
                    .is_some())
    }

    /// 4X or 4 HOLES before a size: the number, and whether an X says it.
    pub fn times_before(&mut self) -> Option<(u32, bool)> {
        self.maybe(|s| {
            let n = s.short()?;
            s.space();
            if s.any("X×").is_some() {
                s.space();
                let next = s.peek()?;
                return (next.is_ascii_digit() || "Ø.RS□(".contains(next)).then_some((n, true));
            }
            s.any_word(&COUNTED)?;
            s.any(" ").map(|_| (n, false))
        })
    }

    /// 4X, (4X) or 4 PLACES behind a size.
    pub fn times_behind(&mut self) -> Option<u32> {
        self.maybe(|s| {
            s.space();
            let _ = s.any("(");
            if s.before().is_some_and(|c| c.is_ascii_digit() || c == '.') {
                return None;
            }
            let n = s.short()?;
            s.space();
            if s.any("X×").is_none() {
                s.any_word(&COUNTED)?;
            }
            let _ = s.any(")");
            Some(n)
        })
    }

    /// A number of at most three digits.
    pub fn short(&mut self) -> Option<u32> {
        self.maybe(|s| {
            let n = s.digits()?;
            (n.len() <= 3).then(|| n.parse().ok())?
        })
    }

    /// One of the words that stand behind a size: THRU, TYP, H7.
    pub fn behind(&mut self) -> Option<String> {
        self.maybe(|s| {
            s.space();
            let _ = s.any(",");
            s.space();
            let from = s.at;
            if s.word("B.C") {
                let _ = s.any(".");
                return Some(s.since(from));
            }
            let words = [
                "THRU ALL",
                "THRU",
                "DIA",
                "RAD",
                "REF",
                "TYP",
                "MAX",
                "MIN",
                "BSC",
                "BASIC",
                "BC",
                "EQUALLY SPACED",
                "EQ SP",
                "EQ. SP",
                "EQSP",
                "R",
            ];
            let counted = s
                .any_word(&words)
                .or_else(|| s.any_word(&COUNTED))
                .is_some();
            (counted || s.fit().is_some()).then(|| s.since(from))
        })
    }

    /// H7, g6, js10: letters and digits of a fit.
    fn fit(&mut self) -> Option<()> {
        self.maybe(|s| {
            let mut letters = 0;
            while s
                .peek()
                .is_some_and(|c| c.is_ascii_uppercase() && !"IO".contains(c))
            {
                s.at += 1;
                letters += 1;
            }
            let digits = s.digits()?.len();
            let ends = !s.peek().is_some_and(|c| c.is_ascii_uppercase());
            ((1..=2).contains(&letters) && digits <= 2 && ends).then_some(())
        })
    }
}
