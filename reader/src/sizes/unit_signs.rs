//! What speaks for mm or for inches on a sheet that does not name its unit: how its numbers and tolerances are written, its threads
//! and drills, a unit at a few of its sizes, and the scale at which its lines are drawn. One sign alone can mislead, and a wrong
//! unit makes a part 25.4 times too large or too small.
//! Provenance: original code; the signs are those of https://github.com/mkinney/pdf2sc/issues/187, and the rules are in
//! docs/decisions/187-unit-from-the-sheet.md.

use super::letters::{tidy, upper};
use super::pattern::{Pattern, patterns};
use super::reading::About;
use super::{Doubt, Kind, Sizes, State, Unit};
use crate::Page;

/// The true length for one on the paper, of 1:1, 1:2 and so on; the other way round for 2:1. No two of them are 25.4 times
/// apart, by far.
const USUAL: [f64; 11] = [
    1.0, 2.0, 4.0, 5.0, 8.0, 10.0, 16.0, 20.0, 50.0, 100.0, 200.0,
];
/// So near is the scale of a CAD drawing. 25 and 25.4 are three times as far apart.
const NEAR: f64 = 0.005;
/// Lengths that have to say the same scale, when no title block names it.
const LENGTHS: usize = 3;
/// Examples in a sentence.
const SHOWN: usize = 3;

patterns! {
    /// .250, 1.375 and 3/8.
    AS_INCH = new(r"^(?:\.\d+|\d+\.\d{{3,4}}|(?:\d+[ -])?\d+[/⁄](?:2|4|8|16|32|64))$");
    COMMA = new(r"^\d+,\d{{1,2}}$");
    /// 12 and 130. Inches are seldom so large and without a part.
    WHOLE = new(r"^\d{{2,}}$");
    SIGN = new(r"^(?:[SØR] ?)+");
    /// ±.005, +.010 and ±1/64. Of ±.5 nobody can tell, and ±.25° is an angle.
    INCH_LIMIT = new(r"(?:^|[ (/X])(?:± ?(?:\.\d{{2,5}}|1/(?:16|32|64|128))|[+-] ?\.\d{{2,5}})(?![\d°]| ?(?:°|DEG|MM))");
    MM_LIMIT = new(r"ISO ?(?:2768|13920)(?!\d)|± ?\d+,\d+(?! ?(?:°|DEG|IN))");
    INCH_THREAD = new(r"(?:^|[ X×])(?:#\d|\d+/\d+ ?- ?\d)|\bUN[CFS]?\b|\bUNEF\b|\bN[CF]\b");
    MM_THREAD = new(r"(?:^|[ X×])M\d");
    /// In the middle of a note only a thread with all of its name is one: 1/4-20 UNC and M6X1.
    INCH_IN_NOTE = new(r"(?:^|[ X×(])(?:#\d+|\d+/\d+|\d+) ?- ?\d+ ?(?:UN[CFS]?|UNEF|N[CF])\b");
    MM_IN_NOTE = new(r"(?:^|[ X×(])M\d+ ?[X×] ?\d");
    /// A drill with a number or a letter for its name.
    INCH_DRILL = new(r"(?:^|[ (])(?:(?:#|NO\.? ?)\d{{1,2}}|(?:LETTER|LTR\.?) [A-Z]) DRILL\b");
}

/// What speaks for one unit and what for the other, each as the end of a sentence.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UnitSigns {
    pub mm: Vec<String>,
    pub inch: Vec<String>,
    /// The scale of the title block and the lines fit each other in one unit only.
    pub by_title: bool,
}

/// All signs together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Says {
    /// Two signs or more, or the scale of the title block, and none against them.
    Likely(Unit),
    /// They say different things.
    Differ,
    TooFew,
}

/// `(".250", "1.375")`
fn shown(all: &[String]) -> String {
    let mut out: Vec<String> = Vec::new();
    for t in all.iter().map(|t| format!("\"{t}\"")) {
        if out.len() < SHOWN && !out.contains(&t) {
            out.push(t);
        }
    }
    format!("({})", out.join(", "))
}

impl UnitSigns {
    fn add(&mut self, unit: Unit, text: String) {
        match unit {
            Unit::Mm => self.mm.push(text),
            Unit::Inch => self.inch.push(text),
        }
    }

