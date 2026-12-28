//! Patterns for the texts of a drawing, in the notation that the page's rules have too, so that the two can be compared line by
//! line. Each step of a pattern is tried once at each letter, also over all places of one text; only what stands before or behind a
//! place is looked at anew there. All of it is counted (`budget.rs`), so no text can make a page slow.
//! Provenance: original code; the way is the textbook one of Thompson and Pike (a program of small steps, and a list of those
//! that were tried). The notation is a part of ECMA-262, "Patterns".

use super::budget::{is_spent, spend};
use super::notation::{Set, parse};
use super::steps::{Look, Maker, Step};
use super::tried::Tried;
use std::ops::RangeInclusive;
use std::sync::Arc;

const NONE: usize = usize::MAX;

pub struct Pattern {
    steps: Vec<Step>,
    looks: Vec<Look>,
    names: Arc<Vec<(String, usize)>>,
    groups: usize,
    fold: bool,
}

/// Where a pattern was found, in letters, with its groups.
#[derive(Clone, Debug)]
pub struct Found {
    text: Arc<[char]>,
    spots: Vec<usize>,
    names: Arc<Vec<(String, usize)>>,
}

impl Found {
    pub fn start(&self) -> usize {
        self.spots[0]
    }

    pub fn end(&self) -> usize {
        self.spots[1]
    }

    /// The whole of it.
    pub fn all(&self) -> String {
        self.text[self.start()..self.end()].iter().collect()
    }

    /// From where to where a group goes, when it is there.
    pub fn span(&self, group: usize) -> Option<(usize, usize)> {
        let at = |i: usize| self.spots.get(i).copied().filter(|s| *s != NONE);
        at(2 * group).zip(at(2 * group + 1))
    }

    pub fn group(&self, group: usize) -> Option<String> {
        let (from, to) = self.span(group)?;
        Some(self.text[from..to].iter().collect())
    }

    fn number(&self, name: &str) -> Option<usize> {
        self.names.iter().find(|n| n.0 == name).map(|n| n.1)
    }

    pub fn named(&self, name: &str) -> Option<String> {
        self.group(self.number(name)?)
    }

    pub fn span_of(&self, name: &str) -> Option<(usize, usize)> {
        self.span(self.number(name)?)
    }

    pub fn before(&self) -> String {
        self.text[..self.start()].iter().collect()
    }

    pub fn after(&self) -> String {
        self.text[self.end()..].iter().collect()
    }
}

enum Job {
    Try(usize, usize),
    Restore(usize, usize),
}

fn upper(c: char) -> char {
    let mut up = c.to_uppercase();
    match (up.next(), up.next()) {
        (Some(u), None) => u,
        _ => c,
    }
}

fn is_word(c: Option<&char>) -> bool {
    c.is_some_and(|c| c.is_ascii_alphanumeric() || *c == '_')
}

impl Pattern {
    fn made(source: &str, fold: bool) -> Self {
        let parsed = parse(source);
        let mut maker = Maker::default();
        maker.make(&parsed.node);
        maker.put(Step::Done);
        Self {
            steps: maker.steps,
            looks: maker.looks,
            names: Arc::new(parsed.names),
            groups: parsed.groups + 1,
            fold,
        }
    }

    pub fn new(source: &str) -> Self {
        Self::made(source, false)
    }

    /// Capital and small letters are the same.
    pub fn any_case(source: &str) -> Self {
        Self::made(source, true)
    }

    fn holds(&self, set: &Set, c: char) -> bool {
        set.has(c)
            || (self.fold && !set.not && {
                let mut low = c.to_lowercase();
                set.has(upper(c)) || low.next().is_some_and(|l| set.has(l))
            })
    }

