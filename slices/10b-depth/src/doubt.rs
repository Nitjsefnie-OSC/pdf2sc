//! What this slice can be in doubt about, as data: no sentence, so that no code steers by words.
//! Provenance: original code. The cases follow docs/decisions/317-features-slice.md.

#[derive(Clone, Debug, PartialEq)]
pub enum Doubt {
    /// No word and no view says how deep it is: it goes through. Rule 28 of docs/standards/RULES.md.
    ThroughAssumed,
    /// Only lines say where it ends, and no number: the depth is taken from the drawing.
    FromDrawing,
    /// The words and a view say different depths: open.
    WordsAndView { view: usize },
    /// Two views show different depths: open.
    ViewsDiffer,
    /// The words say that it ends in the part, and nothing says where: open.
    BlindWithoutDepth,
    /// A counterbore or spotface without a depth: rule 26 of RULES.md. A view may give one; it says "check this" in any case.
    MouthWithoutDepth,
    /// A countersink with no angle, or no size that an angle could give a depth from: open.
    ConeWithoutAngle,
    /// The note gives the depth of the thread and none for the hole: rule 185 of RULES.md.
    ThreadDepthOnly,
    /// The walls that a view shows begin at no face of the part: open.
    BeginsNowhere { view: usize },
    /// The hole goes by the depth of its words, which is that of the part: it goes through. A drawing hardly says a depth then
    /// (docs/decisions/188-asked-in-solidcraft.md).
    AsDeepAsPart,
    /// The words say more than the part has there: one of the two numbers is wrong. Open.
    DeeperThanPart,
    /// The words themselves differ, or say a depth and THRU: open.
    WordsDiffer,
    /// The depth names no unit, and the note goes by the other one than the sheet. That of the sheet is taken.
    DepthUnit { reading: usize },
    /// It is a fraction without a sign on a sheet in mm: taken in inches, unless a view shows it in mm (as before).
    DepthByFraction { reading: usize },
    /// The note for all holes that gives it says more than that, or holds for some of them only: it may not mean this one.
    NotForAll { reading: usize },
    /// The depth names no unit, and the size before it has its own sign, so both units can be meant: open (docs/decisions/301-unit-kinds.md).
    DepthUnitOpen { reading: usize },
    /// No word gives a depth, and this view shows hidden lines and none of this feature: open
    /// (docs/decisions/201-always-a-file.md, as the next one).
    NotInView { view: usize },
    /// No word at the feature gives a depth, and a text that is at no feature speaks of one: open.
    DepthElsewhere { reading: usize },
    /// Where the feature is, the part has no material, or several pieces of it.
    NoMaterial,
}
