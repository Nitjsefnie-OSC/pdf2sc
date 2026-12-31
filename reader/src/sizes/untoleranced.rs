//! UNTOLERANCED DIMENSIONS ARE BASIC: a note that makes each plain size an exact one, so that no general tolerance holds for any of
//! them, also not the one of the title block (#430). Only its usual forms are known. Another sentence that calls sizes without a
//! box basic is asked, and one about the sizes in boxes says nothing here.
//! Provenance: original code; the rule is number 83 of docs/standards/RULES.md, with its source.

use super::Size;
use super::areas::Why;
use super::doubt::{Doubt, Word};
use super::gather::{is_whole, short};
use super::general::{ASKED, General, Open, Question};
use super::letters::tidy;
use super::pattern::patterns;
use super::rows::Changes;
use super::run::Run;
use super::statement::LONG;
use super::understood::is_understood;

const OTHERWISE: &str = "UNLESS OTHERWISE (?:SPECIFIED|NOTED|STATED|SHOWN|INDICATED)";
const PLAIN: &str = "(?:UN-?TOLERANCED|NON-?TOLERANCED)";
const SIZES: &str = "(?:DIMENSIONS?|DIMS?|SIZES?)";
const YEAR: &str = r"(?:19|20)\d\d";

patterns! {
    BASIC = any_case(r"(?<![A-Z])(?:BASIC|BSC)(?![A-Z])");
    /// The whole sentence, and nothing else in it.
    KNOWN = any_case(r"^(?:{OTHERWISE}[,:]? )?(?:ALL )?{PLAIN} {SIZES}(?: ON THIS (?:DRAWING|SHEET))? (?:(?:ARE|IS|TO BE|ARE TO BE|SHALL BE) )?(?:BASIC|BSC)(?: {SIZES})?(?:,? {OTHERWISE})?(?: (?:PER|IAW) (?:ASME|ANSI) ?Y ?14\.5(?:\.\d)?M?(?: ?- ?{YEAR})?)?$");
    /// Another one that calls sizes basic, and not only those that are marked.
    CALLS = any_case(r"(?:{PLAIN}|WITHOUT (?:AN? |ANY )?(?:[A-Z]+ )?TOL|(?:^|(?<![A-Z])ALL (?:OTHER )?){SIZES}(?![A-Z])).*(?<![A-Z])(?:BASIC|BSC)(?![A-Z])");
    /// It speaks of the sizes in boxes or with BSC, of those that the sheet does not show, or takes the basic ones out.
    MARKED = any_case(r"(?<![A-Z])(?:BOX(?:ES|ED)?|FRAMED?|RECTANGLES?|ENCLOSED|MARKED|LABELL?ED|IDENTIFIED|DESIGNATED|NOT SHOWN|(?:EXCEPT|EXCLUDING|OTHER THAN|APPLY TO) BASIC)(?![A-Z])");
    OF_PLAIN = any_case(r"{PLAIN}|WITHOUT (?:AN? |ANY )?(?:[A-Z]+ )?TOL");
    NUMBERED = new(r"^\d{{1,2}}[.)] ");
    NUMBER = new(r"^\d{{1,2}}[.)]?$");
    /// A point inside of a sentence.
    SHORTENED = any_case(r"(?<![A-Z])(DIMS?|BSC|TOLS?)\.");
    SENTENCE = new(r"[.;] +");
    /// A line that goes on, and can say that only some sizes are meant.
    GOES_ON = any_case(r"^\(?(?:ON|FOR|OF|AT|TO|FROM|ONLY|BETWEEN|EXCEPT|EXCLUDING|BUT|AND|OR|WHEN|WHERE|IF|IN|WITH|WITHIN|RELATIVE|UNLESS|THAT|WHICH|APPLIES)(?![A-Z])");
    /// A line above that can say so too.
    BEGINS = any_case(r"^(?:FOR|ON|IN|AT|EXCEPT|WHEN|WHERE|IF|VIEW|SECTION|DETAIL|ITEM)(?![A-Z])");
    COMMA = new(r",$");
    COLON = new(r":$");
    /// It has limits of its own: H7, MAX.
    LIMITED = any_case(r"(?<![A-Z\d])(?:[A-Z]{{1,2}}(?:[4-9]|1[0-6])(?![\w.])|(?:MAX|MIN)(?![A-Z]))");
}

