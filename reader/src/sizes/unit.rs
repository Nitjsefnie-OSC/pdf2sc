//! Which unit a drawing names: in words, at the sizes themselves, or by two units at one size.
//! Provenance: port of `web/page/read-unit.js`, of this repository. What does not agree is no answer.

use super::Unit;
use super::amounts::{
    can_carry_on, is_bought, is_cut_at_a_thing, is_of_amount, is_of_sheet, is_unit_due,
};
use super::join::Item;
use super::kinds::is_torn;
use super::letters::{tidy, upper};
use super::pattern::patterns;
use super::phrases::places;
use std::slice::from_ref;

const NAME: &str = r"(?:MM|MILLIMET(?:ER|RE)S?|INCH(?:ES)?|IN\.?)";
const FIRST: &str = r"(?:MM|MILLIMET(?:ER|RE)S?|INCH(?:ES)?|(?<=(?:DIM(?:ENSION)?S?\.?|UNITS?|LINEAR|SIZES) ?[:=(] ?|\bIN )IN\.?)";

patterns! {
    /// IN is a word of many notes too: it is a unit behind a name and a sign, UNITS: IN, or behind another IN, but not in
    /// 2 IN IN DEPTH.
    IN = new(r"(?:DIM(?:ENSION)?S?\.?|UNITS?|LINEAR|SIZES) ?[:=(] ?IN\.?\)?$|(?<!\d ?)\bIN IN\b");
    /// The second unit of a sheet that has both does not name it: INCHES [MM], or what is said of the sizes in brackets.
    SECOND = new(r"(\b{FIRST}\)?(?: AND| OR)? ?)[\[(]{NAME}[\])]");
    IN_BRACKETS = new(r"\bIN (?:BRACKETS|PARENTHES[EI]S)\b|\bBRACKETED\b|\[ ?\]|\( ?\)");
    /// The word of a title block for the system of units, alone or in its field: METRIC is mm, and HYBRID says that both
    /// units are there (NASA X-673-64-1F:1994 fig. 2b, p.6). METRIC THREAD names no unit of the sheet.
    SYSTEM = new(r"^(?:(?:UNITS?|DIMENSIONS?|DIMS?|SYSTEM)[ :=]*|(?:THIS )?(?:DRAWING|DWG|SHEET) IS )?(METRIC|HYBRID)(?: UNITS?| SYSTEM| DRAWING)?$");
    /// Where another saying begins, also behind a dash or in brackets of its own.
    PART = new(r"[,;]|\. | [-—] |\b(?:AND|WITH|UNLESS|EXCEPT)\b|\((?=[A-Z]+ )|(?<= [A-Z]{{1,20}})\)");
}

const MM: [&str; 5] = [
    "MM",
    "MILLIMETER",
    "MILLIMETERS",
    "MILLIMETRE",
    "MILLIMETRES",
];
const INCH: [&str; 2] = ["INCH", "INCHES"];
const CM: [&str; 5] = [
    "CM",
    "CENTIMETER",
    "CENTIMETERS",
    "CENTIMETRE",
    "CENTIMETRES",
];
/// What says that a unit behind it is the one of the drawing.
const NAMES: [&str; 9] = [
    "DIMENSIONS",
    "DIMENSION",
    "DIMS",
    "DIM",
    "DIM.",
    "UNITS",
    "UNIT",
    "LINEAR",
    "SIZES",
];
/// The same in other languages. Some of these words have a second meaning, so the unit has to stand right behind them.
pub const NAMES_ELSEWHERE: [&str; 18] = [
    "单位",
    "單位",
    "単位",
    "단위",
    "EINHEIT",
    "EINHEITEN",
    "UNITÉ",
    "UNITÉS",
    "COTES",
    "UNIDAD",
    "UNIDADES",
    "COTAS",
    "MEDIDAS",
    "UNITÀ",
    "EENHEID",
    "ENHET",
    "ENHED",
    "JEDNOSTKA",
];

/// The words that name a unit wherever they stand.
const LONG_MM: [&str; 2] = ["MILLIMETERS", "MILLIMETRES"];
const LONG_INCH: [&str; 1] = ["INCHES"];

