//! Which parts of a file are packed, and by which filters, so that each one is measured (`unpack`) before hayro unpacks it.
//! Provenance: original code after ISO 32000-1, 7.3.8 and 7.4, on the public interface of hayro-syntax (MIT or
//! Apache-2.0).

use crate::unpack::{MOST_UNPACKED, TooLong, inflate, through};
use hayro_interpret::hayro_syntax::Filter;
use hayro_interpret::hayro_syntax::object::dict::keys::{
    DECODE_PARMS, DP, F, FILTER, LENGTH, PREDICTOR,
};
use hayro_interpret::hayro_syntax::object::{
    Array, Dict, FromBytes, MaybeRef, Name, Object, Stream,
};

/// Its name in a file, as hayro knows it. One that hayro does not know is passed over.
fn filter(name: &Name<'_>) -> Option<Filter> {
    Some(match name.as_ref() {
        b"ASCIIHexDecode" | b"AHx" => Filter::AsciiHexDecode,
        b"ASCII85Decode" | b"A85" => Filter::Ascii85Decode,
        b"LZWDecode" | b"LZW" => Filter::LzwDecode,
        b"FlateDecode" | b"Fl" => Filter::FlateDecode,
        b"RunLengthDecode" | b"RL" => Filter::RunLengthDecode,
        b"CCITTFaxDecode" | b"CCF" => Filter::CcittFaxDecode,
        b"JBIG2Decode" => Filter::Jbig2Decode,
        b"DCTDecode" | b"DCT" => Filter::DctDecode,
        b"JPXDecode" => Filter::JpxDecode,
        b"Crypt" => Filter::Crypt,
        _ => return None,
    })
}

/// Has the filter at place `i` a predictor? Also when nobody can say.
fn is_changed(dict: &Dict<'_>, i: usize) -> bool {
    [DP, DECODE_PARMS].iter().any(|key| {
        let given = match dict.get_raw::<Object<'_>>(key) {
            Some(MaybeRef::NotRef(Object::Array(all))) => all.raw_iter().nth(i),
            Some(MaybeRef::Ref(_)) => return true,
            _ => None,
        };
        match given {
            Some(MaybeRef::NotRef(Object::Dict(of))) => {
                of.contains_key(PREDICTOR) && of.get::<u32>(PREDICTOR) != Some(1)
            }
            Some(MaybeRef::Ref(_)) => true,
            _ => false,
        }
    })
}

/// The filters of a part in their order, each with whether it has a predictor.
fn row(dict: &Dict<'_>) -> Vec<(Filter, bool)> {
    let keys = [F, FILTER];
    if let Some(one) = keys.iter().find_map(|k| dict.get::<Name<'_>>(k)) {
        return filter(&one).map(|f| (f, false)).into_iter().collect();
    }
    let Some(all) = keys.iter().find_map(|k| dict.get::<Array<'_>>(k)) else {
        return Vec::new();
    };
    all.iter::<Name<'_>>()
        .enumerate()
        .filter_map(|(i, name)| Some((filter(&name)?, is_changed(dict, i))))
        .collect()
}

/// How long the packed data of a stream becomes, if that is not more than `room`.
pub fn length(stream: &Stream<'_>, room: usize) -> Result<usize, TooLong> {
    through(&stream.raw_data(), &row(stream.dict()), room).map(|(long, _)| long)
}

/// Does the entry stand in an object of its own, or a piece of it?
fn is_elsewhere(dict: &Dict<'_>, key: &[u8]) -> bool {
    match dict.get_raw::<Object<'_>>(key) {
        Some(MaybeRef::Ref(_)) => true,
        Some(MaybeRef::NotRef(Object::Array(all))) => {
            all.raw_iter().any(|one| matches!(one, MaybeRef::Ref(_)))
        }
        _ => false,
    }
}

fn is_blank(b: u8) -> bool {
    matches!(b, 0 | b'\t' | b'\n' | 0x0c | b'\r' | b' ')
}

