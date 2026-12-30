//! What can stand right beside a general tolerance without limiting it: other words about tolerances, the unit, a field of the title
//! block with its value, and orders about the finish, the material and the edges. What is none of these is not understood, and then
//! the drawing asks (#73): PINS, VIEW A, PART 2. No list has all such words, so this one names what is known.
//! Provenance: original code; the orders are those of the notes in `tests/` and of `web/tests/limited.mjs`, of this repository.

use super::captions::is_caption;
use super::ground::Ground;
use super::idle::is_idle;
use super::pattern::patterns;
use super::run::Run;
use super::statement::statement;
use super::title::is_label;

patterns! {
    /// Begins with what is to be done: BREAK SHARP EDGES, PAINT BLACK, SEE DETAIL 100. Not a word that can also name a feature or a
    /// kind of part: ROUND, FILLET, PLATE, PAINTED SURFACES.
    ORDER = any_case(r"^(?:BREAK|DE-?BURR?|REMOVE|CLEAN|DEGREASE|PAINT|PRIME|COAT|ANODI[SZ]E|PASSIVATE|POLISH|BLAST|HARDEN|TEMPER|MARK|STAMP|ENGRAVE|PACK|SEE|USE|DO NOT|MAKE FROM|INTERPRET|ENTGRATEN|SIEHE)(?![A-ZÄÖÜ])");
    /// How it is finished, at the end: ZINC PLATED, PAINTED BLACK. AFTER PLATING says when it is measured.
    FINISH = any_case(r"(?<![A-ZÄÖÜ])(?:PAINTED|PLATED|COATED|ANODI[SZ]ED?|PASSIVATED|POLISHED|HARDENED|OXIDED?|GALVANI[SZ]ED)(?: (?:BLACK|WHITE|CLEAR|GRE[AE]Y|GRAY|RED|BLUE|GREEN|YELLOW))?\.?$");
    /// Edges and burrs, wherever they stand in it: SHARP EDGES BROKEN, NO BURRS.
    EDGES = any_case(r"(?<![A-ZÄÖÜ])(?:(?:SHARP|ALL) (?:EDGES|CORNERS)|BURRS?|GRATFREI|ENTGRATET)(?![A-ZÄÖÜ])");
    /// The unit, the projection and the standard of the drawing, and how smooth its surfaces are.
    SHEET = any_case(r"^(?:UNITS?(?![A-Z])|(?:FIRST|THIRD|1ST|3RD)[ -]ANGLE|(?:GEOMETRIC )?(?:DIMENSIONING|TOLERANCING)(?![A-Z])|SURFACE (?:FINISH|ROUGHNESS|TEXTURE)(?![A-Z])|INCH(?:ES)?$|METRIC$)");
    HEAD = any_case(r"^(?:(?:GENERAL |OTHER )?NOTES?|ANMERKUNGEN|HINWEISE?|SPECIFICATIONS?|(?:DEFAULT|BLOCK) TOL(?:ERANCES?|S)?\.?) ?:?$");
    /// Begins with a word about sizes. Only when all of it is known does it limit nothing: not DIMENSIONS OF PINS.
    OF_SIZES = any_case(r"^(?:(?:ALL )?DIM|SIZE|(?:GENERAL )?TOL|UNLESS|ALLGEMEINTOL|FREIMA|MA(?:SS|ß)E)");
    /// The size of the paper.
    PAPER = any_case(r"^SIZE ?:? ?[A-F]\d?$");
    /// These are idle in a list of notes, but right below a tolerance they say what it is for.
    CAPTION = any_case(r"^(?:SECTION|VIEW|DETAIL|SCHNITT|ANSICHT|EINZELHEIT)(?![A-ZÄÖÜ])");
}

/// Does this text (tidy, without a range and without a value) say nothing about which sizes a tolerance is for?
pub fn is_understood(text: &str) -> bool {
    let said = statement(text);
    // MACH and BEND belong to the angles, which are asked by themselves.
    said.unknown == 0
        || said.angular
        || is_field(text)
        || ORDER.is(text)
        || EDGES.is(text)
        || FINISH.is(text)
        || is_heading(text)
        || (!CAPTION.is(text) && is_idle(text, true))
}

/// A field of the title block, or a note that is usual there.
fn is_field(text: &str) -> bool {
    is_label(text) && (!OF_SIZES.is(text) || is_caption(text) || PAPER.is(text))
}

/// Does it say how the sheet is to be read, or begin a list?
pub fn is_heading(text: &str) -> bool {
    SHEET.is(text) || HEAD.is(text)
}

/// Does a line of the title block run between two texts? One that is no longer than the words is their underline.
pub fn is_cut(a: &Run, b: &Run, ground: &Ground) -> bool {
    let place = |r: &Run| a.local(r.middle());
    let ([ax, ay], [bx, by]) = (place(a), place(b));
    let more = 0.3 * a.size;
    let area = a.area(
        ax.min(bx) - more,
        ax.max(bx) + more,
        ay.min(by) - more,
        ay.max(by) + more,
    );
    let between = |low: f64, high: f64, at: f64| low.min(high) < at && at < low.max(high);
    a.lines(ground, area).into_iter().any(|(_, [p, q])| {
        let (wide, high) = ((p[0] - q[0]).abs(), (p[1] - q[1]).abs());
        if high < 0.1 * wide {
            let level = (p[1] + q[1]) / 2.0;
            let (from, to) = (p[0].min(q[0]), p[0].max(q[0]));
            between(ay, by, level) && from < a.x0.min(b.x0) - more && to > a.x1.max(b.x1) + more
        } else {
            wide < 0.1 * high
                && between(ax, bx, (p[0] + q[0]) / 2.0)
                && p[1].min(q[1]) < ay.min(by)
                && p[1].max(q[1]) > ay.max(by)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::is_understood;

    #[test]
    fn notes_and_fields_are_understood_and_kinds_of_features_are_not() {
        for text in [
            "BREAK SHARP EDGES",
            "NO BURRS",
            "SHARP EDGES BROKEN",
            "ZINC PLATED",
            "PAINTED BLACK",
            "FINISH: ZINC",
            "MATERIAL",
            "THIRD ANGLE PROJECTION",
            "SURFACE FINISH: Ra 3.2 µm (N8)",
            "DEFAULT TOLERANCES:",
            "ANGULAR: MACH ±1° BEND ±1°",
            "NOTES:",
            "ALL DIMENSIONS IN MM",
            "SIZE",
            "SIZE A3",
        ] {
            assert!(is_understood(text), "{text}");
        }
        for text in [
            "PINS",
            "TURNED PARTS",
            "VIEW A",
            "PART 2",
            "100",
            "ROUND PARTS",
            "FILLETS",
            "PLATE THICKNESS",
            "PAINTED SURFACES",
            "AFTER PLATING",
            "DIMENSIONS OF PINS",
            "DIMENSIONS IN VIEW A",
            "SIZES OF FLANGES",
            "TOLERANCES OF PINS",
            "UNLESS ON PINS",
        ] {
            assert!(!is_understood(text), "{text}");
        }
    }
}