/// Do these texts say one of these words as the unit: DIMENSIONS IN INCHES, ALL MM, (MM)?
fn says(texts: &[String], words: &[&str]) -> bool {
    texts.iter().any(|text| {
        let inner = text.strip_prefix('(').unwrap_or(text);
        let inner = inner.strip_suffix(')').unwrap_or(inner);
        words.iter().any(|word| {
            inner == *word
                || places(text, word).into_iter().any(|(at, _)| {
                    let before = &text[..at];
                    let named = |name: &&str| {
                        let ends = before.match_indices(*name).map(|(i, n)| i + n.len());
                        ends.into_iter()
                            .any(|end| before[end..].chars().count() <= 40)
                    };
                    let all = ["ALL ", "IN "].iter().any(|w| {
                        let rest = before.strip_suffix(w);
                        rest.is_some_and(|r| !r.ends_with(|c: char| c.is_ascii_alphanumeric()))
                    });
                    let near = before.trim_end_matches([' ', ':', '：', '=', '(', '（', '[']);
                    let elsewhere = |name: &&str| {
                        let rest = near.strip_suffix(*name);
                        rest.is_some_and(|r| !r.ends_with(char::is_alphabetic))
                    };
                    all || NAMES.iter().any(named) || NAMES_ELSEWHERE.iter().any(elsewhere)
                })
        })
    })
}

fn has(texts: &[String], words: &[&str], is: impl Fn(&str, (usize, usize)) -> bool) -> bool {
    let is_there = |t: &str, w: &str| places(t, w).into_iter().any(|at| is(t, at));
    texts.iter().any(|t| words.iter().any(|w| is_there(t, w)))
}

fn first(text: &str) -> String {
    let mut out = text.to_string();
    if IN_BRACKETS.is(text) {
        let parts = PART.replaced(text, |_| "\n".into());
        let parts = parts.split('\n').filter(|part| !IN_BRACKETS.is(part));
        out = parts.collect::<Vec<_>>().join(" ");
    }
    let out = SECOND.replaced(&out, |f| f.group(1).unwrap_or_default());
    out.trim().to_string()
}

/// HYBRID says that both units are there, and not which one a number is in.
pub fn says_both(text: &str) -> bool {
    let found = SYSTEM.find(text.trim());
    found.is_some_and(|f| f.group(1).as_deref() == Some("HYBRID"))
}

fn long_words(unit: Unit) -> &'static [&'static str] {
    if unit == Unit::Mm {
        &LONG_MM
    } else {
        &LONG_INCH
    }
}

/// Is the word for this unit there at all, also at an amount?
fn has_long(texts: &[String], unit: Unit) -> bool {
    has(texts, long_words(unit), |_, _| true)
}

fn is_system(texts: &[String], word: &str) -> bool {
    let mut found = texts.iter().filter_map(|t| SYSTEM.find(t.trim()));
    found.any(|f| f.group(1).as_deref() == Some(word))
}

/// Can each word that names this unit speak of one thing alone, as FILM THICKNESS IN MM and SCREW SIZES IN MM do (#46)? A note
/// can be broken over two lines at any word, and the unit that begins the second one is then that of the thing in the first. So it
/// counts only when a line of the sheet waits for it, as DIMENSIONS ARE IN does. How the other lines end does not matter.
fn is_weak(texts: &[String], unit: Unit) -> bool {
    let is_due = is_unit_due(texts);
    let (words, is_said): (&[&str], bool) = match unit {
        Unit::Mm => {
            let is_bare = |t: &&String| t.trim() == "METRIC";
            let (bare, more): (Vec<_>, Vec<_>) = texts.iter().partition(is_bare);
            let is_said = more.into_iter().any(|t| is_system(from_ref(t), "METRIC"));
            (&MM, is_said || (is_due && !bare.is_empty()))
        }
        Unit::Inch => (&INCH, texts.iter().any(|t| is_in_of_sheet(t))),
    };
    let is_named = |t: &str, at| is_of_sheet(t, at, false);
    let is_own = |t: &str, at| is_of_sheet(t, at, true) && !can_carry_on(t, at);
    let is_bare = |t: &str, at| is_of_sheet(t, at, true) && can_carry_on(t, at);
    let is_long = has(texts, long_words(unit), is_own) || (is_due && has(texts, words, is_bare));
    !(is_said || has(texts, words, is_named) || (is_long && !is_cut_at_a_thing(texts)))
}

/// UNITS: IN, and not PIPE SIZES: IN.
fn is_in_of_sheet(text: &str) -> bool {
    let found = IN.find(text);
    let at = found.and_then(|f| Some(f.before().len() + f.all().rfind("IN")?));
    at.is_some_and(|at| is_of_sheet(text, (at, at + 2), false))
}