/// Where the next thing stands that is no blank and no comment.
fn next(file: &[u8], mut at: usize) -> usize {
    while let Some(b) = file.get(at) {
        if *b == b'%' {
            let line = file[at..].iter().position(|b| matches!(b, b'\n' | b'\r'));
            at = line.map_or(file.len(), |n| at + n);
        } else if is_blank(*b) {
            at += 1;
        } else {
            break;
        }
    }
    at
}

/// Where the data begin, when the word `stream` stands at `at`.
fn data_at(file: &[u8], at: usize) -> Option<usize> {
    let rest = file.get(at..)?.strip_prefix(b"stream")?;
    let blanks = rest.iter().take_while(|b| matches!(b, b' ' | b'\t'));
    let rest = &rest[blanks.count()..];
    let data = rest
        .strip_prefix(b"\r\n")
        .or_else(|| rest.strip_prefix(b"\n"))
        .or_else(|| rest.strip_prefix(b"\r"))?;
    Some(file.len() - data.len())
}

/// How many bytes the data at the beginning of `rest` have, as hayro finds it: `/Length`, when the part ends there, else up
/// to the first `endstream`. Without that word it is no part.
fn long(rest: &[u8], dict: &Dict<'_>) -> Option<usize> {
    const END: &[u8] = b"endstream";
    let said = dict
        .get::<u32>(LENGTH)
        .and_then(|n| usize::try_from(n).ok());
    let ends = |n: &usize| {
        rest.get(*n..).is_some_and(|after| {
            let blanks = after.iter().take_while(|b| is_blank(**b)).count();
            after[blanks..].starts_with(END)
        })
    };
    said.filter(ends)
        .or_else(|| rest.windows(END.len()).position(|w| w == END))
}

/// Each place where `word` stands, but not as the end of another one with `end` in front.
fn places<'a>(file: &'a [u8], word: &'a [u8]) -> impl Iterator<Item = usize> + 'a {
    file.windows(word.len())
        .enumerate()
        .filter(move |(at, w)| *w == word && !file[..*at].ends_with(b"end"))
        .map(|(at, _)| at)
}

/// Measures all parts of a file before anything else reads it: the table of the objects and whole groups of objects can be
/// packed too, and hayro unpacks them while it opens the file. Such a part need not say what it is, so none is left out.
pub fn check(file: &[u8]) -> Result<(), TooLong> {
    // Each part is read once. More than that is a file whose parts stand inside of each other.
    let mut left = 2 * file.len() + (1 << 20);
    let mut take = |read: usize| -> Result<(), TooLong> {
        left = left.checked_sub(read).ok_or(TooLong)?;
        Ok(())
    };
    let mut measured = Vec::new();
    for at in places(file, b"obj") {
        let start = next(file, at + 3);
        take(start - at)?;
        if !file[start..].starts_with(b"<<") {
            continue;
        }
        let Some(dict) = Dict::from_bytes(&file[start..]) else {
            take(file.len() - start)?;
            continue;
        };
        let after = next(file, start + dict.data().len());
        take(after - start)?;
        let Some(data) = data_at(file, after) else {
            continue;
        };
        // hayro looks these up in other objects. That is not possible yet, and no program writes them like this.
        if is_elsewhere(&dict, F) || is_elsewhere(&dict, FILTER) {
            return Err(TooLong);
        }
        let rest = &file[data..];
        let part = if is_elsewhere(&dict, LENGTH) {
            rest
        } else if let Some(long) = long(rest, &dict) {
            &rest[..long]
        } else {
            take(rest.len())?;
            continue;
        };
        let (_, read) = through(part, &row(&dict), MOST_UNPACKED)?;
        take(
            128 + if part.len() < rest.len() {
                part.len()
            } else {
                read
            },
        )?;
        measured.push(data);
    }
    // While hayro mends a damaged file, it takes a part without a number too.
    for data in places(file, b"stream").filter_map(|at| data_at(file, at)) {
        if measured.binary_search(&data).is_err() {
            let (_, read) = inflate(&file[data..], MOST_UNPACKED, |_| ())?;
            take(read + 128)?;
        }
    }
    Ok(())
}
