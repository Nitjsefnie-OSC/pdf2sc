//! Fault-catching tests for slice 3 (texts, #328). Every drawing is made up and its right answer is worked out by hand.
//! Provenance: original code.

mod common;

use common::page::{blank, dim, line, one, rect, scaled, text, text_wide};
use pdf2sc_reader::sizes::{About, Kind, Why};

/// `title.rs` (`title_of`): a title block in the bottom-right corner (`x = 320..580, y = 260..380`) with a revision-table
/// header (`REV`, `DESCRIPTION`, `DATE` at `y = 276`) at its top, plus a numbered note `1. REVISION: B` outside the block.
/// - Cell `[320, 285]..[440, 315]` holds `MATERIAL` above `ALUMINUM` (neither on a revision row).
/// - Cell `[320, 315]..[580, 345]` holds `DWG NO: 12345` (not on a revision row).
/// - Cell `[440, 345]..[580, 380]` holds `MATERIAL` at `y = 358` (not on a revision row) above `BRASS` at `y = 372` ON a
///   revision row (`A` at `x = 330, y = 372`).
///
/// Hand-worked answer:
/// - Non-revision title values count: `material == Some("ALUMINUM")`, `drawing_number == Some("12345")`,
///   `revision == Some("B")`.
/// - The revision-row value `BRASS` does NOT count (so it neither replaces nor conflicts with `ALUMINUM`).
#[test]
fn title_block_ignores_revision_rows_and_keeps_normal_values() {
    let mut page = scaled();
    // Title block grid in bottom-right corner: x = 320..580, y = 260..380.
    rect(&mut page, 320.0, 260.0, 580.0, 380.0);
    for y in [285.0, 315.0, 345.0] {
        line(&mut page, [320.0, y], [580.0, y]);
    }
    line(&mut page, [440.0, 285.0], [440.0, 315.0]);
    line(&mut page, [440.0, 345.0], [440.0, 380.0]);

    // Revision table header row across the top of the title block (3 HEAD words including REV).
    text(&mut page, "REV", [330.0, 276.0], 10.0);
    text(&mut page, "DESCRIPTION", [400.0, 276.0], 10.0);
    text(&mut page, "DATE", [520.0, 276.0], 10.0);

    // Normal title-block fields (neither row has a revision mark/date).
    text(&mut page, "MATERIAL", [330.0, 297.0], 10.0);
    text(&mut page, "ALUMINUM", [330.0, 311.0], 10.0);
    text(&mut page, "DWG NO: 12345", [330.0, 334.0], 10.0);

    // Revision row at y = 372 with mark "A": "BRASS" is on the revision row while its label "MATERIAL" above it is not.
    text(&mut page, "A", [330.0, 372.0], 10.0);
    text(&mut page, "MATERIAL", [450.0, 358.0], 10.0);
    text(&mut page, "BRASS", [450.0, 372.0], 10.0);

    // Note outside the title block with a colon field (not on a revision row).
    text(&mut page, "1. REVISION: B", [60.0, 200.0], 10.0);

    let sizes = page.sizes().unwrap();
    assert_eq!(
        sizes.title.material.text.as_deref(),
        Some("ALUMINUM"),
        "{:#?}",
        sizes.title
    );
    assert_eq!(
        sizes.title.drawing_number.text.as_deref(),
        Some("12345"),
        "{:#?}",
        sizes.title
    );
    assert_eq!(
        sizes.title.revision.text.as_deref(),
        Some("B"),
        "{:#?}",
        sizes.title
    );
}