/// Sentences that are looked at, and lines of a note on each side of the one with the word.
const MOST: usize = 20;
const LINES: usize = 3;
/// How far two lines of one note are apart, in heights of their letters, and how much larger the letters of one can be.
const NEXT: f64 = 2.6;
const ALIKE: f64 = 1.3;

/// What such a note says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Says {
    Basic,
    Open(Open),
}

/// Such a note, with its texts by their number on the page.
#[derive(Clone, Debug)]
pub struct Note {
    says: Says,
    text: String,
    pub from: Vec<usize>,
}

/// The sentences of a text, without the number of the note and without the point behind them.
fn sentences(text: &str) -> Vec<String> {
    let text = SHORTENED.replaced(&NUMBERED.without(&tidy(text)), |m| {
        m.group(1).unwrap_or_default()
    });
    let text = SENTENCE.replaced(&text, |_| "\n".into());
    let all = text.lines().map(|s| s.trim_end_matches(['.', ' ']));
    all.filter(|s| !s.is_empty()).map(String::from).collect()
}

struct Lines<'a> {
    runs: &'a [Run],
}

impl Lines<'_> {
    fn text(&self, i: usize) -> String {
        tidy(&self.runs[i].text)
    }

    /// Does a note begin here? Its number can be a text of its own.
    fn is_first(&self, i: usize) -> bool {
        let r = &self.runs[i];
        let is_number = |o: &Run| {
            let gap = r.x0 - o.x1;
            (o.y - r.y).abs() < 0.5 * r.size
                && gap > -0.2 * r.size
                && gap < 5.0 * r.size
                && o.same_way(r)
                && NUMBER.is(o.text.trim())
        };
        NUMBERED.is(&self.text(i)) || self.runs.iter().any(is_number)
    }

    fn ends(&self, i: usize) -> bool {
        self.text(i).ends_with('.')
    }

    fn next(&self, i: usize, up: bool) -> Option<usize> {
        let r = &self.runs[i];
        let gap = |k: &usize| {
            let down = r.y - self.runs[*k].y;
            if up { -down } else { down }
        };
        let is_next = |k: &usize| {
            let o = &self.runs[*k];
            let times = o.size / r.size;
            gap(k) > 0.7 * r.size
                && gap(k) < NEXT * r.size
                && o.x0 < r.x1
                && o.x1 > r.x0
                && times.max(1.0 / times) < ALIKE
                && o.same_way(r)
        };
        let all = (0..self.runs.len()).filter(is_next);
        all.min_by(|a, b| gap(a).total_cmp(&gap(b)))
    }

    /// The lines of the note around this one, from its number to its point, and which of them this one is.
    fn around(&self, i: usize) -> (Vec<usize>, usize) {
        let mut all = vec![i];
        while all.len() <= LINES && !self.is_first(all[0]) {
            match self.next(all[0], true).filter(|k| !self.ends(*k)) {
                Some(k) => all.insert(0, k),
                None => break,
            }
        }
        let at = all.len() - 1;
        for _ in 0..LINES {
            let last = all[all.len() - 1];
            match self.next(last, false).filter(|k| !self.is_first(*k)) {
                Some(k) if !self.ends(last) => all.push(k),
                _ => break,
            }
        }
        (all, at)
    }

    fn joined(&self, lines: &[usize]) -> String {
        let all: Vec<String> = lines.iter().map(|i| self.text(*i)).collect();
        all.join(" ").chars().take(LONG).collect()
    }

    /// What the note around this line says about the plain sizes. None: nothing.
    fn note(&self, i: usize) -> Option<Note> {
        let (all, at) = self.around(i);
        let parts = (0..=at).flat_map(|a| (at..all.len()).map(move |b| (a, b)));
        let mut parts: Vec<(usize, usize)> = parts.collect();
        parts.sort_by_key(|(a, b)| b - a);
        let note = |says, (a, b): (usize, usize)| Note {
            says,
            text: self.joined(&all[a..=b]),
            from: all[a..=b].to_vec(),
        };
        let behind = |b: usize| all.get(b + 1).map(|k| self.text(*k));
        // The longest one first: the next line can have the rest of the sentence.
        for (a, b) in parts.iter().rev().copied() {
            let said = sentences(&self.joined(&all[a..=b]));
            let Some(n) = said.iter().position(|s| KNOWN.is(s)) else {
                continue;
            };
            let after = said.get(n + 1).cloned().or_else(|| behind(b));
            let goes_on = after.is_some_and(|t| GOES_ON.is(&t));
            let over = (n == 0 && a > 0).then(|| self.text(all[a - 1]));
            let is_of_some =
                |t: String| BEGINS.is(&t) || COMMA.is(&t) || (COLON.is(&t) && !is_understood(&t));
            let says = match goes_on || over.is_some_and(is_of_some) {
                true => Says::Open(Open::Limited),
                false => Says::Basic,
            };
            return Some(note(says, (a, b)));
        }
        let calls = |(a, b): &(usize, usize)| {
            let more = behind(*b).filter(|t| GOES_ON.is(t)).unwrap_or_default();
            let said = sentences(&self.joined(&all[*a..=*b]));
            let mut said = said.iter().filter(|s| CALLS.is(s));
            said.any(|s| !MARKED.is(&format!("{s} {more}")))
        };
        let found = parts.iter().copied().find(calls)?;
        Some(note(Says::Open(Open::Words), found))
    }
}

