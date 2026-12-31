//! A note at a hole with each size in two units: Ø.35[9] ↧.47[12], ⌴Ø14 (.551) ↧6 (.236), CSK Ø.71[18] X 90° (#418). Of each two
//! numbers the one in the unit of the sheet is read, and the other one is told beside it. Which unit that is, is not decided here.
//! Provenance: original code; the rule for a size alone is in twice.rs.

use super::Unit;
use super::doubt::Doubt;
use super::measure::{NUMBER, SIGN, UNIT, ZERO, limits_form, unit_of};
use super::pattern::{Found, patterns};
use super::reading::{Reading, Sort};
use super::run::Run;
use super::twice::{Same, may_count, said, same};

/// A number with its unit and its limits.
fn part(name: &str) -> String {
    let limits = limits_form();
    format!(r"(?<{name}>{NUMBER})(?: ?(?<{name}u>{UNIT})(?![A-Z]))?(?: ?(?<{name}t>{limits}))?")
}

patterns! {
    /// Not the 20 of 1/4-20, and no digit of a longer number.
    PAIR = any_case(r"(?<![\d.,/⁄'±+-] ?){} ?(?<open>[\[(]) ?{SIGN}? ?{} ?[\])]", part("a"), part("b"));
    /// What says that more than one number belongs to the text: a depth, a counterbore, a countersink, an angle, a chamfer, (4 PLCS).
    NOTE = any_case(r"[↧⌴⌵°]|\( ?\d\d?\d? ?(?:[X×]|PLACES?|PLCS?|HOLES?|TIMES) ?\)|\b(?:DEEP|DEPTH|DP|TIEF|CSK|CHAM(?:FER)?|CHFR|SENKUNG)\b|BORE|SINK");
    /// Limits behind both numbers: nobody knows in which unit they are.
    LIMITS = new(r"^ ?(?:{}|[±+-] ?[\d.,]|{ZERO} ?[+-])", limits_form());
    /// A size without a second number: a depth, or a side behind an X. No count, no angle, and no pitch of M6X1.
    SINGLE = any_case(r"(?<!M ?[\d.,]+ ?)(?:[↧ØX×]|DEEP|DEPTH) ?(?<n>{NUMBER})(?![\d.,/]| ?(?:°|[X×]|PLACES?|PLCS?|HOLES?))|(?<m>{NUMBER}) ?(?:{UNIT} ?)?(?:DEEP|DEPTH|DP)\b");
}

/// Two numbers of the note that are one size.
struct Pair {
    /// The number that counts, as it stands in the text now.
    own: String,
    other: String,
    doubt: Option<Doubt>,
}

/// The note with one number for each size.
pub struct Settled {
    pub text: String,
    pairs: Vec<Pair>,
    /// These have no second one, and it is not clear in which unit they are.
    open: Vec<String>,
    /// That of the sheet, else that of the first number.
    unit: Unit,
    /// Does the sheet say it?
    is_said: bool,
}

/// Is a number without a second one written like the other numbers of the note, and not like those that count? The 14 of Ø14 ↧.24 [6]
/// on a sheet in inches, and the .24 of Ø14 [.55] ↧.24 on one in mm.
fn is_like_other(number: &str, pairs: &[Pair], unit: Unit) -> bool {
    if number.starts_with(['.', ',']) || number.contains(['/', '⁄']) {
        return unit == Unit::Mm;
    }
    let digits = |text: &str| {
        let number = text.split(' ').next().unwrap_or_default();
        number.rsplit_once(['.', ',']).map_or(0, |(_, d)| d.len())
    };
    let own = digits(number);
    let off = |text: &str| digits(text).abs_diff(own);
    pairs.iter().any(|p| off(&p.other) < off(&p.own))
}

/// The number called `n` with its unit and its limits.
fn whole(f: &Found, n: &str) -> String {
    let more = ["u", "t"].map(|m| f.named(&format!("{n}{m}")));
    let more = more.into_iter().flatten().map(|m| format!(" {m}"));
    f.named(n).unwrap_or_default() + &more.collect::<String>()
}

/// `own`, `other`: which of the two counts.
fn pair(f: &Found, two: &Same, own: &str, other: &str) -> Pair {
    let text = |n: &str| f.named(n).unwrap_or_default();
    let round = format!("({})", text("b"));
    let limits = [own, other].map(|n| f.named(&format!("{n}t")));
    let doubt = if !two.agrees {
        Some(Doubt::NotTheSame {
            own: text(own),
            other: text(other),
            apart: Some(two.apart),
        })
    } else if text("open") == "(" && may_count(&round) {
        Some(Doubt::MaybeCount(round))
    } else {
        let is_same = match &limits {
            [_, None] => true,
            [None, Some(_)] => false,
            [Some(mine), Some(its)] => two.same_limits(mine, its, own == "a"),
        };
        (!is_same).then(|| Doubt::OtherSays(whole(f, other)))
    };
    Pair {
        own: text(own),
        other: whole(f, other),
        doubt,
    }
}