/// Does the only unit that the words name leave room for `other`, the one of the general tolerance? DIMENSIONS ARE IN INCHES
/// holds beside ±0.1 MM, and not beside the long word, ±0.1 MILLIMETERS.
pub fn gives_way(texts: &[String], named: Unit, other: Unit) -> bool {
    let texts: Vec<String> = texts.iter().map(|t| first(t)).collect();
    named != other && (has_long(&texts, other) || is_weak(&texts, named))
}

/// The units that the words of a drawing name: none, one, or both. `texts`: in capital letters.
pub fn units_of(texts: &[String]) -> Vec<Unit> {
    let texts: Vec<String> = texts.iter().map(|t| first(t)).collect();
    let (metric, hybrid) = (is_system(&texts, "METRIC"), is_system(&texts, "HYBRID"));
    let is_free = |t: &str, at| !is_of_amount(t, at);
    let mm = says(&texts, &MM) || has(&texts, &LONG_MM, is_free) || metric;
    let inch =
        says(&texts, &INCH) || has(&texts, &LONG_INCH, is_free) || texts.iter().any(|t| IN.is(t));
    // Beside a weak name, a word for the other unit counts at an amount too.
    let is_weak_mm = mm && is_weak(&texts, Unit::Mm);
    let is_weak_inch = inch && is_weak(&texts, Unit::Inch);
    let mm = mm || (is_weak_inch && has_long(&texts, Unit::Mm));
    let inch = inch || (is_weak_mm && has_long(&texts, Unit::Inch));
    // HYBRID says less than words that name the units: INCH [mm] beside it says which one is first.
    let (mm, inch) = if hybrid && !mm && !inch {
        (true, true)
    } else {
        (mm, inch)
    };
    let both = [(mm, Unit::Mm), (inch, Unit::Inch)];
    both.into_iter().filter(|b| b.0).map(|b| b.1).collect()
}

/// Is it a number, perhaps with a fraction, and then one of these?
fn number_with(text: &str, ends: &[&str], more: &str) -> bool {
    ends.iter().any(|end| {
        let Some(rest) = text.strip_suffix(end) else {
            return false;
        };
        let rest = rest.strip_suffix(' ').unwrap_or(rest);
        rest.ends_with(|c: char| c.is_ascii_digit())
            && rest.chars().all(|c| c.is_ascii_digit() || more.contains(c))
    })
}

/// A unit that this library does not have, in words or at a size. On a picture a speck beside a number, or the end of a line, looks
/// like the mark of a foot: there a third of the numbers have to have it.
pub fn foreign_of(texts: &[String], items: &[Item], is_picture: bool) -> Option<&'static str> {
    let at: Vec<String> = items.iter().map(|i| upper(&tidy(&i.run.text))).collect();
    let cm = |t: &String| number_with(t.trim_start_matches(['Ø', 'R', ' ']), &["CM"], ".,");
    let feet = |t: &String| {
        number_with(t, &["'"], "./ ") || number_with(t, &["FEET", "FT.", "FT"], ".,/ -")
    };
    // One of many can be the minutes of an angle, or a slip of the pen. Inches need a quarter of the sizes too (unit_signs.rs).
    let in_feet = at.iter().filter(|t| feet(t)).count();
    let sizes = items.iter().zip(&at);
    let sizes = sizes.filter(|(i, t)| i.main.is_size() || feet(t)).count();
    let least = if is_picture { 3 } else { 4 };
    let are_feet = in_feet > 0 && least * in_feet >= sizes;
    if says(texts, &CM) || at.iter().any(cm) {
        Some("centimeters")
    } else if says(texts, &["METERS", "METRES"]) {
        Some("meters")
    } else {
        (says(texts, &["FEET", "FT"]) || are_feet).then_some("feet")
    }
}

/// 5'-3 1/2"
fn is_feet_and_inches(text: &str) -> bool {
    let Some((feet, inches)) = text.split_once('\'') else {
        return false;
    };
    let feet = feet.trim_end();
    let inches = inches.trim_start_matches([' ', '-']);
    let own = inches.strip_suffix('"').unwrap_or("");
    !feet.is_empty()
        && feet.bytes().all(|c| c.is_ascii_digit())
        && own.starts_with(|c: char| c.is_ascii_digit())
        && own
            .chars()
            .all(|c| c.is_ascii_digit() || " ./\u{2044}-".contains(c))
}