    /// Where it ends when it begins at `from`. `end`: it has to end there.
    fn run(
        &self,
        steps: &[Step],
        text: &[char],
        from: usize,
        end: Option<usize>,
        tried: &mut Tried,
        spots: &mut [usize],
    ) -> Option<usize> {
        let mut jobs = vec![Job::Try(0, from)];
        let mut count = 1;
        while let Some(job) = jobs.pop() {
            let (mut step, mut at) = match job {
                Job::Try(step, at) => (step, at),
                Job::Restore(i, old) => {
                    spots[i] = old;
                    continue;
                }
            };
            while tried.is_new(step, at) {
                count += 1;
                let next = text.get(at);
                let goes = match &steps[step] {
                    Step::Letter(c) => {
                        let same = |d: &char| d == c || (self.fold && upper(*d) == upper(*c));
                        let is = next.is_some_and(same);
                        at += usize::from(is);
                        is
                    }
                    Step::One(set) => {
                        let is = next.is_some_and(|c| self.holds(set, *c));
                        at += usize::from(is);
                        is
                    }
                    Step::Start => at == 0,
                    Step::End => at == text.len(),
                    Step::Edge(is) => {
                        let before = at.checked_sub(1).and_then(|i| text.get(i));
                        (is_word(before) != is_word(next)) == *is
                    }
                    Step::Look(i) => self.looks(&self.looks[*i], text, at),
                    Step::Split(first, other) => {
                        jobs.push(Job::Try(*other, at));
                        step = *first;
                        continue;
                    }
                    Step::Jump(to) => {
                        step = *to;
                        continue;
                    }
                    Step::Save(i) => {
                        if let Some(spot) = spots.get_mut(*i) {
                            jobs.push(Job::Restore(*i, *spot));
                            *spot = at;
                        }
                        true
                    }
                    Step::Done if end.is_none_or(|e| e == at) => {
                        spend(count);
                        return Some(at);
                    }
                    Step::Done => false,
                };
                if !goes {
                    break;
                }
                step += 1;
            }
        }
        spend(count);
        None
    }

    fn looks(&self, look: &Look, text: &[char], at: usize) -> bool {
        let first = match look.ahead {
            true => at,
            false => at.saturating_sub(look.long),
        };
        let mut tried = Tried::new(look.steps.len(), first);
        let mut is = |from, end| {
            !is_spent()
                && self
                    .run(&look.steps, text, from, end, &mut tried, &mut [])
                    .is_some()
        };
        let found = if look.ahead {
            is(at, None)
        } else {
            (first..=at).rev().any(|from| is(from, Some(at)))
        };
        found != look.not
    }

    /// The first place that begins at one of these letters. Nothing more is found when the patterns took too many steps: then the
    /// page has no result.
    fn from(
        &self,
        text: &Arc<[char]>,
        starts: RangeInclusive<usize>,
        tried: &mut Tried,
    ) -> Option<Found> {
        for start in starts {
            if is_spent() {
                break;
            }
            let mut spots = vec![NONE; 2 * self.groups];
            if let Some(end) = self.run(&self.steps, text, start, None, tried, &mut spots) {
                (spots[0], spots[1]) = (start, end);
                let (text, names) = (text.clone(), self.names.clone());
                return Some(Found { text, spots, names });
            }
        }
        None
    }

    /// The first place where it is.
    pub fn find(&self, text: &str) -> Option<Found> {
        let text: Arc<[char]> = text.chars().collect();
        spend(text.len());
        self.from(&text, 0..=text.len(), &mut Tried::new(self.steps.len(), 0))
    }

    pub fn is(&self, text: &str) -> bool {
        self.find(text).is_some()
    }

    /// Does it begin at this letter?
    pub fn at(&self, text: &Arc<[char]>, at: usize) -> Option<Found> {
        self.from(text, at..=at, &mut Tried::new(self.steps.len(), at))
    }

    /// All places, one behind the other.
    pub fn all(&self, text: &str) -> Vec<Found> {
        let text: Arc<[char]> = text.chars().collect();
        spend(text.len());
        let mut tried = Tried::new(self.steps.len(), 0);
        let (mut out, mut at) = (Vec::new(), 0);
        while at <= text.len() {
            let Some(found) = self.from(&text, at..=text.len(), &mut tried) else {
                break;
            };
            tried.forget(found.end());
            at = found.end() + usize::from(found.end() == found.start());
            out.push(found);
        }
        out
    }

