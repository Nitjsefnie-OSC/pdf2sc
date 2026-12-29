//! A part that is packed more than once, or by another filter than the usual one, is measured before hayro unpacks it, also
//! when hayro does so while it opens the file (#180). Original code.

mod common;

use common::{stream, with};
use flate2::{Compression, write::DeflateEncoder};
use pdf2sc_reader::{Drawing, Refusal};
use std::io::Write;

const MEGABYTE: usize = 1 << 20;

fn packed(plain: &[u8]) -> Vec<u8> {
    let mut out = DeflateEncoder::new(Vec::new(), Compression::best());
    out.write_all(plain).expect("packed");
    out.finish().expect("packed")
}

/// `head` and this many megabytes of spaces, packed once. Each piece ends at a whole byte, so that they can stand one after
/// the other.
fn with_spaces(head: &[u8], megabytes: usize) -> Vec<u8> {
    let piece = |plain: &[u8]| {
        let mut one = DeflateEncoder::new(Vec::new(), Compression::best());
        one.write_all(plain).expect("packed");
        one.flush().expect("packed");
        one.get_ref().clone()
    };
    let mut all = piece(head);
    all.extend(piece(&vec![b' '; MEGABYTE]).repeat(megabytes));
    all.extend([3, 0]); // an empty last piece
    all
}

fn spaces(megabytes: usize) -> Vec<u8> {
    with_spaces(b" ", megabytes)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect::<String>() + ">"
}

/// The rows of a picture as the predictor "none" writes them: a zero before each.
fn in_rows(plain: &[u8], wide: usize) -> Vec<u8> {
    plain
        .chunks(wide)
        .flat_map(|row| [&[0][..], row].concat())
        .collect()
}

/// A drawing with one more object, which nothing uses.
fn open(entries: &str, data: &[u8]) -> Option<Refusal> {
    let mut sheet = with("");
    let all = format!("/Filter [/ASCIIHexDecode {entries}");
    sheet.more.push(stream(&all, &hex(data)));
    Drawing::open(sheet.bytes()).err()
}

#[test]
fn a_part_that_is_packed_twice() {
    let row = "/FlateDecode /FlateDecode]";
    assert_eq!(open(row, &packed(&spaces(2))), None);
    assert_eq!(open(row, &packed(&spaces(257))), Some(Refusal::TooLong));
}

/// Each filter is work, also when little comes out.
#[test]
fn a_part_with_a_long_row_of_filters() {
    let open = |filters: usize| {
        let mut data = vec![b' '; 10];
        for _ in 0..filters {
            data = packed(&data);
        }
        open(&("/Fl ".repeat(filters) + "]"), &data)
    };
    assert_eq!(open(7), None);
    assert_eq!(open(8), Some(Refusal::Unclear));
}

/// Two entries can name the filters. When the one that comes first names an unknown one, hayro takes the other.
#[test]
fn a_part_with_both_entries_for_its_filters() {
    let open = |entries: &str, megabytes| {
        let mut sheet = with("");
        sheet
            .more
            .push(stream(entries, &hex(&packed(&spaces(megabytes)))));
        Drawing::open(sheet.bytes()).err()
    };
    for entries in [
        "/F /Unknown /Filter [/AHx /Fl /Fl]",
        "/F [/AHx /Fl /Fl] /Filter /Unknown",
        "/F [/AHx /Fl /Fl] /Filter [/AHx]",
    ] {
        assert_eq!(open(entries, 2), None, "{entries}");
        assert_eq!(open(entries, 257), Some(Refusal::TooLong), "{entries}");
    }
}

/// hayro finds such a part while it mends a file.
#[test]
fn a_part_without_a_number_and_with_several_filters() {
    let open = |begin: &str, end: &str, megabytes| {
        let mut file = with("").bytes();
        let data = hex(&packed(&spaces(megabytes)));
        let entries = format!("{begin}<< /Filter [/AHx /Fl /Fl] /Type {end}>>");
        file.extend(format!("\n{entries}\nstream\n{data}\nendstream\n").bytes());
        Drawing::open(file).err()
    };
    // The word before a sign of the dictionary can end like the one before `obj` in `endobj`.
    for (begin, end) in [("", "/Any "), ("", "/Bend"), ("end", "/Any ")] {
        assert_eq!(open(begin, end, 2), None, "{begin} {end}");
        let long = open(begin, end, 257);
        assert_eq!(long, Some(Refusal::TooLong), "{begin} {end}");
    }
}

/// While hayro mends a file it tries each `<<`, also one that stands in packed data by chance. To look at all of them can
/// take too long, and then the damage is the reason, not a part of 256 MB (#242).
#[test]
fn a_damaged_file_with_signs_of_a_dictionary_in_its_data() {
    let open = |signs: usize, damage: &str| {
        let mut sheet = with("");
        let data = "<<) ".repeat(signs) + &" ".repeat(MEGABYTE);
        sheet.more.push(stream("", &data));
        let mut file = sheet.bytes();
        file.extend(damage.bytes());
        Drawing::open(file).err().map(|why| why.to_string())
    };
    let loose = "\n<< /Any 1 >>\nstream\n20\nendstream\n";
    assert_eq!(open(1, loose), None);
    assert_eq!(open(20, ""), None);
    let why = open(20, loose).expect("refused");
    assert!(why.starts_with("it is damaged, and "), "{why}");
}