/// `apart.rs` (`in_gap`): a single text `"6.25 3.75"` (height 10, width 50 at `[100, 200]`, so the two numbers are
/// centered near x = 112 and x = 138).
///
/// Hand-worked answer:
/// - With real vertical dimension lines (20 pt > 0.8 * 10 = 8 pt) ending below the baseline (`y = 199.5..220`, slightly
///   above baseline within 0.1 * em) and starting above the letters (`y = 172..192`, above `200 - 6`), slightly tilted by
///   0.02 pt (< 0.05 * em) and offset by 0.05 pt (< 0.1 * em): `"6.25 3.75"` splits into two sizes `"6.25"` and `"3.75"`.
/// - With tiny 3 pt (< 0.8 * 10) ticks above and below each number: MUST NOT split.
/// - With upper lines that start mid-height (`y = 177..197`, inside the text instead of above `y = 194`): MUST NOT split.
#[test]
fn joined_numbers_split_only_in_gaps_of_real_vertical_lines() {
    let mut split = scaled();
    text_wide(&mut split, "6.25 3.75", [100.0, 200.0], 50.0, 10.0);
    for x in [112.0, 138.0] {
        // Upper piece above text (y = 172..192, length 20, tilt 0.02) and lower piece (y = 199.5..220, offset 0.05).
        line(&mut split, [x, 172.0], [x + 0.02, 192.0]);
        line(&mut split, [x + 0.05, 199.5], [x + 0.05, 220.0]);
    }
    let sizes = split.sizes().unwrap();
    assert_eq!(one(&sizes, "6.25").value, Some(6.25));
    assert_eq!(one(&sizes, "3.75").value, Some(3.75));

    let mut short_ticks = scaled();
    text_wide(&mut short_ticks, "6.25 3.75", [100.0, 200.0], 50.0, 10.0);
    for x in [112.0, 138.0] {
        line(&mut short_ticks, [x, 189.0], [x, 192.0]);
        line(&mut short_ticks, [x, 202.0], [x, 205.0]);
    }
    let sizes = short_ticks.sizes().unwrap();
    assert!(
        !sizes
            .sizes
            .iter()
            .any(|s| s.text == "6.25" || s.text == "3.75"),
        "3 pt ticks must not split 6.25 3.75: {:#?}",
        sizes.sizes
    );

    let mut mid_height = scaled();
    text_wide(&mut mid_height, "6.25 3.75", [100.0, 200.0], 50.0, 10.0);
    for x in [112.0, 138.0] {
        line(&mut mid_height, [x, 177.0], [x, 197.0]);
        line(&mut mid_height, [x, 202.0], [x, 222.0]);
    }
    let sizes = mid_height.sizes().unwrap();
    assert!(
        !sizes
            .sizes
            .iter()
            .any(|s| s.text == "6.25" || s.text == "3.75"),
        "lines cutting into text must not split 6.25 3.75: {:#?}",
        sizes.sizes
    );
}

/// `callouts.rs` (`Callouts::word`): a cutting word (`REAMED` / `DRILL`) near a plain number.
///
/// Hand-worked answer:
/// - `REAMED` directly above `.375` (same height 10) joins into a diameter (`Ø.375`, `value == Some(0.375)`), even when
///   an unrelated non-digit word `STEEL` stands beside `REAMED` (non-digit text must not spoil the unique host).
/// - `DRILL` (height 10) above `.500` of a different height (15) must NOT turn `.500` into a diameter.
/// - `DRILL` (height 10) with `.500` (height 10) placed diagonally away (not below or beside) must NOT turn `.500` into a
///   diameter.
#[test]
fn cutting_word_joins_only_a_same_size_number_below_or_beside_it() {
    let mut joined = scaled();
    text(&mut joined, "REAMED", [200.0, 200.0], 10.0);
    text(&mut joined, ".375", [205.0, 212.0], 10.0);
    // Non-digit word right beside REAMED (gap = 8 pt -> separate run, within 2 * em).
    text(&mut joined, "STEEL", [242.0, 200.0], 10.0);
    let sizes = joined.sizes().unwrap();
    let hole = one(&sizes, "Ø.375");
    assert_eq!(
        (hole.kind, hole.value),
        (Kind::Diameter, Some(0.375)),
        "{hole:?}"
    );

    let mut wrong_height = scaled();
    text(&mut wrong_height, "DRILL", [200.0, 200.0], 10.0);
    text(&mut wrong_height, ".500", [200.0, 214.0], 15.0);
    let sizes = wrong_height.sizes().unwrap();
    assert!(
        !sizes
            .sizes
            .iter()
            .any(|s| s.kind == Kind::Diameter && s.value == Some(0.5)),
        "different font height must not join with DRILL: {:#?}",
        sizes.sizes
    );

    let mut diagonal = scaled();
    text(&mut diagonal, "DRILL", [200.0, 200.0], 10.0);
    // Diagonally offset: y = 212 (1.2 * em below) and x = 245 (no horizontal overlap with DRILL [200..228], within 2 * em).
    text(&mut diagonal, ".500", [245.0, 212.0], 10.0);
    let sizes = diagonal.sizes().unwrap();
    assert!(
        !sizes
            .sizes
            .iter()
            .any(|s| s.kind == Kind::Diameter && s.value == Some(0.5)),
        "diagonally offset number must not join with DRILL: {:#?}",
        sizes.sizes
    );
}

