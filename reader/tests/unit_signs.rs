//! What the sheets that name their unit would say without that word (#187): never the other unit. And how many
//! signs name a unit that this library does not have. Original code.

mod common;

use common::drawn::{length, sizes_of};
use common::{text, with};
use pdf2sc_reader::Drawing;
use pdf2sc_reader::sizes::{Says, Size, Sure, Unit, sheet_facts, unit_that_fits};
use std::path::{Path, PathBuf};

fn pdfs(folder: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).expect("a folder") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            pdfs(&path, out);
        } else if path.extension().is_some_and(|e| e == "pdf") {
            out.push(path);
        }
    }
}

#[test]
fn no_sheet_speaks_for_the_other_unit() {
    let mut all = Vec::new();
    pdfs(Path::new("../tests"), &mut all);
    let (mut right, mut open) = (0, 0);
    for path in all {
        let drawing = Drawing::open(std::fs::read(&path).expect("a file")).expect("a PDF");
        let page = drawing.read(0).expect("a page");
        let Ok(mut sizes) = page.sizes() else {
            continue;
        };
        let Some(unit) = sizes.unit else {
            continue;
        };
        // Without what names the unit.
        sizes.marks = Default::default();
        sizes.general.unit = None;
        let says = page.unit_signs(&sizes).says();
        let other = match unit {
            Unit::Mm => Unit::Inch,
            Unit::Inch => Unit::Mm,
        };
        assert_ne!(says, Says::Likely(other), "{}", path.display());
        if says == Says::Likely(unit) {
            right += 1;
        } else {
            open += 1;
        }
    }
    println!("right {right}, too few or not agreed {open}, wrong 0");
    assert!(right > 5, "{right}");
}

// At 1:2, one inch is 36 points. At 2:1, 12.5 mm are 70.87 points.
const INCHES: [(&str, f64); 3] = [("4.50", 162.0), ("2.50", 90.0), ("1.25", 45.0)];
const MM: [(&str, f64); 3] = [("22.5", 127.56), ("12.5", 70.87), ("7.5", 42.52)];
const TORQUE: &str = "TIGHTEN SCREWS TO 25 POUND-INCHES";
const PLATING: &str = "PLATING THICKNESS 0.005 MILLIMETERS";

/// The units that a sheet with these sizes and notes names, how sure that is, and the unit that fits.
fn unit(rows: [(&str, f64); 3], notes: &[&str]) -> (Vec<Unit>, Sure, Option<Unit>) {
    let rows = rows.iter().enumerate();
    let rows = rows.map(|(i, (n, long))| length(n, 60.0, 340.0 - 60.0 * i as f64, *long));
    let notes = notes.iter().enumerate();
    let notes = notes.map(|(i, n)| text(n, 60.0, 80.0 - 12.0 * i as f64));
    let page = with(&rows.chain(notes).collect::<String>()).read().unwrap();
    let sizes = page.sizes().unwrap();
    let fits = unit_that_fits(&page, &sizes).and_then(|f| f.value);
    let sure = sheet_facts(&page, &sizes).unit.sure;
    (sizes.units.clone(), sure, fits.map(|v| v.unit))
}