    /// The text with something else in each of these places.
    pub fn replaced(&self, text: &str, with: impl Fn(&Found) -> String) -> String {
        let chars: Vec<char> = text.chars().collect();
        let (mut out, mut at) = (String::new(), 0);
        for found in self.all(text) {
            out.extend(&chars[at..found.start()]);
            out += &with(&found);
            at = found.end();
        }
        out.extend(&chars[at..]);
        out
    }

    /// The text without these places.
    pub fn without(&self, text: &str) -> String {
        self.replaced(text, |_| String::new())
    }
}

/// A pattern that is made when it is needed first.
macro_rules! patterns {
    ($($(#[$note:meta])* $name:ident = $make:ident($($source:tt)*);)*) => {
        $($(#[$note])* pub static $name: std::sync::LazyLock<$crate::sizes::pattern::Pattern> =
            std::sync::LazyLock::new(|| $crate::sizes::pattern::Pattern::$make(&format!($($source)*)));)*
    };
}
pub(crate) use patterns;

#[cfg(test)]
mod tests {
    use super::{Found, Pattern};

    fn found(pattern: &str, text: &str) -> Option<String> {
        Pattern::new(pattern).find(text).map(|f| f.all())
    }

    #[test]
    fn it_finds_what_a_pattern_of_the_page_finds() {
        let cases = [
            ("a|ab", "ab", Some("a")),
            ("^(?:a|ab)$", "ab", Some("ab")),
            ("a*?b", "aab", Some("aab")),
            (r"\d{1,3}(?![\d])", "12345", Some("345")),
            (
                r"(?<![\d.,])0(?:[.,]0*)?(?![\d.,])",
                "10 0.0 5",
                Some("0.0"),
            ),
            (r"\bTAP\b", "TAPPED TAP", Some("TAP")),
            (r"[^\p{L}\s]+", "ab #+ c", Some("#+")),
            (r"[A-Z]{2}", "aBcDE", Some("DE")),
            ("x{0,2}$", "xxx", Some("xx")),
            (r"(?<=\d ?)M", "5 M", Some("M")),
            ("(?:a?)*b", "aaac", None),
            (r"(?<!a)a(?!a)", "aa a", Some("a")),
        ];
        for (pattern, text, want) in cases {
            assert_eq!(found(pattern, text).as_deref(), want, "{pattern} in {text}");
        }
    }

    #[test]
    fn groups_have_names_and_places() {
        let p = Pattern::any_case(r"^(?<n>\d+) ?(x)? ?(?<of>[a-c]+)?");
        let f = p.find("12 X CAB").unwrap();
        assert_eq!(f.named("n").as_deref(), Some("12"));
        assert_eq!(f.group(2).as_deref(), Some("X"));
        assert_eq!((f.span_of("of"), f.after()), (Some((5, 8)), String::new()));
        assert!(p.find("7").unwrap().named("of").is_none());
        assert_eq!(Pattern::new(r"\d").all("a1b22").len(), 3);
        // What one place tried behind its end is there for the next one.
        let all = Pattern::new("ab|a|b*c").all("aababbc");
        let all: Vec<String> = all.iter().map(Found::all).collect();
        assert_eq!(all, ["a", "ab", "ab", "bc"]);
        assert_eq!(
            Pattern::new(r" {2,}").replaced("a  b", |_| " ".into()),
            "a b"
        );
    }

    /// A pattern that takes other matchers more steps than there are atoms.
    #[test]
    fn no_text_makes_it_slow() {
        let text = "a".repeat(20_000);
        assert!(!Pattern::new("^(?:a*)*b").is(&text));
        // It looks before and behind each letter, and finds each.
        assert_eq!(Pattern::new("(?<!b)a(?!b)").all(&text).len(), 20_000);
    }
}