    pub fn says(&self) -> Says {
        match (self.mm.len(), self.inch.len()) {
            (1.., 1..) => Says::Differ,
            (n, 0) if n > 1 || (n == 1 && self.by_title) => Says::Likely(Unit::Mm),
            (0, n) if n > 1 || (n == 1 && self.by_title) => Says::Likely(Unit::Inch),
            _ => Says::TooFew,
        }
    }

    pub fn of(&self, unit: Unit) -> &[String] {
        match unit {
            Unit::Mm => &self.mm,
            Unit::Inch => &self.inch,
        }
    }

    /// 4.00 says nothing, so a quarter of the sizes is enough for inches; for mm more than half. Of both, four times as many
    /// as are written in the other way. A sheet that has both ways, and neither of them so often, speaks for both.
    fn numbers(&mut self, sizes: &Sizes) {
        let plain = sizes.sizes.iter().filter(|s| s.kind != Kind::Angle);
        let plain = plain.filter(|s| s.value.is_some());
        let texts: Vec<String> = plain.map(|s| SIGN.without(&tidy(&s.text))).collect();
        let like = |p: &Pattern| -> Vec<String> {
            let all = texts.iter().filter(|t| p.is(t));
            all.cloned().collect()
        };
        let (inch, comma, whole) = (like(&AS_INCH), like(&COMMA), like(&WHOLE));
        let mm = comma.len() + whole.len();
        let (as_inch, as_mm) = (
            inch.len() > 1 && 4 * inch.len() >= texts.len().max(16 * mm),
            mm > 2 && 2 * mm > texts.len() && mm >= 4 * inch.len(),
        );
        let both = !inch.is_empty() && mm > 0 && !as_inch && !as_mm;
        if as_inch || both {
            let text = format!("numbers are written as inches are {}", shown(&inch));
            self.add(Unit::Inch, text);
        }
        if as_mm || both {
            let all = [comma, whole].concat();
            let text = format!("numbers are written as mm are {}", shown(&all));
            self.add(Unit::Mm, text);
        }
    }

    /// `what`: the name of these texts. Each kind of sign counts once, however often it is there.
    fn texts(&mut self, unit: Unit, what: &str, all: &[String], is: &Pattern) {
        let found: Vec<String> = all.iter().filter(|t| is.is(t)).cloned().collect();
        if !found.is_empty() {
            self.add(unit, format!("{what} {}", shown(&found)));
        }
    }

    fn scale(&mut self, sizes: &Sizes) {
        let scale = &sizes.scale;
        if let (State::Unit, Some(unit)) = (scale.state, scale.unit) {
            self.by_title = true;
            let said = scale.said.as_deref().unwrap_or_default();
            self.add(
                unit,
                format!("only {unit} fits the scale {said} and the lengths of the lines"),
            );
            return;
        }
        // A sheet that was printed smaller has a scale that says nothing. The title block shows it, when it names one.
        let alone = scale.state == State::Lines && scale.unsure.is_empty();
        let Some(by) = scale
            .per_point
            .filter(|_| alone && scale.fit >= LENGTHS && 2 * scale.fit > scale.of)
        else {
            return;
        };
        let usual = |unit: Unit| {
            let to = by * 72.0 / if unit == Unit::Inch { 1.0 } else { 25.4 };
            let near = |a: f64, b: f64| (a / b - 1.0).abs() < NEAR;
            USUAL.iter().find_map(|n| match () {
                () if near(to, *n) => Some(format!("1:{n}")),
                () if near(1.0 / to, *n) => Some(format!("{n}:1")),
                () => None,
            })
        };
        match (usual(Unit::Mm), usual(Unit::Inch)) {
            (Some(at), None) => self.add(Unit::Mm, drawn_at(&at, Unit::Mm)),
            (None, Some(at)) => self.add(Unit::Inch, drawn_at(&at, Unit::Inch)),
            _ => {}
        }
    }
}

fn drawn_at(scale: &str, unit: Unit) -> String {
    format!("the lines are drawn at a usual scale only in {unit} ({scale})")
}

