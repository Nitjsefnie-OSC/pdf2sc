//! Whether a text says that the part is made from a tube or a pipe, and how thick its wall is (#301): TUBE 40 OD X 3 WALL. Such a part
//! is hollow, also when no line of the drawing shows it.
//! Provenance: original code; that tube is named by its outer size and its wall, and pipe by a schedule, is common practice.

use super::letters::tidy;
use super::pattern::patterns;

/// A number of a stock size: 3, 3.5, 3,5, .120, 1/8, 1-1/2.
const NUMBER: &str = r"(?:(?:\d+[- ])?\d+/\d+|\d+[.,]\d+|[.,]\d+|\d+)";
/// What a tube is called.
const NAMES: &str = r"(?:TUBES?|TUBING|PIPES?|[A-ZÄÖÜ]*ROHRE?S?|HOLLOW (?:BARS?|SECTIONS?))";
/// What can stand between a number and the next X.
const AFTER: &str =
    r#"(?: ?(?:MM\b|INCH(?:ES)?\b|IN\b|"))?\.?(?: ?(?:O\.? ?D|SQ(?:UARE)?|DIA|ROUND)\b\.?)?"#;

patterns! {
    /// PIPE THREAD, TUBE CLAMP and TUBE SHEET are other things.
    TUBE = any_case(r"\b{NAMES}\b(?![ -]?(?:THREADS?|TAPS?|TAPPED|PLUGS?|CLAMPS?|CLIPS?|SHEETS?|FITTINGS?|HANGERS?|SUPPORTS?|BRACKETS?|HOLDERS?|WRENCH(?:ES)?|BENDERS?|BENDING|FLANGES?|SIDE|ENDS?|MOUNTS?|CONNECTORS?|ADAPTERS?|SADDLES?)\b)");
    /// The tube is what the part goes with: FITS TUBE 40 X 3 OR PIPE, WELD TO STEEL TUBE. It is stock behind a word that says what the
    /// part is or how long: CUT TO LENGTH FROM TUBE, MATERIAL TO BE STEEL TUBE, FOR THIS PART USE TUBE.
    OTHER = any_case(r"\b(?:FITS?|FOR|INTO|ONTO|ON|TO|OVER|INSIDE|WITH|SUITS?|AROUND|FÜR|AUF|MIT)(?: (?!(?:FROM|OF|AUS|BE|USE(?! IN\b)|LENGTH|SIZE)\b)[A-ZÄÖÜ]+){{0,3}} {NAMES}\b(?:[ \d.,/X×Ø-]* (?:AND|OR|UND|ODER) {NAMES}\b)*");
    WALL = any_case(r#"(?<![\d.,/-])({NUMBER})(?: ?(?:MM|INCH(?:ES)?|IN|"))?\.? ?(?:THK\.? ?|THICK ?)?(?:WALL|WT|WAND)\b|\b(?:WALL|WT|WANDSTÄRKE|WANDDICKE|WAND)(?: ?(?:THICKNESS|THK\.?))? ?[:=]? ?({NUMBER})"#);
    /// SCH 40, SCHEDULE 80, 16 GA.
    NAMED = any_case(r"\bSCH(?:EDULE|\.)? ?\d{{1,3}}S?\b|\b\d{{1,2}} ?GA(?:UGE)?\b");
    ROW = any_case(r"(?<![\d.,/-])({NUMBER}){AFTER} ?[X×*] ?Ø? ?({NUMBER}){AFTER}(?: ?[X×*] ?({NUMBER}))?(?![\d/])");
    STOCK = any_case(r"\b(?:MATERIAL|MAT'?L|STOCK|WERKSTOFF|FROM|AUS)\b");
    /// It is hollow, and this number is no wall: 40 OD X 34 ID.
    INNER = any_case(r"\bI\.? ?D\b");
    LONG = any_case(r#"^(?: ?(?:MM|INCH(?:ES)?|IN|"))?\.? ?(?:LG|LONG|LENGTH|LANG)\b"#);
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tube {
    /// How thick its wall is, as the text has it: `3`, `1/8`, `SCH 40`.
    pub wall: Option<String>,
    /// The text gives a size of the tube or says that it is the material, and does not only name one: SPACER TUBE.
    pub is_stock: bool,
}

/// `1-1/2` as a number.
fn value(text: &str) -> Option<f64> {
    let mut sum = 0.0;
    for part in text.split(['-', ' ']) {
        sum += match part.split_once('/') {
            Some((a, b)) => a.parse::<f64>().ok()? / b.parse::<f64>().ok()?,
            None => part.replace(',', ".").parse().ok()?,
        };
    }
    Some(sum)
}

/// The wall in a row of sizes, 40 X 3 or 60 X 40 X 3: the least, when it is so small that it leaves a bore in the next one.
fn in_row(text: &str) -> Option<String> {
    let row = ROW.find(text)?;
    if INNER.is(text) {
        return None;
    }
    let mut all = Vec::new();
    for said in (1..=3).filter_map(|i| row.group(i)) {
        all.push((value(&said)?, said));
    }
    if LONG.is(&row.after()) {
        all.pop();
    }
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let [least, next, ..] = all.as_slice() else {
        return None;
    };
    (least.0 > 0.0 && least.0 < next.0 / 2.0).then(|| least.1.clone())
}

/// The tube that this text names as what the part is made from. The text can name another one too, with which the part goes: TUBE 40 X 3,
/// WELD TO PIPE 60 X 5. The sizes of that one are not its own.
pub fn tube(text: &str) -> Option<Tube> {
    let text = tidy(text);
    let others = OTHER.all(&text);
    let is_own = |at: &usize| !others.iter().any(|o| (o.start()..o.end()).contains(at));
    let own = TUBE.all(&text).iter().map(|t| t.start()).find(is_own)?;
    let is_first = others.iter().all(|o| o.start() > own);
    let from = if is_first { 0 } else { own };
    let to = others.iter().map(|o| o.start()).find(|o| *o > own);
    let to = to.unwrap_or(usize::MAX);
    let its: String = text.chars().skip(from).take(to - from).collect();
    let said = WALL.find(&its);
    let said = said.and_then(|m| m.group(1).or_else(|| m.group(2)));
    let named = || NAMED.find(&its).map(|m| m.all());
    let wall = said.or_else(named).or_else(|| in_row(&its));
    Some(Tube {
        is_stock: wall.is_some() || ROW.is(&text) || STOCK.is(&text),
        wall,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wall_of_a_tube_is_known() {
        for (text, wall) in [
            ("TUBE 40 OD X 3 WALL", "3"),
            ("TUBE Ø40 X 3 WALL", "3"),
            ("MAKE FROM TUBE 40 OD X 3 WALL", "3"),
            ("CUT TO LENGTH FROM TUBE 40 X 3", "3"),
            ("ERW TUBE 40 X 3", "3"),
            ("ERW TUBE 40 X 3 X 50", "3"),
            ("ERW TUBE 40 X 3 X 2 LONG", "3"),
            ("RECT TUBE 60 X 40 X 3", "3"),
            ("SQ TUBING 2 X 2 X 1/8", "1/8"),
            ("1-1/2\" OD X .120 WALL DOM TUBING", ".120"),
            ("STEEL TUBE 1-1/2 X .120", ".120"),
            ("TUBE 40 OD, WALL THICKNESS 3.5", "3.5"),
            ("PIPE 2\" SCH 40", "SCH 40"),
            ("PIPE, SCHEDULE 80", "SCHEDULE 80"),
            ("SQUARE TUBE 1 X 1, 16 GA", "16 GA"),
            ("ROHR 40 x 3", "3"),
            ("PRÄZISIONSSTAHLROHR 40 x 2,5", "2,5"),
            ("MATERIAL TO BE STEEL TUBE 40 X 3", "3"),
            ("FOR THIS PART USE TUBE 40 X 3", "3"),
            ("CUT TO LENGTH STEEL TUBE 40 X 3", "3"),
            ("TUBE 40 X 3, WELD TO PIPE FLANGE", "3"),
            ("40 OD X 3 WALL TUBE, FITS PIPE 60 X 5", "3"),
            ("WELD TO PIPE 60 X 5, MATERIAL TUBE 40 X 3", "3"),
        ] {
            let its = tube(text).expect(text);
            assert_eq!(its.wall.as_deref(), Some(wall), "{text}");
            assert!(its.is_stock, "{text}");
        }
    }

    #[test]
    fn a_wall_that_is_not_said_is_not_made_up() {
        for (text, is_stock) in [
            ("TUBE 40 OD X 34 ID", true),
            ("TUBE 40 X 50", true),
            ("TUBE 40 X 10 LG", true),
            ("SPACER TUBE", false),
            ("STEEL PIPE", false),
            ("MATERIAL: STEEL TUBE", true),
            ("MAKE FROM PIPE", true),
            // The sizes can be those of the pipe.
            ("SPACER TUBE, FITS PIPE 60 X 5", true),
        ] {
            let wall = None;
            assert_eq!(tube(text), Some(Tube { wall, is_stock }), "{text}");
        }
    }

    #[test]
    fn another_thing_is_no_tube() {
        for text in [
            "BAR 40 X 3",
            "1/4 PIPE THREAD",
            "PIPE TAP 1/8-27",
            "PIPE PLUG",
            "PIPE CLAMP 40 X 3",
            "TUBE SHEET 40 X 3",
            "FITS TUBE 40 X 3",
            "WELD TO STEEL TUBE 40 X 3",
            "TO BE WELDED TO STEEL TUBE 40 X 3",
            "FITS TUBE 40 X 3 OR PIPE 50 X 3",
            "FOR USE IN TUBE 40 X 3",
            "FOR 40 X 3 TUBE CLAMP",
            "STEEL 1018",
        ] {
            assert_eq!(tube(text), None, "{text}");
        }
    }
}
