//! The small steps of a pattern, made from its parts.
//! Provenance: original code; the way is the textbook one of Thompson.

use super::notation::{Node, Set};

pub enum Step {
    Letter(char),
    One(Set),
    Start,
    End,
    /// Between a letter and none, or not there.
    Edge(bool),
    /// The first one is tried first.
    Split(usize, usize),
    Jump(usize),
    Save(usize),
    Look(usize),
    Done,
}

/// What has to stand, or must not stand, before or behind a place.
pub struct Look {
    pub ahead: bool,
    pub not: bool,
    pub steps: Vec<Step>,
    /// The most letters that it covers.
    pub long: usize,
}

/// Turns the parts of a pattern into steps.
#[derive(Default)]
pub struct Maker {
    pub steps: Vec<Step>,
    pub looks: Vec<Look>,
}

impl Maker {
    pub fn put(&mut self, step: Step) -> usize {
        self.steps.push(step);
        self.steps.len() - 1
    }

    fn maybe(&mut self, node: &Node, greedy: bool, again: bool) {
        let split = self.put(Step::Done);
        self.make(node);
        if again {
            self.put(Step::Jump(split));
        }
        let end = self.steps.len();
        self.steps[split] = if greedy {
            Step::Split(split + 1, end)
        } else {
            Step::Split(end, split + 1)
        };
    }

    fn either(&mut self, all: &[Node]) {
        let mut ends = Vec::new();
        for (i, one) in all.iter().enumerate() {
            if i + 1 == all.len() {
                self.make(one);
                break;
            }
            let split = self.put(Step::Done);
            self.make(one);
            ends.push(self.put(Step::Done));
            self.steps[split] = Step::Split(split + 1, self.steps.len());
        }
        let end = self.steps.len();
        for i in ends {
            self.steps[i] = Step::Jump(end);
        }
    }

    pub fn make(&mut self, node: &Node) {
        match node {
            Node::Letter(c) => _ = self.put(Step::Letter(*c)),
            Node::One(set) => _ = self.put(Step::One(set.clone())),
            Node::Start => _ = self.put(Step::Start),
            Node::End => _ = self.put(Step::End),
            Node::Edge(is) => _ = self.put(Step::Edge(*is)),
            Node::Row(all) => all.iter().for_each(|n| self.make(n)),
            Node::Either(all) => self.either(all),
            Node::Group(inner, number) => {
                self.put(Step::Save(2 * number));
                self.make(inner);
                self.put(Step::Save(2 * number + 1));
            }
            Node::Repeat {
                node,
                least,
                most,
                greedy,
            } => {
                (0..*least).for_each(|_| self.make(node));
                match most {
                    None => self.maybe(node, *greedy, true),
                    Some(most) => (*least..*most).for_each(|_| self.maybe(node, *greedy, false)),
                }
            }
            Node::Look { ahead, not, node } => {
                let outer = std::mem::take(&mut self.steps);
                self.make(node);
                self.put(Step::Done);
                let steps = std::mem::replace(&mut self.steps, outer);
                self.looks.push(Look {
                    ahead: *ahead,
                    not: *not,
                    steps,
                    long: node.longest(),
                });
                self.put(Step::Look(self.looks.len() - 1));
            }
        }
    }
}