/// A predictor of the first of two filters changes what the second one gets.
#[test]
fn a_predictor_between_two_filters() {
    let twice = |megabytes| packed(&in_rows(&spaces(megabytes), 100));
    let row = |of: &str| format!("/FlateDecode /FlateDecode] /DecodeParms [null {of}]");
    let first = row("<< /Predictor 15 /Columns 100 >> null");
    assert_eq!(open(&first, &twice(2)), Some(Refusal::Unclear));
    let last = row("null << /Predictor 15 /Columns 100 >>");
    assert_eq!(open(&last, &packed(&spaces(2))), None);
    let none = row("<< /Predictor 1 >> null");
    assert_eq!(open(&none, &packed(&spaces(2))), None);
}

/// A file without a table of its objects, whose pages stand in a group of objects. hayro unpacks that to find them.
fn grouped(entries: &str, data: &str) -> Vec<u8> {
    let mut out = b"%PDF-1.7\n1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n".to_vec();
    out.extend(b"4 0 obj\n<< /Length 18 >>\nstream\n10 10 m 200 10 l S\nendstream\nendobj\n");
    let group = format!(
        "<< {entries} /N 2 /First 10 /Length {} >>\nstream\n",
        data.len()
    );
    out.extend(format!("5 0 obj\n{group}{data}\nendstream\nendobj\n").bytes());
    out.extend(b"trailer\n<< /Root 1 0 R >>\n%%EOF\n");
    out
}

/// The pages of the file and this many megabytes of blanks, packed.
fn pages(megabytes: usize) -> Vec<u8> {
    let kids = "<< /Type /Pages /Kids [3 0 R] /Count 1 >> ";
    let page = "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 600 400] /Contents 4 0 R >>";
    let all = format!("2 0 3 {:<3} {kids}{page}", kids.len());
    with_spaces(all.as_bytes(), megabytes)
}

/// What the file is refused for, or how many lines its page has.
fn lines(file: Vec<u8>) -> Result<usize, Refusal> {
    Drawing::open(file)?.read(0).map(|page| page.lines.len())
}

#[test]
fn a_group_of_objects_is_measured_before_the_file_is_opened() {
    let once = |megabytes| {
        let entries = "/Type /ObjStm /Filter [/AHx /Fl]";
        lines(grouped(entries, &hex(&pages(megabytes))))
    };
    assert_eq!(once(1), Ok(1));
    assert_eq!(once(257), Err(Refusal::TooLong));
    let twice = |megabytes| {
        let entries = "/Type /ObjStm /Filter [/AHx /Fl /FlateDecode]";
        lines(grouped(entries, &hex(&packed(&pages(megabytes)))))
    };
    assert_eq!(twice(1), Ok(1));
    assert_eq!(twice(257), Err(Refusal::TooLong));
}

/// hayro takes the objects that it could unpack, as if these were all (#242).
#[test]
fn a_group_of_objects_that_is_damaged_is_said() {
    let page = |data: &[u8]| {
        let file = grouped("/Type /ObjStm /Filter [/AHx /Fl]", &hex(data));
        let page = Drawing::open(file).and_then(|d| d.read(0));
        page.map(|page| (page.lines.len(), page.damaged))
    };
    let all = pages(1);
    assert_eq!(page(&all), Ok((1, false)));
    assert_eq!(page(&all[..all.len() - 2]), Ok((1, true)), "cut off");
    let broken = [&all[..all.len() - 2], &[0xff]].concat();
    assert_eq!(page(&broken), Ok((1, true)), "broken");
    // Another part of the file is none of the page.
    let mut other = grouped("/Type /ObjStm /Filter [/AHx /Fl]", &hex(&all));
    let cut = hex(&all[..all.len() - 2]);
    other.extend(format!("7 0 obj\n{}\nendobj\n", stream("/Filter [/AHx /Fl]", &cut)).bytes());
    let other = Drawing::open(other).and_then(|d| d.read(0));
    assert_eq!(other.map(|page| page.damaged), Ok(false));
}

/// Its filters could be any. A length that stands elsewhere is usual.
#[test]
fn filters_that_stand_in_another_object() {
    let once = hex(&pages(1));
    let file = |entries: &str| {
        let mut out = grouped(entries, &once);
        out.extend(b"7 0 obj\n[/AHx /Fl]\nendobj\n");
        lines(out)
    };
    assert_eq!(file("/Type /ObjStm /Filter [/AHx /Fl]"), Ok(1));
    assert_eq!(file("/Type /ObjStm /Filter 7 0 R"), Err(Refusal::Unclear));
    let mut sheet = with("");
    sheet
        .more
        .push("<< /Length 8 0 R /Filter /ASCIIHexDecode >>\nstream\n20>\nendstream".into());
    sheet.more.push("3".into());
    assert_eq!(Drawing::open(sheet.bytes()).err(), None);
}