/// None: the text is no such note, or not all of it is clear. Then it is read as before, which asks.
pub fn settle(text: &str, unit: Option<Unit>) -> Option<Settled> {
    if !text.contains(['[', '(']) {
        return None;
    }
    let all = PAIR.all(text);
    let is_note = all.len() > 1 || (all.len() == 1 && NOTE.is(text));
    if !is_note {
        return None;
    }
    let letters: Vec<char> = text.chars().collect();
    let (mut out, mut at) = (String::new(), 0);
    let (mut pairs, mut is_turned, mut set) = (Vec::new(), false, unit);
    for f in &all {
        let names = ["au", "bu"].map(|n| f.named(n).and_then(|u| unit_of(&u)));
        let two = same(&f.named("a")?, &f.named("b")?, names)?;
        // Round brackets say many things: they hold a second unit only when it is the same size.
        if !two.agrees && f.named("open")? == "(" {
            return None;
        }
        // Without a unit of the sheet all sizes of the note are in that of its first number.
        let is_first = *set.get_or_insert(two.first) == two.first;
        if !is_first && LIMITS.is(&f.after()) {
            return None;
        }
        is_turned |= !is_first;
        let (own, other) = if is_first { ("a", "b") } else { ("b", "a") };
        out.extend(&letters[at..f.start()]);
        out += &whole(f, own);
        at = f.end();
        // .24[6]DEEP
        if letters.get(at).is_some_and(|c| c.is_alphanumeric()) {
            out.push(' ');
        }
        pairs.push(pair(f, &two, own, other));
    }
    out.extend(&letters[at..]);
    // 9 [.354] [.36]: a third number.
    if PAIR.is(&out) {
        return None;
    }
    let own = set?;
    let rest = PAIR.replaced(text, |_| " ; ".into());
    let open = SINGLE.all(&rest).into_iter();
    let open = open.filter_map(|f| f.named("n").or_else(|| f.named("m")));
    let open = open.filter(|n| is_turned || is_like_other(n, &pairs, own));
    Some(Settled {
        text: out,
        open: open.collect(),
        pairs,
        unit: own,
        is_said: unit.is_some(),
    })
}

/// The same run with one number for each size. `whole`: its text with what stands behind it.
pub fn in_one_unit(r: &Run, whole: &str, unit: Option<Unit>) -> Option<(Run, Settled)> {
    if r.limits.is_some() || r.pair.is_some() || r.second.is_some() {
        return None;
    }
    let note = settle(whole, unit)?;
    let mut own = r.clone();
    (own.text, own.after) = (note.text.clone(), None);
    Some((own, note))
}

impl Settled {
    /// Says at each size what stood beside it.
    pub fn tell(self, reads: &mut [Reading]) {
        // The sizes come in the order of the text: each number is looked for behind the one before it.
        let (mut at, mut from) = (0, 0);
        for pair in self.pairs {
            let find = |i: usize, from: usize| {
                let rest = reads.get(i)?.text.get(from..)?;
                rest.find(&pair.own).map(|n| (i, from + n + pair.own.len()))
            };
            let ahead = (at..reads.len()).find_map(|i| find(i, if i == at { from } else { 0 }));
            let any = || (0..reads.len()).find_map(|i| find(i, 0));
            (at, from) = ahead.or_else(any).unwrap_or((0, 0));
            let Some(read) = reads.get_mut(at) else {
                return;
            };
            if matches!(pair.doubt, None | Some(Doubt::OtherSays(_))) {
                read.told.push(said(&pair.other));
            }
            // Two numbers that do not agree say no unit.
            let is_unit = self.is_said || !matches!(pair.doubt, Some(Doubt::NotTheSame { .. }));
            if let Some(doubt) = pair.doubt {
                read.doubt(doubt);
            }
            if is_unit && read.is_size() && read.sort != Sort::Angle && read.unit.is_none() {
                read.unit = Some(self.unit);
            }
        }
        for number in self.open {
            if let Some(read) = reads.iter_mut().find(|r| r.text.contains(&number)) {
                read.doubt(Doubt::DepthUnit);
            }
        }
    }
}

#[cfg(test)]
#[path = "note_units_tests.rs"]
mod tests;