/// `level.rs` (`Rows::is_free`): two stacked rows where the top row is `"+.01 MAX"` (a limit with a word behind it) and
/// the bottom row has `"10"` followed 8.8 pt later (`0.6 * em <= 8.8 < 1.2 * em`, so separate runs) by `"-.02"`, aligned
/// right under `"+.01"`.
///
/// Hand-worked answer:
/// - Because `"-.02"` has `"10"` right before it on its own row, `"-.02"` is NOT a free limit, so `level::cut` must NOT
///   split `"+.01 MAX"` to pair `"+.01"` with `"-.02"`; therefore `"10"` must NOT receive a bilateral tolerance
///   `(+0.01, -0.02)`.
#[test]
fn limit_preceded_by_a_size_on_its_own_row_is_not_stolen_by_row_above() {
    let mut page = scaled();
    text(&mut page, "+.01 MAX", [120.0, 200.0], 10.0);
    // Bottom row (12 pt below): "10" at x = 100..111.2, then gap 8.8 pt (< 12 = 1.2 * em, >= 6 = 0.6 * em), then "-.02".
    text(&mut page, "10", [100.0, 212.0], 10.0);
    text(&mut page, "-.02", [120.0, 212.0], 10.0);

    let sizes = page.sizes().unwrap();
    let paired = sizes.sizes.iter().any(|s| {
        s.value == Some(10.0)
            && s.tolerance
                .is_some_and(|t| (t.upper - 0.01).abs() < 1e-6 && (t.lower + 0.02).abs() < 1e-6)
    });
    assert!(
        !paired,
        "10 must not get +.01 from '+.01 MAX' above its own -.02: {:#?}",
        sizes.sizes
    );
}

/// `marks.rs` (`stacked_scale`): `"SCALE"` followed by `"1"` above and `"2"` below with a horizontal bar between them.
///
/// Hand-worked answer:
/// - `"1"` and `"2"` are parts of the stacked scale (`Why::Scale` in `left`), NOT sizes of the part.
#[test]
fn stacked_scale_numbers_behind_scale_word_are_not_sizes() {
    let mut page = scaled();
    text(&mut page, "SCALE", [300.0, 200.0], 10.0);
    text(&mut page, "1", [338.0, 193.0], 10.0);
    text(&mut page, "2", [338.0, 207.0], 10.0);
    line(&mut page, [336.0, 197.5], [346.0, 197.5]);

    let sizes = page.sizes().unwrap();
    for n in ["1", "2"] {
        assert!(
            !sizes.sizes.iter().any(|s| s.text == n),
            "stacked scale digit {n} leaked into sizes: {:#?}",
            sizes.sizes
        );
        assert!(
            sizes
                .left
                .iter()
                .any(|l| l.text == n && l.why == Why::Scale),
            "stacked scale digit {n} should be Why::Scale: {:#?}",
            sizes.left
        );
    }
}

/// `notes.rs` (`Lists::follow`): a numbered note list (`1. DEBURR ALL`, `2. BREAK EDGES` at `x = 100`, words starting
/// near `x = 115`) with three sizes outside the list:
/// - `"Ø15"` above note 1 at `[115, 185]` (above `y`, aligned with `h.left`),
/// - `"Ø18"` well below note 2 at `[115, 255]` (`40 pt >= 2 * em` below),
/// - `"R5 TYP"` right below `"2."` at `[100, 228]` (aligned with `r.x0`, not `h.left`; has letters AND is a plain size).
///
/// Hand-worked answer:
/// - None of `"Ø15"`, `"Ø18"`, `"R5"` belongs to the note list: all three remain in `sizes.sizes`.
#[test]
fn sizes_above_below_or_under_note_number_are_not_swallowed_into_list() {
    let mut page = scaled();
    text(&mut page, "1. DEBURR ALL", [100.0, 200.0], 10.0);
    text(&mut page, "2. BREAK EDGES", [100.0, 215.0], 10.0);
    text(&mut page, "Ø15", [115.0, 185.0], 10.0);
    text(&mut page, "Ø18", [115.0, 255.0], 10.0);
    text(&mut page, "R5 TYP", [100.0, 228.0], 10.0);

    let sizes = page.sizes().unwrap();
    for expected in ["Ø15", "Ø18", "R5"] {
        assert!(
            sizes.sizes.iter().any(|s| s.text == expected),
            "{expected} was wrongly swallowed into note list: {:#?}",
            sizes.sizes
        );
    }
}