impl Page {
    /// Only for a drawing that names no unit itself.
    pub fn unit_signs(&self, sizes: &Sizes) -> UnitSigns {
        let mut out = UnitSigns::default();
        out.numbers(sizes);
        let texts = self.texts.iter().map(|t| upper(&tidy(&t.text)));
        let texts: Vec<String> = texts.collect();
        out.texts(Unit::Inch, "tolerances of inches", &texts, &INCH_LIMIT);
        out.texts(Unit::Mm, "tolerances of mm", &texts, &MM_LIMIT);
        // What can also be a range of numbers is no thread for sure.
        let threads = sizes.notes.iter().filter(|n| {
            n.about == About::Thread && !n.doubts.iter().any(|d| matches!(d, Doubt::Range(..)))
        });
        let threads: Vec<String> = threads.map(|n| upper(&tidy(&n.text))).collect();
        let tools = |own: &Pattern, in_note: &[&Pattern]| -> Vec<String> {
            let own = threads.iter().filter(|t| own.is(t));
            let more = texts.iter().filter(|t| in_note.iter().any(|p| p.is(t)));
            own.chain(more).cloned().collect()
        };
        let mm = tools(&MM_THREAD, &[&MM_IN_NOTE]);
        let inch = tools(&INCH_THREAD, &[&INCH_IN_NOTE, &INCH_DRILL]);
        for (unit, what, all) in [
            (Unit::Mm, "threads of mm", mm),
            (Unit::Inch, "threads or drills of inches", inch),
        ] {
            if !all.is_empty() {
                out.add(unit, format!("{what} {}", shown(&all)));
            }
        }
        let marks = [(sizes.marks.mm, Unit::Mm), (sizes.marks.inch, Unit::Inch)];
        for (n, unit) in marks.into_iter().filter(|m| m.0 > 0) {
            out.add(unit, format!("{unit} stands at a number ({n} times)"));
        }
        if let Some(unit) = sizes.general.unit {
            out.add(unit, format!("the general tolerance is in {unit}"));
        }
        out.scale(sizes);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::Pattern;
    use super::{
        INCH_DRILL, INCH_IN_NOTE, INCH_LIMIT, INCH_THREAD, MM_IN_NOTE, MM_LIMIT, MM_THREAD,
    };
    use super::{Says, Unit, UnitSigns};

    fn are(p: &Pattern, yes: &[&str], no: &[&str]) {
        for t in yes {
            assert!(p.is(t), "{t}");
        }
        for t in no {
            assert!(!p.is(t), "{t}");
        }
    }

    #[test]
    fn a_tolerance_can_tell_the_unit() {
        let yes = [".XXX ±.005", "±.01", "+.010", ".750 -.005", "± 1/64"];
        are(
            &INCH_LIMIT,
            &yes,
            &["±.5", "±.25°", "±0.005", "±.05 MM", "A-.250", "±.250 DEG"],
        );
        are(
            &MM_LIMIT,
            &["ISO 2768-MK", "±0,1"],
            &["ISO 27681", "±0.1", "±0,5°"],
        );
    }

    #[test]
    fn a_thread_or_a_drill_can_tell_the_unit() {
        let yes = ["1/4-20", "4X #10-32", "8-32 UNC", "1/2-13 NC"];
        are(&INCH_THREAD, &yes, &["M6", "M8X1.25", "G 1/2"]);
        are(&MM_THREAD, &["M6", "4X M8X1.25"], &["AM6", "1/4-20"]);
        let yes = ["THREADS 1/4-20 UNC", "TAP (#10-32 UNF)", "1-8 UNC"];
        are(
            &INCH_IN_NOTE,
            &yes,
            &["SHEET 1/4-20", "1-8", "DATE 1-20 UNKNOWN"],
        );
        are(
            &MM_IN_NOTE,
            &["TAP M6X1 THRU", "M8 X 1.25"],
            &["M6", "ROOM6X1"],
        );
        are(
            &INCH_DRILL,
            &["#7 DRILL", "NO. 7 DRILL THRU", "LETTER F DRILL"],
            &["2 DRILL", "7 DRILL", "CENTER DRILL #3"],
        );
    }

    #[test]
    fn one_sign_is_too_few_and_two_sides_are_none() {
        let signs = |mm: usize, inch: usize| UnitSigns {
            mm: vec!["x".into(); mm],
            inch: vec!["x".into(); inch],
            by_title: false,
        };
        assert_eq!(signs(0, 0).says(), Says::TooFew);
        assert_eq!(signs(1, 0).says(), Says::TooFew);
        assert_eq!(signs(0, 2).says(), Says::Likely(Unit::Inch));
        assert_eq!(signs(4, 1).says(), Says::Differ);
        let by_title = UnitSigns {
            by_title: true,
            ..signs(1, 0)
        };
        assert_eq!(by_title.says(), Says::Likely(Unit::Mm));
    }
}
