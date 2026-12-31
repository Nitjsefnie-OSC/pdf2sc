//! Fault-catching tests for slice 3 (texts, #328). Every drawing is made up and its right answer is worked out by hand.
//! Provenance: original code.

mod common;

use common::page::{blank, dim, line, one, rect, scaled, text, text_wide};
use pdf2sc_reader::sizes::{About, Doubt, Kind, Why};

/// `title.rs` (`title_of`, line 334): a numbered note `1. REVISION: B` outside any title block or revision table.
///
/// Hand-worked answer:
/// - Because the note is not in a revision table, its colon field sets `title.revision == Some("B")`.
#[test]
fn numbered_note_with_revision_sets_title_revision() {
    let mut page = blank();
    text(&mut page, "1. REVISION: B", [60.0, 200.0], 10.0);

    let sizes = page.sizes().unwrap();
    assert_eq!(
        sizes.title.revision.text.as_deref(),
        Some("B"),
        "{:#?}",
        sizes.title
    );
}

/// `apart.rs` (`in_gap`, line 37):
/// - `"6.25 3.75"` (height 10, width 50 at `[100, 200]`) with real vertical dimension lines (20 pt > 0.8 * 10 = 8 pt)
///   above and below each number, slightly tilted by 0.02 pt (< 0.05 * em) and offset by 0.05 pt (< 0.1 * em): splits
///   into the two sizes `"6.25"` and `"3.75"`.
/// - `"25 000"` (a single space-grouped number, not two dimensions) with tiny 3 pt (< 0.8 * 10) ticks above and below
///   each group: MUST NOT split into a `"25"` or `"000"` size.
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
    text_wide(&mut short_ticks, "25 000", [100.0, 200.0], 36.0, 10.0);
    for x in [105.6, 127.7] {
        line(&mut short_ticks, [x, 189.0], [x, 192.0]);
        line(&mut short_ticks, [x, 202.0], [x, 205.0]);
    }
    let sizes = short_ticks.sizes().unwrap();
    assert!(
        !sizes
            .sizes
            .iter()
            .any(|s| s.text == "25" || s.text == "000"),
        "3 pt ticks must not split '25 000' into separate sizes: {:#?}",
        sizes.sizes
    );
}

/// `callouts.rs` (`Callouts::word`, line 143): a cutting word (`REAMED` / `DRILL`) near a plain number.
///
/// Hand-worked answer:
/// - `REAMED` directly above `.375` joins into a diameter (`Ø.375`, `value == Some(0.375)`), even when an unrelated
///   non-digit word `STEEL` stands beside `REAMED`.
/// - `DRILL` with `.500` placed diagonally away (neither below nor beside) must NOT turn `.500` into a diameter.
#[test]
fn cutting_word_joins_plain_number_below_it() {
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

/// `level.rs` (`Rows::is_free`, line 169): two separate sized rows stacked with their one-sided limits aligned in x:
/// - Top row: `"25 +.01"` (size 25 with its own upper limit `+.01` starting near x = 116).
/// - Bottom row (12 pt below): `"10"` followed 8.8 pt later (`0.6 * em <= 8.8 < 1.2 * em`, separate runs) by `"-.02"`
///   right under `"+.01"`.
///
/// Hand-worked answer:
/// - `+.01` belongs to `25` and `-.02` belongs to `10`. Neither `25` nor `10` has a bilateral `+.01 / -.02` tolerance,
///   and neither should be offered the combined pair `+.01 -.02`.
#[test]
fn limit_preceded_by_a_size_on_its_own_row_is_not_stolen_by_row_above() {
    let mut page = scaled();
    text(&mut page, "25 +.01", [100.0, 200.0], 10.0);
    // Bottom row (12 pt below): "10" at x = 96..107.2, gap 8.8 pt (< 12 = 1.2 * em), then "-.02" aligned under "+.01".
    text(&mut page, "10", [96.0, 212.0], 10.0);
    text(&mut page, "-.02", [116.0, 212.0], 10.0);

    let sizes = page.sizes().unwrap();
    let has_combined = |s: &pdf2sc_reader::sizes::Size| {
        let bilateral = s
            .tolerance
            .is_some_and(|t| (t.upper - 0.01).abs() < 1e-6 && (t.lower + 0.02).abs() < 1e-6);
        let offered = s.doubts.iter().any(|d| match d {
            Doubt::NearBoth(t) => t.contains("+.01") && t.contains("-.02"),
            Doubt::MaybeLimits(all) => {
                all.iter().any(|l| l.contains("+.01")) && all.iter().any(|l| l.contains("-.02"))
            }
            _ => false,
        });
        bilateral || offered
    };
    for wanted in [25.0, 10.0] {
        let size = sizes
            .sizes
            .iter()
            .find(|s| s.value == Some(wanted))
            .unwrap_or_else(|| panic!("missing size {wanted}: {:#?}", sizes.sizes));
        assert!(
            !has_combined(size),
            "size {wanted} must not get or be offered combined +.01/-.02: {size:#?}"
        );
    }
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

/// `phrases.rs` (`sheet_number`, line 120): a title block with a 4-sided cell `[460, 330]..[580, 380]` holding
/// `"SHEET"` and `"1/2"` (no word `SCALE` anywhere on the sheet).
///
/// Hand-worked answer:
/// - `"1/2"` in the `SHEET` cell is sheet 1 of 2, NOT a drawing scale (`scale.said == None`).
#[test]
fn slash_pair_in_sheet_cell_is_not_taken_as_drawing_scale() {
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
    text(&mut page, "SHEET", [470.0, 350.0], 10.0);
    text(&mut page, "1/2", [470.0, 370.0], 10.0);

    let sizes = page.sizes().unwrap();
    assert_eq!(
        sizes.scale.said, None,
        "1/2 inside SHEET cell must not be a scale: {:?}",
        sizes.scale
    );
}
