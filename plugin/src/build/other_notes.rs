//! What the numbers of a note can surely be about, when it says no distance (#383): each kind has the words that it is made of, and each
//! number has to have its place among them. One word that no kind knows, and the note is none of these: nobody can say that it does not
//! tell how far apart two places are. So a word is added here only when a note with it can be about nothing else.
//! Provenance: original code; the ways to write such notes are those of the made-up sheets and of the free ones in tests/public.

use super::note_words::{Piece, Pieces, is_one};
use super::threads::{Thread, thread};
use crate::file::Unit;

/// Beside each of them.
const USUAL: &str = "ALL AND THE TYP TYPICAL BOTH MM IN INCH INCHES MAX MIN X NOTE UNLESS OTHERWISE SPECIFIED NOTED STATED AS SHOWN ALLE";
/// How many.
const COUNTED: &str = "HOLE HOLES PLACE PLACES PLCS PLC PL TIMES SLOT SLOTS SIDES ENDS REQD REQ'D REQUIRED PCS PIECES QTY EQUALLY EVENLY \
    SPACED";
const MOUTHS: &str =
    "CBORE C'BORE COUNTERBORE COUNTERBORED CSK CSINK C'SINK COUNTERSINK COUNTERSUNK SPOTFACE SF";
/// What makes a hole, or says how deep it is.
const MADE: &str = "DRILL DRILLED REAM REAMED BORE BORED TAP TAPPED PUNCH PUNCHED";
const DEEP: &str = "DEEP DEPTH DP THRU THROUGH TIEF DURCH";
const WIDE: &str = "DIA DIAM DIAMETER";
const OF_HOLES: &str = "FAR NEAR SIDE FULL FIRST NO";
const EDGES: &str =
    "EDGE EDGES CORNER CORNERS SHARP REMOVE BURR BURRS TO OR R RAD RADIUS KANTEN SCHARFE";
const BROKEN: &str = "BREAK BROKEN DEBURR DEBURRED BURRS ENTGRATEN ENTGRATET GEBROCHEN";
const ROUNDED: &str = "FILLET FILLETS RADII RADIUS RAD R ROUNDS";
const SCALES: &str = "SCALE MASSSTAB FULL HALF TWICE QUARTER TIMES SIZE";
const VIEWS: &str = "DETAIL VIEW SECTION";
const METALS: &str = "STEEL STAHL STAINLESS ALUMINUM ALUMINIUM ALUM BRASS BRONZE COPPER TITANIUM NYLON DELRIN ACETAL IRON AISI SAE ALLOY \
    CRES CARBON CRS HRS";
const THICK: &str = "THK THICK THICKNESS GA GAUGE GAGE DICK DICKE";
const STOCK: &str = "PLATE SHEET STOCK BAR BLECH";
const MATERIAL: &str = "MATERIAL MATL MAT'L WERKSTOFF MAKE MADE MACHINE FROM OF OR EQUIV EQUIVALENT COLD HOT ROLLED DRAWN CAST GRADE TYPE TEMPER FLAT \
    ROUND T";
const TOLERANCES: &str = "TOLERANCE TOLERANCES TOL GENERAL LINEAR ANGULAR ANGLE ANGLES DECIMAL DECIMALS FRACTION FRACTIONS FRACTIONAL PLACE \
    PLACES DIMENSIONS ARE LIMITS ON XX XXX XXXX";
const STANDARDS: &str = "ISO DIN ASME ANSI ASTM EN BS JIS MIL AMS AWS DOD";
const BY_STANDARD: &str = "PER TO INTERPRET DRAWING THIS ACCORDANCE WITH ACCORDING NACH DIMENSIONING TOLERANCING TOLERANCES GENERAL DIMENSIONS \
    STD REV F M C V MK FH FK CL VL H K L";
/// What a number of the sheet or of the part stands behind.
const NUMBERED: &str =
    "SHEET SHT BLATT PAGE REV REVISION DWG DRAWING PART ITEM NO NR NUMBER JOB ECO ECN";