/// The notes of the sheet that call its plain sizes basic, as one. `others`: why a text is no size.
pub fn note_of(runs: &[Run], others: &[Option<Why>]) -> Option<Note> {
    let can = |i: &usize| {
        let not = [Why::Outside, Why::Frame, Why::Scale];
        others[*i].is_some_and(|w| !not.contains(&w))
            && runs[*i].size > 0.0
            && runs[*i].text.chars().count() < LONG
            && BASIC.is(&runs[*i].text)
    };
    let all: Vec<usize> = (0..runs.len()).filter(can).take(MOST).collect();
    if all.is_empty() {
        return None;
    }
    let (lines, changes) = (Lines { runs }, Changes::of(runs));
    let mut out: Option<Note> = None;
    for i in all {
        let Some(mut note) = lines.note(i) else {
            continue;
        };
        if changes.has(runs, i) {
            note.says = Says::Open(Open::Changes);
        }
        out = Some(match out {
            None => note,
            Some(mut first) => {
                first.from.extend(&note.from);
                // One that is not clear leaves all of it open.
                if first.says == Says::Basic && note.says != Says::Basic {
                    (first.says, first.text) = (note.says, note.text);
                }
                first
            }
        });
    }
    out
}

/// Does this doubt say that something about all sizes, or about some of them, is not understood? Then nobody knows whether the note
/// or that text counts. Two values, a unit or an empty row are only about the general tolerance, which holds for nothing now.
fn stays(q: &Question) -> bool {
    !matches!(q.why, Open::Two | Open::Unit | Open::Empty)
}

/// `g`: what the sheet says about its general tolerance without the note.
pub fn settled(mut g: General, note: Note) -> General {
    let ask = |text: &str, why| Question {
        text: short(text),
        why,
        says: None,
        from: match is_whole(text) {
            true => note.from.clone(),
            false => Vec::new(),
        },
    };
    let mut open: Vec<Question> = g.questions.iter().filter(|q| stays(q)).cloned().collect();
    let alone = g.alone.iter().map(|text| Question {
        text: text.clone(),
        why: Open::Alone,
        says: None,
        from: Vec::new(),
    });
    open.extend(alone);
    // UNTOLERANCED DIMENSIONS ±0.1 says the opposite of the note.
    let both = tidy(&g.text);
    if sentences(&both).iter().any(|s| OF_PLAIN.is(s)) {
        open.push(ask(&both, Open::Two));
    }
    let why = match note.says {
        Says::Open(why) => Some(why),
        Says::Basic if !open.is_empty() => Some(Open::Two),
        Says::Basic => None,
    };
    if let Some(why) = why {
        open.insert(0, ask(&note.text, why));
        open.truncate(ASKED);
        g.from.extend(open.iter().flat_map(|q| q.from.clone()));
        g.questions = open;
        return g;
    }
    if g.text.is_empty() {
        let all: Vec<&str> = g.questions.iter().map(|q| q.text.as_str()).collect();
        g.text = all.join("; ");
    }
    g.from.extend(&note.from);
    General {
        basic: Some(short(&note.text)),
        rules: Vec::new(),
        standard: None,
        in_part: false,
        questions: Vec::new(),
        ..g
    }
}

