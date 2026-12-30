//! Texts of one or two words that speak about the shape all the same (#186): how thick the plate is that the part is made from, and
//! what is done to its edges. The same words stand in `SPEAKS` in `web/page/unused.js`. And which texts ask for a hole or another
//! shape (#188): a part that was built without such a text can lack something.
//! Provenance: original code.

use super::letters::tidy;
use super::pattern::patterns;
use super::threads::threads;

/// The rest of a word: DRILLED, KERNBOHRUNG.
const MORE: &str = "[A-ZÄÖÜß]*";
/// How a thread or a sheet of metal is made: COLD ROLLED, THREAD-ROLLED, AS ROLLED, DIRECTION OF ROLLING.
const MILL: &str = r"(?<!\b(?:COLD|HOT|THREADS?|AS|OF)[ -])";
/// A process that is allowed asks for no thread by itself. THREAD ROLLING BOTH ENDS does.
const PROCESS: &str =
    r"(?!S?[ -]ROLLING(?: (?:IS )?(?:NOT )?(?:ALLOWED|PERMITTED|OPTIONAL|ACCEPTABLE))?\.?$)";

patterns! {
    /// 12THK, 12MM STEEL, 1/4" STEEL, 16GA, THICKNESS 12, T=12, PL 12. Not 6061-T6 or PLATE 2.
    THICK = any_case(r#"\d ?(?:(?:MM|CM|IN|INCH(?:ES)?|THK|THICK|DICK|GA(?:UGE)?)\b|")|\b(?:THK|THICK(?:NESS)?|DICKE)\.? ?[:=]? ?\.?\d|\b(?:T ?=|PL) ?\.?\d"#);
    EDGES = any_case(r"\b(?:BREAK|DEBURR(?:ED|ING)?|BURRS?|EDGES|CORNERS|CHAMFER(?:S|ED)?|FILLETS?|THRU|ENTGRATE[NT]|GRATFREI|KANTEN|FASEN?)\b");
    /// How the edges are finished. It stands on nearly every sheet, and in no part.
    BROKEN = any_case(r"\b(?:BREAK|DEBURR(?:ED|ING)?|BURRS?|ENTGRATE[NT]|GRATFREI)\b");
    /// Holes, their wide ends and their threads. UNS is a list of materials.
    HOLES = any_case(r"\b(?:(?!WHOLE\b){MORE}HOLES?|(?:PRE)?DRILL{MORE}|(?:RE)?BOR(?:E|ES|ED|ING)|C(?:OUNTER|')?[ -]?(?:BOR(?:E|ES|ED|ING)|SINK(?:S|ING)?|SUNK)|CSK|SPOT ?-?FAC{MORE}|REAM{MORE}|TAP(?:S|PED|PING)?|THREAD{PROCESS}{MORE}|THDS?|THRDS?|UN[CF]|UNEF|NPT[A-Z]*|BSP[A-Z]*|THRU|THROUGH(?! ?-?HARD))\b");
    /// What else is cut into a part or stands on it.
    CUTS = any_case(r"\b(?:{MORE}SLOT{MORE}|KEY ?-?(?:WAY|SEAT)S?|SPLINE{MORE}|GROOVE{MORE}|KNURL{MORE}|RECESS{MORE}|POCKET{MORE}|UNDERCUT{MORE}|CUT ?-?OUTS?|(?<!STRESS )RELIEFS?|NOTCH{MORE}|STEP(?:S|PED)?(?! ?(?:FILE|MODEL))|BOSS(?:ES)?|RIBS?|BEND(?:S|ING)?|BENT|BEVEL{MORE}|TAPER{MORE}|CHAMFER{MORE}|FILLET{MORE}|FLATS|TEETH|DIMPLE{MORE}|EMBOSS{MORE}|ENGRAV{MORE})\b");
    /// What is made from a flat sheet (#301): the drawing can show it before it is folded or rolled. ROLLED STEEL is a material, a ROLL
    /// PIN another part, and FORMED IN ONE PIECE says how many pieces it has.
    FORMED = any_case(r"\bFOLD(?:S|ED|ING)?\b|{MILL}\bROLLS?\b(?![ -]?PINS?\b)|{MILL}\bROLLING\b(?! (?:DIRECTION|MILL)\b)|{MILL}\bROLLED\b(?! (?:STEEL|STAINLESS|ALUMINI?UM|BRASS|BRONZE|COPPER|SHEET|PLATE|BAR|ROD|STOCK|SECTIONS?|THREADS?)\b)|\bFORM(?:ED|ING)\b(?! (?:IN|AS) (?:ONE|1|A SINGLE)[ -]PIECE\b)");
    /// The sheet says of itself that it shows the flat piece. DEVELOPED BY names a person.
    FLAT = any_case(r"\bFLAT[ -]?PATTERNS?\b|\bDEVELOPED\b(?! (?:BY|FOR|IN|AT|UNDER)\b)");
    /// In a title block these are often a label or an empty field: FORM NO, FORM APPROVED, LEFT BLANK.
    LABELS = any_case(r"(?<!\b(?:LEFT|LEAVE|IF) )\bBLANKS?\b(?! (?:SPACES?|FIELDS?|PAGES?)\b)|(?<!\b(?:THIS|THE|THREAD|TOOTH|DD|DA|OF|IN|A|AND|FREE|STANDARD)[ -])\bFORM\b(?!,| ?(?:#|\d{{4}}|(?:NO|NR|NUMBER|APPROVED|TOLERANCES?|DEVIATION|ERROR|FACTOR|TOOLS?|CUTTERS?|AND|OR|[A-Z])\b))");
    /// A radius in short. BREAK SHARP EDGES .015 RAD MAX is about the edges.
    RAD = any_case(r"\bRADS?\b");
    /// How large something is.
    LARGE = any_case(r"\b(?:RADIUS|RADII|DIA(?:METERS?)?|DEEP|DEPTH|WIDE|TIEF|TIEFE|R\d+(?:[.,]\d+)?)\b|\d ?(?:THK|THICK|DICK)\b|°(?! ?[CF]\b)|Ø");
    GERMAN = any_case(r"\b(?:{MORE}BOHR{MORE}|{MORE}LOCH{MORE}|{MORE}LÖCHER{MORE}|{MORE}GEWINDE{MORE}|{MORE}SENKUNG(?:EN)?|(?:AUF)?REIBEN|GERIEBEN|NUTEN|NUT(?= \d)|(?:PASS)?FEDERNUT|RINGNUT|(?:EIN|FREI)STICHE?|TASCHEN?|RADIEN|FASEN?)\b|RÄNDEL");
    /// A thread somewhere in a sentence: metric, or with its threads for an inch.
    THREAD = any_case(r"\bM\d{{1,3}}(?:[.,]\d+)?(?!\d)|(?:#\d{{1,2}}|\b\d{{1,2}}[/⁄]\d{{1,2}}) ?- ?\d{{1,2}}\b");
}

pub fn speaks_of_shape(text: &str) -> bool {
    THICK.is(text) || EDGES.is(text)
}

/// Whether the sheet shows the flat piece from which the part is folded or rolled: BRACKET, FLAT PATTERN.
pub fn shows_a_blank(text: &str) -> bool {
    FLAT.is(&tidy(text))
}

/// Whether this text asks for a hole, a thread, a keyway or another shape, or says how large one is. In doubt it does, but not when
/// it only says to break the edges.
pub fn asks_for_shape(text: &str) -> bool {
    let tidied = tidy(text);
    LABELS.is(&tidied) || is_of_a_sheet(&tidied) || asks_in_title(text)
}

/// FOLD, ROLL, FLAT PATTERN and RAD.
fn is_of_a_sheet(text: &str) -> bool {
    FORMED.is(text) || FLAT.is(text) || RAD.is(text) && !BROKEN.is(text)
}

/// The same of a text in the title block, where FORM and BLANK ask for nothing. Nor does one word alone, such as ROLL, FORMED or
/// DEVELOPED: it can be the label of a field.
pub fn asks_in_title(text: &str) -> bool {
    let text = tidy(text);
    let parts = text.split(|c: char| !c.is_alphanumeric());
    let is_alone = parts.filter(|p| !p.is_empty()).count() < 2;
    let words = [&HOLES, &CUTS, &LARGE, &GERMAN, &THREAD];
    words.iter().any(|p| p.is(&text))
        || !is_alone && is_of_a_sheet(&text)
        || threads(&text.to_uppercase()).is_some()
        || speaks_of_shape(&text) && !BROKEN.is(&text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_that_asks_for_a_shape_is_known() {
        for text in [
            "KEYWAY 5 WIDE",
            "GROOVE 2 X 1",
            "COUNTERSINK 90",
            "C'SUNK 82",
            "CSK BOTH SIDES",
            "REAM TO FIT",
            "THREAD BOTH ENDS",
            "KNURL",
            "M6",
            "TAP M6.",
            "M8X1.25 BOTH SIDES",
            "BOTH ENDS 1/4-20",
            "#10-32",
            "4 HOLES EQUALLY SPACED",
            "DRILL AT ASSEMBLY",
            "SLOT",
            "Passfedernut 5 breit",
            "Kernbohrung",
            "Langloch",
            "Senkungen beidseitig",
            "BREAK ALL EDGES 1 X 45°",
            "DEBURR ALL HOLES",
            "DEBURR, 12 THK",
            "ALL FILLETS R3",
            "12 THK",
            "THREAD ROLLING BOTH ENDS",
        ] {
            assert!(asks_for_shape(text), "{text}");
        }
    }

    /// The sheet can show the flat piece, and the part is another one (#301).
    #[test]
    fn a_fold_asks_for_a_shape_as_a_bend_does() {
        for text in [
            "BEND LINE",
            "FOLD LINE",
            "FOLD UP 90",
            "FOLDED",
            "ROLL TO 150 RAD",
            "ROLL",
            "ROLLED TO SUIT",
            "COLD ROLLED STEEL, ROLL TO SUIT",
            "FORM UP",
            "FORM 90",
            "FORM AFTER PLATING",
            "FORMED",
            "FORMED FROM ONE PIECE OF SHEET",
            "FLAT PATTERN",
            "BRACKET, FLAT-PATTERN",
            "DEVELOPED LENGTH 76",
            "DEVELOPED",
            "BLANK 76 X 40",
            "BLANK",
            "150 RAD",
            "INSIDE RAD. 2",
        ] {
            assert!(asks_for_shape(text), "{text}");
        }
        for text in [
            "BRACKET, FLAT PATTERN",
            "FLAT-PATTERN",
            "FOLD UP 90",
            "ROLL TO 150 RAD",
        ] {
            assert!(asks_in_title(text), "{text}");
        }
    }

    #[test]
    fn a_material_a_pin_and_a_form_to_fill_in_ask_for_none() {
        for text in [
            "FORMED IN ONE PIECE",
            "2. FORMED IN ONE PIECE.",
            "ROLLED STEEL",
            "COLD ROLLED",
            "COLD ROLLED STEEL",
            "COLD-ROLLED",
            "HOT ROLLED",
            "HOT ROLLED STEEL PLATE",
            "ROLL PIN",
            "ROLL PINS",
            "ROLLING DIRECTION",
            "THREAD ROLLING",
            "THREAD ROLLING PERMITTED",
            "DD FORM 2579",
            "FORM APPROVED",
            "PREVIOUS EDITIONS OF THIS FORM ARE OBSOLETE",
            "FORM, FIT AND FUNCTION",
            "PLATFORM, SCAFFOLD, CONFORMS TO ISO 9001",
            "DEVELOPED BY J. DOE",
            "THIS PAGE IS LEFT BLANK",
            "BREAK SHARP EDGES .015 RAD MAX",
            "TRADE MARK",
        ] {
            assert!(!asks_for_shape(text), "{text}");
        }
        for text in [
            "BLANK",
            "FORM",
            "FORM 90",
            "ROLL",
            "FOLDED",
            "FORMED:",
            "DEVELOPED",
            "RAD.",
        ] {
            assert!(!asks_in_title(text), "{text}");
        }
    }

    #[test]
    fn a_harmless_text_asks_for_none() {
        for text in [
            "PAINT GRAY",
            "EXAMPLE, NO REAL PART",
            "BREAK SHARP EDGES 0.5 MAX",
            "2. DEBURR",
            "STAPLED, WRAP IN TAPE",
            "SEE THE WHOLE SHEET",
            "MATERIAL MILD STEEL",
            "UNS S30400",
            "DWG NO 4711-3",
            "USE M12345",
            "HEAT TREAT TO 40 HRC",
            "THROUGH HARDEN AT 800° C",
            "STRESS RELIEF",
            "MODEL: SEE STEP FILE",
        ] {
            assert!(!asks_for_shape(text), "{text}");
        }
    }
}