/// What is done to the face, with the words of its value, and how heavy the part is.
const FACES: &str = "FINISH SURFACE SURFACES ROUGHNESS HARDEN HARDENED HARDNESS TEMPER OVER TO ROCKWELL C WEIGHT MASS WT GEWICHT APPROX EST";
const VALUES: &str = "RA RZ RMS AA MICROINCH MICROINCHES HRC HRB HB HBW HV KG KGS LB LBS OZ";
const MONTHS: &str = "JAN FEB MAR APR MAY JUN JUL AUG SEP SEPT OCT NOV DEC JANUARY FEBRUARY MARCH APRIL JUNE JULY AUGUST SEPTEMBER OCTOBER \
    NOVEMBER DECEMBER";

/// Whether this note is surely about something else than how far apart two places are.
pub fn is_about_something_else(text: &str) -> bool {
    let text = text.trim();
    let own = without_its_number(text);
    if !own.contains(char::is_numeric) {
        return true;
    }
    let usual = ["C/BORE", "C-BORE", "C BORE"].iter();
    let note = usual.fold(own.to_uppercase(), |t, way| t.replace(way, "CBORE"));
    let p = Pieces::of(&note);
    let kinds: [fn(&Pieces) -> bool; 10] = [
        is_count,
        is_hole,
        is_edge,
        is_face,
        is_scale,
        is_material,
        is_tolerance,
        is_standard,
        is_numbered,
        is_paper,
    ];
    is_date(own) || is_thread(&note) || kinds.iter().any(|kind| kind(&p))
}

/// `2. CENTER TO CENTER` can be two inches.
const FAR: [&str; 9] = [
    "CENT", "CTR", "PITCH", "BETW", "DIST", "APART", "SPAC", "ABST", "O.C",
];

/// `2. BREAK SHARP EDGES` without the number of the note. That number can stand alone: `2.`.
fn without_its_number(text: &str) -> &str {
    let rest = text.trim_start_matches(|c: char| c.is_ascii_digit());
    let digits = text.len() - rest.len();
    let own = rest.strip_prefix(['.', ')']);
    let own = own.filter(|t| t.is_empty() || t.starts_with(char::is_whitespace));
    let own = own.filter(|t| !FAR.iter().any(|far| t.to_uppercase().contains(far)));
    own.filter(|_| (1..=2).contains(&digits)).unwrap_or(text)
}

/// The builder's own rule reads it. One in inches has to be in its table: 62-14 can be something else.
fn is_thread(text: &str) -> bool {
    // 5/16-18 UNC-2B, and behind it the size of its drill.
    if let Some((own, drill)) = text.split_once('Ø') {
        return is_thread(own) && is_hole(&Pieces::of(&format!("DRILL Ø{drill}")));
    }
    let metric = text
        .to_uppercase()
        .split(|c: char| !c.is_alphanumeric())
        .any(|w| {
            let size = w.strip_prefix('M').unwrap_or_default();
            size.starts_with(|c: char| c.is_ascii_digit())
        });
    match thread(text, Unit::Mm) {
        Thread::Hole(_) => true,
        Thread::NoDrill(_) | Thread::Outside(_) => metric,
        Thread::Open(..) => false,
    }
}

/// `6 HOLES EQUALLY SPACED`.
fn is_count(p: &Pieces) -> bool {
    p.only(&[USUAL, COUNTED, DEEP, MADE], "", |_| false) && p.each_number(|i| p.is_count(i))
}

/// `H7`.
fn is_fit(code: &str) -> bool {
    let letters = code.trim_end_matches(|c: char| c.is_ascii_digit());
    let fits = ["D", "E", "F", "G", "H", "JS", "K", "M", "N", "P", "R", "S"];
    fits.contains(&letters) && (1..=2).contains(&(code.len() - letters.len()))
}