/// #46: a note that gives the unit of one thing, as a film in mm, is not the unit of a sheet that has a word for the other one
/// too, and a general tolerance in inches is against each word for mm.
#[test]
fn what_speaks_for_the_other_unit_takes_the_word_its_certainty() {
    const FILM: &str = "FILM THICKNESS IN MM: 0.02 TO 0.05";
    const GENERAL: &str = "TOLERANCES \\2610.005 INCHES";
    for notes in [
        [GENERAL, FILM],
        [GENERAL, "ALL DIMENSIONS IN MM"],
        ["TOLERANCES \\2610.005 IN", FILM],
        ["PLATING THICKNESS 0.0002 INCHES", FILM],
        [TORQUE, FILM],
        ["FOR 2 INCHES PIPE", FILM],
        [TORQUE, "SCREW SIZES IN MM"],
        ["TOLERANCES \\2610.005 IN", "SCREW SIZES IN MM"],
        [TORQUE, "BALANCE TO 5 GRAM-MILLIMETERS"],
        [TORQUE, "DRILL \\3305 MILLIMETERS"],
    ] {
        let both = vec![Unit::Mm, Unit::Inch];
        let wanted = (both, Sure::Asked, Some(Unit::Inch));
        assert_eq!(unit(INCHES, &notes), wanted, "{notes:?}");
    }
    for notes in [
        ["PIPE SIZES IN INCHES", PLATING],
        ["PIPE SIZES: IN", PLATING],
        ["DRILL \\330.5 INCHES", PLATING],
    ] {
        let (units, sure, fits) = unit(MM, &notes);
        let both = vec![Unit::Mm, Unit::Inch];
        assert_eq!((units, sure), (both, Sure::Asked), "{notes:?}");
        // A drill with inches of its own leaves it a question.
        assert_ne!(fits, Some(Unit::Inch), "{notes:?}");
    }
    // A note that is broken into two lines: the unit stands alone in its text.
    for notes in [
        [TORQUE, "3. SCREW SIZES ARE IN", "MILLIMETERS."],
        [TORQUE, "SCREW SIZES ARE IN:", "MILLIMETERS"],
        [TORQUE, "FILM THICKNESS IN", "MM"],
        [TORQUE, "3. PLATING THICKNESS 0.005", "MILLIMETERS."],
        [TORQUE, "SCREW SIZES:", "MILLIMETERS."],
        [TORQUE, "SCREW THREADS ARE", "METRIC"],
    ] {
        let both = vec![Unit::Mm, Unit::Inch];
        let wanted = (both, Sure::Asked, Some(Unit::Inch));
        assert_eq!(unit(INCHES, &notes), wanted, "{notes:?}");
    }
    for notes in [
        ["PIPE SIZES ARE IN", "INCHES", PLATING],
        ["PIPE SIZES ARE IN", "INCHES UNLESS NOTED", PLATING],
        ["SHIM THICKNESS 0.002", "INCHES.", PLATING],
        ["TIGHTEN SCREWS TO 25 POUND-", "INCHES.", PLATING],
    ] {
        let (units, sure, fits) = unit(MM, &notes);
        let both = vec![Unit::Mm, Unit::Inch];
        assert_eq!((units, sure), (both, Sure::Asked), "{notes:?}");
        assert_ne!(fits, Some(Unit::Inch), "{notes:?}");
    }
    for notes in [
        [
            "DIMENSIONS ARE IN",
            "INCHES UNLESS OTHERWISE SPECIFIED",
            PLATING,
        ],
        ["CUT TO 2.5 IN", "INCHES UNLESS NOTED", PLATING],
        ["DIMENSIONS ARE IN", "INCHES.", PLATING],
        ["UNITS:", "INCHES", PLATING],
        ["DIMENSIONS \\(", "INCHES\\)", PLATING],
        ["DEBURR", "1. INCHES", PLATING],
    ] {
        let (units, sure, _) = unit(INCHES, &notes);
        assert_eq!((units, sure), (vec![Unit::Inch], Sure::Sure), "{notes:?}");
    }
    // What is said for the whole sheet is not in doubt by an amount.
    for notes in [
        ["ALL DIMENSIONS IN INCHES", PLATING],
        ["INCHES UNLESS NOTED", PLATING],
        ["ALL DIMENSIONS IN INCHES", GENERAL],
        ["DIMENSIONS ARE IN INCHES", "TOLERANCES \\2610.1 MM"],
    ] {
        let (units, sure, _) = unit(INCHES, &notes);
        assert_eq!((units, sure), (vec![Unit::Inch], Sure::Sure), "{notes:?}");
    }
    for note in [
        "DIMENSIONS ARE IN MM",
        "UNITS: MM",
        "MILLIMETERS UNLESS NOTED",
    ] {
        let (units, sure, _) = unit(MM, &[note, TORQUE]);
        assert_eq!((units, sure), (vec![Unit::Mm], Sure::Sure), "{note}");
    }
}

/// The note in two or three lines, broken at each of its blanks, and whole.
fn broken(note: &str) -> Vec<Vec<String>> {
    let words: Vec<&str> = note.split(' ').collect();
    let mut all = Vec::new();
    for i in 0..words.len() {
        for j in i..words.len() {
            let parts = [&words[..i], &words[i..j], &words[j..]];
            let parts = parts.iter().filter(|part| !part.is_empty());
            all.push(parts.map(|part| part.join(" ")).collect());
        }
    }
    all
}

