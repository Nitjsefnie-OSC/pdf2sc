//! Reads the notation of a pattern: letters, sets, groups, what is there several times, and what stands before or behind.
//! Provenance: original code; the notation is a part of ECMA-262, "Patterns". The patterns stand in this library, and none comes
//! from a drawing; a sign that is not known here stands for itself.

/// How often something without an end is counted, for the longest text that a part covers.
const MANY: usize = 1000;

#[derive(Clone, Copy, Debug)]
enum Kind {
    Range(char, char),
    /// A letter of any alphabet, or none.
    Letter(bool),
    Space(bool),
}

/// A set of letters: `[^\d,]`.
#[derive(Clone, Debug, Default)]
pub struct Set {
    pub not: bool,
    kinds: Vec<Kind>,
}

impl Set {
    pub fn has(&self, c: char) -> bool {
        let is = self.kinds.iter().any(|k| match k {
            Kind::Range(a, b) => (*a..=*b).contains(&c),
            Kind::Letter(is) => c.is_alphabetic() == *is,
            Kind::Space(is) => c.is_whitespace() == *is,
        });
        is != self.not
    }

    /// The set of a letter behind a `\`, such as `\d`.
    fn of(c: char) -> Option<Self> {
        let digits = vec![Kind::Range('0', '9')];
        let (not, kinds) = match c {
            'd' => (false, digits),
            'D' => (true, digits),
            's' => (false, vec![Kind::Space(true)]),
            'S' => (false, vec![Kind::Space(false)]),
            _ => return None,
        };
        Some(Self { not, kinds })
    }
}

#[derive(Clone, Debug)]
pub enum Node {
    Letter(char),
    One(Set),
    Start,
    End,
    Edge(bool),
    Row(Vec<Node>),
    Either(Vec<Node>),
    Group(Box<Node>, usize),
    Repeat {
        node: Box<Node>,
        least: usize,
        most: Option<usize>,
        greedy: bool,
    },
    Look {
        ahead: bool,
        not: bool,
        node: Box<Node>,
    },
}

impl Node {
    /// The most letters that it can cover.
    pub fn longest(&self) -> usize {
        match self {
            Self::Letter(_) | Self::One(_) => 1,
            Self::Start | Self::End | Self::Edge(_) | Self::Look { .. } => 0,
            Self::Row(all) => all.iter().map(Self::longest).sum(),
            Self::Either(all) => all.iter().map(Self::longest).max().unwrap_or(0),
            Self::Group(node, _) => node.longest(),
            Self::Repeat { node, most, .. } => node.longest() * most.unwrap_or(MANY),
        }
    }
}

pub struct Parsed {
    pub node: Node,
    pub names: Vec<(String, usize)>,
    pub groups: usize,
}

struct Reader {
    chars: Vec<char>,
    at: usize,
    names: Vec<(String, usize)>,
    groups: usize,
}