/// Does a word say that the number before it measures the part: 2" LONG, 1/2 X 3 DEEP?
fn measures(text: &str) -> bool {
    const WORDS: [&str; 10] = [
        "LONG", "LG", "WIDE", "HIGH", "THICK", "THK", "DEEP", "DP", "DEPTH", "DIA LONG",
    ];
    let ends_in_number = |t: &str| {
        let t = t.trim_end_matches(' ');
        let units = ["MM", "INCH", "IN.", "IN", "\""];
        let bare = units.iter().find_map(|u| t.strip_suffix(u)).unwrap_or(t);
        let bare = bare.strip_suffix(' ').unwrap_or(bare);
        bare.ends_with(|c: char| c.is_ascii_digit())
    };
    WORDS.iter().flat_map(|w| places(text, w)).any(|(at, _)| {
        let before = &text[..at];
        let cuts = before.match_indices(['X', '×', ',']).map(|(i, _)| i);
        before.ends_with(' ') && cuts.chain([at]).any(|i| ends_in_number(&before[..i]))
    })
}

/// How many sizes say which unit. A thread, an angle and a number among other words (1/2" PIPE) do not count.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Marks {
    pub mm: usize,
    pub inch: usize,
    pub none: usize,
    /// Each size has a unit of its own, and no two of them stand above each other in different ones.
    pub all_say: bool,
}

pub fn marks_of(items: &[Item]) -> Marks {
    let mut marks = Marks::default();
    for i in items {
        let text = upper(&tidy(&i.run.text));
        let free = !i.main.loose || (measures(&text) && !is_bought(&text));
        if is_feet_and_inches(&text) {
            marks.inch += 1;
        } else if i.main.is_size() && free {
            match i.main.unit {
                Some(Unit::Mm) => marks.mm += 1,
                Some(Unit::Inch) => marks.inch += 1,
                None => marks.none += 1,
            }
        }
    }
    marks.all_say = marks.none == 0 && !is_torn(items);
    marks
}

/// What the unit is taken from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    Words,
    Sizes,
}

/// Words and sizes together: the unit that the drawing names, and all that it names. The sizes name one when more than half of
/// them say it, and at least four times as many as say the other one.
pub fn named(words: &[Unit], marks: Marks) -> (Option<(Unit, By)>, Vec<Unit>) {
    let (most, n, other) = if marks.mm > marks.inch {
        (Unit::Mm, marks.mm, marks.inch)
    } else {
        (Unit::Inch, marks.inch, marks.mm)
    };
    let sizes = (n > marks.none + other && n >= 4 * other).then_some(most);
    // Each size says its own unit. The sheet needs one all the same, and none of them changes by it (#301).
    if marks.all_say && n > 0 && other > 0 {
        let one = match words {
            [one] => *one,
            _ => most,
        };
        return (Some((one, By::Sizes)), vec![one]);
    }
    let unit = match words {
        [one] if sizes.is_none_or(|s| s == *one) => Some((*one, By::Words)),
        [_] => None,
        _ => sizes.map(|s| (s, By::Sizes)),
    };
    let all = match unit {
        Some((one, _)) => vec![one],
        None if !words.is_empty() || (marks.mm > 0 && marks.inch > 0) => {
            vec![Unit::Mm, Unit::Inch]
        }
        None => Vec::new(),
    };
    (unit, all)
}

#[cfg(test)]
mod tests {
    use super::{Unit, units_of, upper};

    fn named(text: &str) -> Vec<Unit> {
        units_of(&[upper(text)])
    }

    #[test]
    fn a_unit_is_named_in_other_languages_too() {
        for text in [
            "Sheet 7 | 单位 mm | 2026",
            "単位：mm",
            "Einheit: mm",
            "Cotes (mm)",
            "Cotas mm",
        ] {
            assert_eq!(named(text), [Unit::Mm], "{text}");
        }
        assert_eq!(named("Einheiten: inch"), [Unit::Inch]);
    }

    #[test]
    fn the_word_for_the_system_of_units_names_it() {
        assert_eq!(named("METRIC"), [Unit::Mm]);
        assert_eq!(named("UNITS: METRIC"), [Unit::Mm]);
        assert_eq!(named("HYBRID"), [Unit::Mm, Unit::Inch]);
        assert_eq!(
            units_of(&["HYBRID".into(), "INCH [MM]".into()]),
            [Unit::Inch]
        );
        for text in ["ISO METRIC THREAD M9", "METRIC COARSE", "HYBRID BEARING"] {
            assert_eq!(named(text), [], "{text}");
        }
    }

    /// An office, a number of pieces, one size: the unit of something else.
    #[test]
    fn another_meaning_of_these_words_names_no_unit() {
        for text in [
            "设计单位 XY | 板厚 3 mm",
            "单位 件 | 112 mm",
            "Einheit 4, Rohr 20 mm",
            "主单位mm",
        ] {
            assert_eq!(named(text), [], "{text}");
        }
    }
}