/// `4X Ø8 THRU`, `8 DRILL`, `↧12`: a size of the hole itself. Ø62 alone can be the circle on which holes lie.
fn is_hole(p: &Pieces) -> bool {
    let known = [USUAL, COUNTED, MOUTHS, MADE, DEEP, WIDE, OF_HOLES];
    let depth = (0..p.0.len()).any(|i| p.is_sign(i, "↧⌴⌵"));
    // Ø.5 X .2 DEEP, beside a word for a wide end.
    let has_mouth = p.has(MOUTHS) || (0..p.0.len()).any(|i| p.is_sign(i, "⌴⌵"));
    let of_mouth = |i: usize| {
        let (b, n) = (p.word(p.before(i)), p.word(p.past(i)));
        has_mouth && (b == "X" || n == "X" || is_one(b, MOUTHS) || is_one(n, MOUTHS))
    };
    let hole = depth || p.has(MOUTHS) || p.has(MADE) || p.has(DEEP) || p.has("HOLE HOLES");
    let own = |i: usize| {
        let (b, n) = (p.before(i), p.past(i));
        let beside = |j: usize| {
            [WIDE, MADE, DEEP]
                .iter()
                .any(|some| is_one(p.word(j), some))
        };
        // THRU 8 and DEEP 8 say nothing of the 8.
        let first = is_one(p.word(b), WIDE)
            || is_one(p.word(b), MADE)
            || ["DEPTH", "TIEF"].contains(&p.word(b));
        let fit = matches!(p.0.get(n), Some(Piece::Code(c)) if is_fit(c));
        p.is_sign(b, "Ø↧±#") || p.is_sign(n, "°") || first || beside(n) || fit
    };
    let is_own = |i: usize| {
        // 1-1/2 and 1 1/2 DEEP.
        let part = |j: usize| p.number(j).is_some_and(|n| n.contains('/'));
        let parted =
            part(i + 1) && own(i + 1) || p.is_sign(i + 1, "-") && part(i + 2) && own(i + 2);
        let behind = part(i) && (p.is_whole(p.before(i)) || p.is_sign(p.before(i), "-"));
        p.is_count(i) || own(i) || parted || of_mouth(i) || behind && depth
    };
    let fit_alone = p.only(&[USUAL, DEEP], "", is_fit) && p.each_number(|_| false);
    fit_alone || hole && p.only(&known, "Ø↧⌴⌵°±\"#-", is_fit) && p.each_number(is_own)
}

/// Up to so many mm an edge is broken or rounded.
const SMALL: f64 = 3.0;

/// `BREAK SHARP EDGES 0.5 MAX`, `2 X 45°`, `ALL FILLETS R3`.
fn is_edge(p: &Pieces) -> bool {
    let small = |n: &str| n.contains('/') || n.parse::<f64>().is_ok_and(|n| n <= SMALL);
    let angle = |i: usize| p.is_sign(i + 1, "°");
    let radius = |c: &str| {
        c.strip_prefix('R')
            .is_some_and(|n| n.starts_with(|c: char| c.is_ascii_digit() || c == '.'))
    };
    let chamfers = "CHAMFER CHAMFERS FASE FASEN";
    let chamfer = |i: usize| {
        let crossed = p.word(p.before(i)) == "X" || p.has(chamfers);
        angle(i) && crossed || p.word(p.past(i)) == "X" && angle(p.past(i) + 1)
    };
    let sloped = p.only(&[USUAL, chamfers], "°\"", |_| false) && p.each_number(chamfer);
    let broken = p.has(BROKEN)
        && p.only(&[USUAL, EDGES, BROKEN, chamfers], "°\"±+-", |c| {
            radius(c) && small(&c[1..])
        });
    let round =
        |i: usize| is_one(p.word(p.before(i)), ROUNDED) || is_one(p.word(p.past(i)), ROUNDED);
    let rounded = p.has("FILLET FILLETS RADII ROUNDS CORNERS");
    sloped
        || broken && p.each_number(|i| angle(i) || p.number(i).is_some_and(small))
        || rounded && p.only(&[USUAL, EDGES, ROUNDED], "\"", radius) && p.each_number(round)
}

/// `FINISH 125 RMS`, `Ra 1.6`, `HARDEN TO 58-62 HRC`, `WEIGHT 1.2 KG`. The reader knows more of them, when they stand alone.
fn is_face(p: &Pieces) -> bool {
    let beside = |i: usize| {
        let behind = is_one(p.word(i + 1), VALUES) && p.number(i + 2).is_none();
        behind || is_one(p.word(p.before(i)), VALUES)
    };
    let range = |i: usize, other: usize, sign: usize| {
        p.is_sign(sign, "-\u{b1}") && p.number(other).is_some() && beside(other) && p.is_whole(i)
    };
    let is = |i: usize| {
        let (b, n) = (p.before(i), i + 1);
        beside(i) || range(i, i + 2, n) || range(i, p.before(b), b)
    };
    let rough = |c: &str| {
        c.strip_prefix("RA")
            .or(c.strip_prefix("RZ"))
            .is_some_and(|n| n.starts_with(|c: char| c.is_ascii_digit()))
    };
    p.only(&[USUAL, FACES, VALUES], "-\u{b1}:=", rough) && p.each_number(is)
}