impl Reader {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.at).copied()
    }

    fn take(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.at += 1;
        Some(c)
    }

    fn word(&mut self, word: &str) -> bool {
        let long = word.chars().count();
        let here = self.chars.get(self.at..self.at + long);
        let is = here.is_some_and(|h| h.iter().copied().eq(word.chars()));
        self.at += if is { long } else { 0 };
        is
    }

    fn until(&mut self, end: char) -> String {
        let mut out = String::new();
        while let Some(c) = self.take().filter(|c| *c != end) {
            out.push(c);
        }
        out
    }

    /// `\p{L}` and `\P{L}`: any letter. `c`: what stands behind the `\`.
    fn letter(&mut self, c: char) -> Option<Kind> {
        (matches!(c, 'p' | 'P') && self.word("{L}")).then_some(Kind::Letter(c == 'p'))
    }

    fn set(&mut self) -> Set {
        let mut out = Set {
            not: self.word("^"),
            ..Set::default()
        };
        while let Some(c) = self.take().filter(|c| *c != ']') {
            let mut first = c;
            if c == '\\' {
                let Some(next) = self.take() else { break };
                if let Some(kind) = self.letter(next) {
                    out.kinds.push(kind);
                    continue;
                }
                if let Some(known) = Set::of(next).filter(|s| !s.not) {
                    out.kinds.extend(known.kinds);
                    continue;
                }
                first = next;
            }
            let range =
                self.peek() == Some('-') && self.chars.get(self.at + 1).is_some_and(|c| *c != ']');
            if range {
                self.at += 1;
                let last = self.take().unwrap_or(first);
                out.kinds.push(Kind::Range(first, last));
            } else {
                out.kinds.push(Kind::Range(first, first));
            }
        }
        out
    }

    fn group(&mut self) -> Node {
        let looks = [
            ("?=", true, false),
            ("?!", true, true),
            ("?<=", false, false),
            ("?<!", false, true),
        ];
        for (sign, ahead, not) in looks {
            if self.word(sign) {
                let node = Box::new(self.either());
                return Node::Look { ahead, not, node };
            }
        }
        if self.word("?:") {
            return self.either();
        }
        self.groups += 1;
        let number = self.groups;
        if self.word("?<") {
            let name = self.until('>');
            self.names.push((name, number));
        }
        Node::Group(Box::new(self.either()), number)
    }

    fn one(&mut self, c: char) -> Node {
        match c {
            '(' => self.group(),
            '[' => Node::One(self.set()),
            '^' => Node::Start,
            '$' => Node::End,
            '.' => Node::One(Set {
                not: true,
                kinds: vec![Kind::Range('\n', '\n'), Kind::Range('\r', '\r')],
            }),
            '\\' => match self.take() {
                Some('b') => Node::Edge(true),
                Some('B') => Node::Edge(false),
                Some(c) => match (self.letter(c), Set::of(c)) {
                    (Some(kind), _) => Node::One(Set {
                        not: false,
                        kinds: vec![kind],
                    }),
                    (None, Some(set)) => Node::One(set),
                    (None, None) => Node::Letter(c),
                },
                None => Node::Letter('\\'),
            },
            c => Node::Letter(c),
        }
    }

    /// `{2}`, `{2,}` or `{2,4}`.
    fn counts(&mut self) -> Option<(usize, Option<usize>)> {
        let from = self.at;
        if self.word("{") {
            let inner = self.until('}');
            let (least, most) = inner.split_once(',').unwrap_or((&inner, &inner));
            if let Ok(least) = least.parse() {
                return Some((least, most.parse().ok()));
            }
        }
        self.at = from;
        None
    }

    fn row(&mut self) -> Node {
        let mut out = Vec::new();
        while let Some(c) = self.peek().filter(|c| !matches!(c, '|' | ')')) {
            self.at += 1;
            let node = self.one(c);
            let times = if self.word("*") {
                Some((0, None))
            } else if self.word("+") {
                Some((1, None))
            } else if self.word("?") {
                Some((0, Some(1)))
            } else {
                self.counts()
            };
            out.push(match times {
                Some((least, most)) => Node::Repeat {
                    node: Box::new(node),
                    least,
                    most,
                    greedy: !self.word("?"),
                },
                None => node,
            });
        }
        Node::Row(out)
    }

    /// Up to the bracket that closes it, or to the end.
    fn either(&mut self) -> Node {
        let mut all = vec![self.row()];
        while self.word("|") {
            all.push(self.row());
        }
        let _ = self.word(")");
        match all.len() {
            1 => all.remove(0),
            _ => Node::Either(all),
        }
    }
}

pub fn parse(source: &str) -> Parsed {
    let mut reader = Reader {
        chars: source.chars().collect(),
        at: 0,
        names: Vec::new(),
        groups: 0,
    };
    Parsed {
        node: reader.either(),
        names: reader.names,
        groups: reader.groups,
    }
}