/// #46: where a note is broken says nothing about what its unit is said of. Beside an amount in the other unit, the unit of one
/// thing is never that of the sheet without a mark, and the note of the sheet never gives the other unit.
#[test]
fn a_note_can_be_broken_at_each_of_its_words() {
    const BOTH: [Unit; 2] = [Unit::Mm, Unit::Inch];
    let ways = [
        (INCHES, TORQUE, "MILLIMETERS"),
        (INCHES, TORQUE, "\\(MM\\)"),
        (MM, PLATING, "INCHES"),
        (MM, PLATING, "\\(INCHES\\)"),
    ];
    for (rows, other, word) in ways {
        // No list knows a GRUBBLE.
        for note in [
            "3. PLATING THICKNESS 0.005 @.",
            "SCREW SIZES ARE IN @.",
            "SCREW SIZES : @",
            "GRUBBLE WIDTHS ARE @",
            "GRUBBLE WIDTH IS 0.25 @, THEN POLISH.",
            "COAT 0.005 @ AND POLISH",
        ] {
            for lines in broken(&note.replace('@', word)) {
                let mut notes = vec![other];
                notes.extend(lines.iter().map(String::as_str));
                let (units, sure, _) = unit(rows, &notes);
                assert_ne!(sure, Sure::Sure, "{notes:?}");
                let is_cut = lines.iter().skip(1).any(|line| line.starts_with(word));
                // (MM). with a point is not read as a unit.
                if is_cut && !word.contains("MM") {
                    assert_eq!((units, sure), (BOTH.into(), Sure::Asked), "{notes:?}");
                }
            }
        }
    }
    for (rows, other, word, own) in [
        (MM, TORQUE, "MILLIMETERS", Unit::Mm),
        (INCHES, PLATING, "INCHES", Unit::Inch),
    ] {
        for note in [
            "3. DIMENSIONS ARE IN @ UNLESS NOTED.",
            "ALL DIMENSIONS IN @.",
            "UNITS: @",
        ] {
            for lines in broken(&note.replace('@', word)) {
                let mut notes = vec![other];
                notes.extend(lines.iter().map(String::as_str));
                let (units, sure, _) = unit(rows, &notes);
                // The line with the name has the unit too, or waits for it.
                let is_kept = lines.iter().any(|line| {
                    let is_due = line.contains(word) || line.ends_with([':', 'N']);
                    is_due && ["DIMENSIONS", "UNITS"].iter().any(|n| line.contains(n))
                });
                if is_kept {
                    assert_eq!((units, sure), (vec![own], Sure::Sure), "{notes:?}");
                } else {
                    assert!(units.contains(&own), "{notes:?}: {units:?}");
                }
            }
        }
    }
}

/// #46: one foot mark among many sizes can be a slip of the pen or the minutes of an angle.
#[test]
fn one_foot_mark_among_many_sizes_is_not_the_unit() {
    let sheet = |numbers: &[&str]| {
        let row = |(i, n): (usize, &&str)| length(n, 60.0, 100.0 + 50.0 * i as f64, 200.0);
        let rows: String = numbers.iter().enumerate().map(row).collect();
        sizes_of(&with(&rows))
    };
    let many = sheet(&["100", "110", "120", "130", "5'"]);
    assert_eq!((many.foreign, many.unit), (None, None));
    let of_feet: Vec<_> = many.sizes.iter().filter(|s| s.text.contains('5')).collect();
    let is_open = |s: &&Size| s.value.is_none() || !s.doubts.is_empty();
    assert!(of_feet.iter().all(is_open), "{of_feet:#?}");
    let is_said = many.left.iter().any(|l| l.text.contains("5'"));
    assert!(!of_feet.is_empty() || is_said, "{many:#?}");
    let enough: [&[&str]; 2] = [&["100", "110", "5'"], &["5'", "6'", "100", "110", "120"]];
    for numbers in enough {
        assert_eq!(sheet(numbers).foreign, Some("feet"), "{numbers:?}");
    }
}