/// `1:2`, `SCALE 1/2`, `4 TIMES SIZE`, `DETAIL A 2:1`.
fn is_scale(p: &Pieces) -> bool {
    let pair = |i: usize| p.is_sign(i + 1, ":") && p.is_whole(i + 2);
    let second = |i: usize| p.is_sign(p.before(i), ":") && p.is_whole(p.before(p.before(i)));
    let named = |i: usize| {
        let b = p.before(i);
        let behind = p.word(b) == "SCALE" || p.is_sign(b, ":=") && p.word(p.before(b)) == "SCALE";
        behind || p.word(i + 1) == "TIMES" && p.word(i + 2) == "SIZE"
    };
    let has_view = p.has(VIEWS);
    let known = p.0.iter().all(|one| match one {
        Piece::Word(w) => {
            is_one(w.as_str(), SCALES) || is_one(w.as_str(), VIEWS) || has_view && w.len() == 1
        }
        Piece::Code(_) => false,
        Piece::Sign(c) => ":=-".contains(*c),
        Piece::Number(_) => true,
    });
    known && p.each_number(|i| p.is_whole(i) && pair(i) || second(i) || named(i))
}

/// `1018 STEEL`, `6061-T6 ALUMINUM`, `12 THK`, `MAKE FROM 8 MM PLATE`, `T = 12`.
fn is_material(p: &Pieces) -> bool {
    let metal = p.has(METALS);
    let grade = |c: &str| {
        !c.contains('.') && !c.starts_with(['X', 'Y', 'Z']) && metal
            || c.starts_with('T') && c.len() <= 5
    };
    let is = |i: usize| {
        let (b, n) = (p.before(i), p.past(i));
        let of = p.word(n);
        let is_t = p.is_sign(b, "=") && p.word(p.before(b)) == "T";
        let thick = is_one(of, THICK) || is_one(p.word(b), THICK) || is_t;
        let long = p.is_whole(i) && p.number(i).is_some_and(|n| (3..=4).contains(&n.len()));
        let temper = p.is_sign(i + 1, "-")
            && matches!(p.0.get(i + 2), Some(Piece::Code(c)) if c.starts_with('T'));
        let steel = p
            .number(i)
            .is_some_and(|n| n.starts_with("1.") && n.len() == 6);
        let coded = long && (metal || temper) || steel && p.has("MATERIAL MATL WERKSTOFF");
        thick || coded || is_one(of, STOCK) || is_one(of, METALS)
    };
    p.only(&[USUAL, METALS, THICK, STOCK, MATERIAL], "-=:\"#", grade) && p.each_number(is)
}

/// `±0.2`, `.XXX ±.005`, `+0.1/-0.05`, `ANGLES ±1°`.
fn is_tolerance(p: &Pieces) -> bool {
    let signs = |to: usize, some: &str| (0..to).any(|j| p.is_sign(j, some));
    let is = |i: usize| {
        let b = p.before(i);
        let places = p.is_whole(i) && is_one(p.word(i + 1), "PLACE PLACES DECIMAL DECIMALS");
        // Of 62 -0.1 the 62 is a length, and +62 alone can be one too.
        let plus = p.is_sign(b, "+") && signs(p.0.len(), "-");
        let minus = p.is_sign(b, "-") && signs(b, "+±");
        p.is_sign(b, "±") || plus || minus || places
    };
    p.only(&[USUAL, TOLERANCES], "±+-/°'\"=:", |_| false) && p.each_number(is)
}