/// Is it a plain size, without limits of its own and not only for reference?
fn is_plain(s: &Size) -> bool {
    let has_limits = |d: &Doubt| {
        matches!(
            d,
            Doubt::Tolerance(_)
                | Doubt::MoreTolerances(_)
                | Doubt::OneLimit(_)
                | Doubt::TwoLimits(..)
                | Doubt::MaybeLimits(_)
                | Doubt::TwoSides(_)
                | Doubt::Fit(_)
                | Doubt::Word(Word::AtMost | Word::AtLeast)
        )
    };
    s.tolerance.is_none()
        && !s.reference
        && !s.doubts.iter().any(has_limits)
        && !s.words.iter().any(|w| LIMITED.is(w))
}

/// Each plain size is a basic one when the sheet says so. An angle is not when a text about angles was not understood.
pub fn call_basic(sizes: &mut super::Sizes) {
    let general = &sizes.general;
    if general.basic.is_none() {
        return;
    }
    let no_angles = !general.angles.is_empty();
    let plain = sizes.sizes.iter_mut().filter(|s| is_plain(s));
    for s in plain.filter(|s| !(no_angles && s.kind == super::Kind::Angle)) {
        s.basic = true;
    }
}

#[cfg(test)]
mod tests {
    use super::{CALLS, KNOWN, MARKED, sentences};

    fn is_known(text: &str) -> bool {
        sentences(text).iter().any(|s| KNOWN.is(s))
    }

    fn is_asked(text: &str) -> bool {
        let all = sentences(text);
        !is_known(text) && all.iter().any(|s| CALLS.is(s) && !MARKED.is(s))
    }

    #[test]
    fn the_usual_forms_are_known() {
        for text in [
            "UNTOLERANCED DIMENSIONS ARE BASIC",
            "3. ALL UNTOLERANCED DIMENSIONS ARE BASIC.",
            "Untoleranced dims. are basic",
            "UNTOLERANCED DIMENSIONS BASIC",
            "NON-TOLERANCED DIMENSIONS SHALL BE BASIC",
            "UNLESS OTHERWISE SPECIFIED, UNTOLERANCED DIMENSIONS ARE BASIC",
            "UNTOLERANCED DIMENSIONS ARE BASIC PER ASME Y14.5-2009.",
            "DIMENSIONS ARE IN MM. UNTOLERANCED DIMENSIONS ARE BASIC. BREAK EDGES.",
        ] {
            assert!(is_known(text), "{text}");
        }
    }

    #[test]
    fn another_sentence_about_plain_sizes_is_asked() {
        for text in [
            "SIZES WITHOUT A TOLERANCE ARE BASIC",
            "ALL DIMENSIONS BASIC UNLESS TOLERANCED",
            "ALL DIMENSIONS ARE BASIC",
            "UNTOLERANCED DIMENSIONS LOCATING HOLES ARE BASIC",
            "UNTOLERANCED DIMENSIONS ARE NOT BASIC",
            "UNTOLERANCED DIMENSIONS ARE BASIC EXCEPT HOLES",
        ] {
            assert!(is_asked(text), "{text}");
        }
    }

    #[test]
    fn a_sentence_about_marked_sizes_says_nothing_here() {
        for text in [
            "BASIC DIMENSIONS ARE IN BOXES",
            "DIMENSIONS IN BOXES ARE BASIC",
            "ALL DIMENSIONS MARKED BSC ARE BASIC",
            "TOLERANCES DO NOT APPLY TO BASIC DIMENSIONS",
            "UNTOLERANCED DIMENSIONS ±0.1",
            "BASIC DIMENSIONS PER CAD MODEL",
        ] {
            assert!(!is_known(text) && !is_asked(text), "{text}");
        }
    }
}