/// `notes.rs` (`led`): a thread callout `"M6"` standing directly below a numbered note list (`1. DEBURR ALL`,
/// `2. BREAK EDGES`) aligned with the note text (`x = 115`), with a plain leader line (no arrow) extending from the right
/// end of `"M6"` (`[128, 224.5]..[165, 224.5]`).
///
/// Hand-worked answer:
/// - Because the leader line ends right beside `"M6"` and runs to the right (`u > x + r.size`, `y` between `low` and
///   `high`), `led` rescues `"M6"` from the note list so it appears as a thread in `sizes.notes`.
#[test]
fn thread_callout_with_plain_right_leader_is_not_swallowed_by_note_list() {
    let mut page = scaled();
    text(&mut page, "1. DEBURR ALL", [100.0, 200.0], 10.0);
    text(&mut page, "2. BREAK EDGES", [100.0, 215.0], 10.0);
    // "M6" aligned with note words (x ~ 115, width 11.2 -> x1 = 126.2, middle y = 224.5).
    text(&mut page, "M6", [115.0, 228.0], 10.0);
    // Plain leader line (no arrow) starting right behind "M6" and extending right.
    line(&mut page, [128.0, 224.5], [165.0, 224.5]);

    let sizes = page.sizes().unwrap();
    assert!(
        sizes
            .notes
            .iter()
            .any(|n| n.about == About::Thread && n.text == "M6"),
        "M6 with a leader should stay a thread note: {:#?}",
        sizes.notes
    );
}

/// `phrases.rs` (`sheet_number`): a title block with a 4-sided cell `[460, 330]..[580, 380]` holding `"1/2"` and:
/// - Case 1: only `"SHEET"` alongside `"1/2"` -> `"1/2"` is a sheet number, NOT a drawing scale (`scale.said == None`).
/// - Case 2: `"SHEET REV"` (another title word `"REV"` alongside `"SHEET"`) and `"1/2"` -> not a pure sheet-number cell,
///   so `"1/2"` stays a scale (`scale.said == Some("1:2")`).
#[test]
fn slash_pair_in_sheet_cell_is_not_taken_as_drawing_scale() {
    let run = |cell_label: &str| {
        let mut page = blank();
        dim(&mut page, Some("100"), 60.0, 60.0, 200.0);
        dim(&mut page, Some("50"), 340.0, 60.0, 100.0);
        text(&mut page, "ALL DIMENSIONS IN MM", [60.0, 350.0], 10.0);
        // Title block box in bottom-right corner with a 4-sided cell at [460, 330]..[580, 380].
        rect(&mut page, 320.0, 260.0, 580.0, 380.0);
        line(&mut page, [320.0, 330.0], [580.0, 330.0]);
        line(&mut page, [460.0, 330.0], [460.0, 380.0]);
        text(&mut page, "TITLE: BRACKET", [330.0, 285.0], 10.0);
        text(&mut page, "MATERIAL: STEEL", [330.0, 305.0], 10.0);
        text(&mut page, "DATE: 2026-01-01", [330.0, 355.0], 10.0);
        text(&mut page, cell_label, [470.0, 350.0], 10.0);
        text(&mut page, "1/2", [470.0, 370.0], 10.0);
        page.sizes().unwrap()
    };

    let sheet_cell = run("SHEET");
    assert_eq!(
        sheet_cell.scale.said, None,
        "1/2 inside SHEET cell must not be a scale: {:?}",
        sheet_cell.scale
    );

    let mixed_cell = run("SHEET REV");
    assert_eq!(
        mixed_cell.scale.said.as_deref(),
        Some("1:2"),
        "1/2 in cell with another title word should stay a scale: {:?}",
        mixed_cell.scale
    );
}