/// `ISO 2768-M`, `DIN 332`, `ASME Y14.5-2018`.
fn is_standard(p: &Pieces) -> bool {
    let is_name = |i: usize| is_one(p.word(i), STANDARDS) || p.word(i) == "STD";
    let named = |i: usize| {
        let (b, c) = (p.before(i), p.before(p.before(i)));
        let joined = p.is_sign(b, "-:") && (is_name(c) || p.number(c).is_some());
        p.is_whole(i) && (is_name(b) || joined)
    };
    let code = |c: &str| {
        let plain = !c.starts_with(['X', 'Z']);
        plain && (!c.starts_with('Y') || c.starts_with("Y14"))
    };
    p.has(STANDARDS)
        && p.only(&[USUAL, STANDARDS, BY_STANDARD], "-/:", code)
        && p.each_number(named)
}

/// `SHEET 1 OF 2`, `REV 3`, `DWG NO 12345`, `H1234`.
fn is_numbered(p: &Pieces) -> bool {
    let of = |i: usize| p.is_whole(i) && p.word(i + 1) == "OF" && p.is_whole(i + 2);
    let last = |i: usize| p.word(p.before(i)) == "OF" && p.is_whole(p.before(p.before(i)));
    let named = |i: usize| {
        let b = p.before(i);
        let c = if p.is_sign(b, ":#-") { p.before(b) } else { b };
        let more = p.is_sign(b, "-") && p.number(c).is_some();
        p.is_whole(i) && (more || is_one(p.word(c), NUMBERED))
    };
    // One letter and four digits are the number of a drawing; X and Y can be places.
    let long = |c: &str| {
        c.len() == 5
            && c[1..].chars().all(|c| c.is_ascii_digit())
            && !c.starts_with(['X', 'Y', 'Z'])
    };
    let alone = matches!(p.0.as_slice(), [Piece::Code(c)] if c.is_ascii() && long(c));
    let behind_a_name = p.has(NUMBERED)
        && p.only(&[NUMBERED, "OF SEE"], ":#-", |c| {
            !c.contains('.') && !c.starts_with(['X', 'Y', 'Z'])
        });
    let pages = p.only(&["OF"], "", |_| false);
    alone || (behind_a_name || pages) && p.each_number(|i| of(i) || last(i) || named(i))
}

/// `SIZE A3`.
fn is_paper(p: &Pieces) -> bool {
    let size = |c: &str| ["A0", "A1", "A2", "A3", "A4"].contains(&c);
    let named = p.has("SIZE FORMAT PAPER SHEET");
    named && p.only(&["SIZE FORMAT PAPER SHEET"], ":", size) && p.each_number(|_| false)
}

/// `2026-05-17`, `12/29/26`, `DATE: 29 DEC 2026`. 40-50-60 is none.
fn is_date(text: &str) -> bool {
    let up = text.to_uppercase();
    let lead = ["DATE", "DATUM", "DRAWN", "CHECKED", "APPROVED", "ISSUED"];
    let own = lead.iter().find_map(|w| up.strip_prefix(w)).unwrap_or(&up);
    let own = own.trim_start_matches([':', '.', ' ']);
    let parts: Vec<&str> = own
        .split(['-', '/', '.', ' ', ','])
        .filter(|w| !w.is_empty())
        .collect();
    let [a, b, c] = parts[..] else {
        return false;
    };
    let number = |w: &str| w.parse::<u32>().ok().filter(|_| w.len() <= 2);
    let day = |w: &str| number(w).is_some_and(|n| (1..=31).contains(&n));
    let year = |w: &str| {
        w.len() == 4 && (w.starts_with("19") || w.starts_with("20")) && w.parse::<u32>().is_ok()
    };
    let month = |w: &str| is_one(w, MONTHS);
    if month(a) || month(b) {
        let other = if month(a) { b } else { a };
        return day(other) && (year(c) || number(c).is_some());
    }
    let signs: Vec<char> = own.chars().filter(|c| !c.is_ascii_digit()).collect();
    let same = signs.len() == 2 && signs[0] == signs[1] && "-/.".contains(signs[0]);
    let pair = |p: &str, q: &str| {
        day(p) && day(q) && [p, q].iter().any(|w| number(w).is_some_and(|n| n <= 12))
    };
    same && (year(a) && pair(b, c)
        || pair(a, b) && (year(c) || c.len() == 2 && number(c).is_some()))
}
