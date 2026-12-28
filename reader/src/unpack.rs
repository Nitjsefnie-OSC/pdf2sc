//! How long the packed parts of a file are when they are unpacked, found out without keeping them in memory: hayro unpacks
//! a part to its end, however long that is.
//! Provenance: original code after ISO 32000-1, 7.4 (the filters), and RFC 1950 and 1951.

use flate2::bufread::DeflateDecoder;
use hayro_interpret::hayro_syntax::Filter;
use hayro_interpret::hayro_syntax::object::Stream;
use std::borrow::Cow;
use std::io::Read;

/// No part of a file may be longer than this: a large sheet in color at 300 dots to the inch is about 210 MB.
pub const MOST_UNPACKED: usize = 256 << 20;
const WINDOW: usize = 32 << 10;

/// It is longer than allowed, or nobody can say how long it is.
#[derive(Debug, PartialEq)]
pub struct TooLong;

fn within(long: usize, room: usize) -> Result<usize, TooLong> {
    if long <= room { Ok(long) } else { Err(TooLong) }
}

/// How long the packed data of a stream becomes, if that is not more than `room`.
pub fn length(stream: &Stream<'_>, room: usize) -> Result<usize, TooLong> {
    let mut data = stream.raw_data();
    let filters = stream.filters();
    let grows = |f: &Filter| {
        matches!(
            f,
            Filter::FlateDecode | Filter::LzwDecode | Filter::RunLengthDecode
        )
    };
    // The others make it shorter, or they are for pictures.
    let Some(last) = filters.iter().rposition(grows) else {
        return within(data.len(), room);
    };
    for filter in &filters[..last] {
        data = Cow::Owned(match filter {
            Filter::AsciiHexDecode => hex(&data),
            Filter::Ascii85Decode => ascii_85(&data),
            Filter::FlateDecode => {
                let mut kept = Vec::new();
                inflate(&data, room, |part| kept.extend_from_slice(part))?;
                kept
            }
            Filter::Crypt => continue,
            // No program writes such a row of filters.
            _ => return Err(TooLong),
        });
    }
    match filters[last] {
        Filter::FlateDecode => inflate(&data, room, |_| ()).map(|(long, _)| long),
        Filter::RunLengthDecode => run_length(&data, room),
        // Which of the two ways it is stands in the parameters. The longer one is right for sure.
        _ => Ok(lzw(&data, room, true)?.max(lzw(&data, room, false)?)),
    }
}

/// The same for all that is packed in the usual way, before anything else reads the file: the table of the objects can be
/// packed too, and hayro unpacks it while it opens the file.
pub fn check(file: &[u8]) -> Result<(), TooLong> {
    const WORD: &[u8] = b"stream";
    // Each part is read once. More than that is a file whose parts stand inside of each other.
    let mut left = 2 * file.len() + (1 << 20);
    let mut from = 0;
    while let Some(i) = file[from..].windows(WORD.len()).position(|w| w == WORD) {
        let at = from + i;
        from = at + WORD.len();
        if file[..at].ends_with(b"end") {
            continue;
        }
        let blanks = file[from..]
            .iter()
            .take_while(|b| matches!(b, b' ' | b'\t'));
        let data = &file[from + blanks.count()..];
        let data = data
            .strip_prefix(b"\r\n")
            .or_else(|| data.strip_prefix(b"\n"))
            .or_else(|| data.strip_prefix(b"\r"));
        if let Some(data) = data {
            let (_, read) = inflate(data, MOST_UNPACKED, |_| ())?;
            left = left.checked_sub(read + 128).ok_or(TooLong)?;
        }
    }
    Ok(())
}

/// How long it becomes, and how much of `data` was read. What is damaged ends where the damage is.
fn inflate(
    data: &[u8],
    room: usize,
    mut each: impl FnMut(&[u8]),
) -> Result<(usize, usize), TooLong> {
    let body = match data {
        [a, b, body @ ..]
            if a & 15 == 8 && u16::from_be_bytes([*a, *b]) % 31 == 0 && b & 0x20 == 0 =>
        {
            body
        }
        _ => data,
    };
    // hayro lets damaged data look back to before its start, as if zeros stood there. A block of zeros that is not packed
    // does the same here.
    let mut zeros = vec![0; 5 + WINDOW];
    zeros[..5].copy_from_slice(&[0, 0x00, 0x80, 0xff, 0x7f]);
    let mut unpacked = DeflateDecoder::new((&zeros[..]).chain(body));
    let mut part = vec![0; WINDOW];
    if unpacked.read_exact(&mut part).is_err() {
        return Ok((0, 0));
    }
    let mut long = 0;
    while let Ok(n @ 1..) = unpacked.read(&mut part) {
        long = within(long + n, room)?;
        each(&part[..n]);
    }
    let read = usize::try_from(unpacked.total_in()).map_err(|_| TooLong)?;
    Ok((long, read.saturating_sub(zeros.len())))
}

fn run_length(data: &[u8], room: usize) -> Result<usize, TooLong> {
    let (mut at, mut long) = (0, 0);
    while let Some(n) = data.get(at).map(|b| usize::from(*b)).filter(|n| *n != 128) {
        let (read, more) = if n < 128 {
            (n + 2, n + 1)
        } else {
            (2, 257 - n)
        };
        at += read;
        long = within(long + more, room)?;
    }
    Ok(long)
}

/// Only the length of each entry of the table is kept, not its bytes.
fn lzw(data: &[u8], room: usize, early: bool) -> Result<usize, TooLong> {
    const CLEAR: usize = 256;
    const END: usize = 257;
    let fresh = || {
        let mut table = vec![1; 256];
        table.extend([0, 0]);
        table
    };
    let mut table = fresh();
    let (mut before, mut long) = (None, 0);
    let (mut bits, mut have) = (0_usize, 0);
    for byte in data {
        bits = (bits << 8 | usize::from(*byte)) & 0xf_ffff;
        have += 8;
        let wide = match table.len() + usize::from(early) {
            2048.. => 12,
            1024.. => 11,
            512.. => 10,
            _ => 9,
        };
        if have < wide {
            continue;
        }
        have -= wide;
        let code = bits >> have & ((1 << wide) - 1);
        match code {
            CLEAR => {
                table = fresh();
                before = None;
                continue;
            }
            END => break,
            _ => {}
        }
        if let Some(before) = before
            && table.len() < 4096
        {
            table.push(table[before] + 1);
        }
        let Some(entry) = table.get(code) else {
            break;
        };
        long = within(long + entry, room)?;
        before = Some(code);
    }
    Ok(long)
}

fn hex(data: &[u8]) -> Vec<u8> {
    let digits: Vec<u8> = data
        .iter()
        .take_while(|b| **b != b'>')
        .filter_map(|b| {
            char::from(*b)
                .to_digit(16)
                .and_then(|d| u8::try_from(d).ok())
        })
        .collect();
    digits
        .chunks(2)
        .map(|two| two[0] << 4 | two.get(1).copied().unwrap_or(0))
        .collect()
}

fn ascii_85(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len());
    let mut group = Vec::with_capacity(5);
    let mut put = |group: &mut Vec<u8>| {
        let long = group.len().saturating_sub(1);
        group.resize(5, 84);
        let value = group
            .iter()
            .fold(0_u32, |n, d| n.wrapping_mul(85).wrapping_add(u32::from(*d)));
        out.extend_from_slice(&value.to_be_bytes()[..long]);
        group.clear();
    };
    for byte in data {
        match byte {
            b'!'..=b'u' => group.push(byte - b'!'),
            b'z' => {
                put(&mut group);
                group.resize(5, 0);
            }
            b'~' => break,
            _ => {}
        }
        if group.len() == 5 {
            put(&mut group);
        }
    }
    put(&mut group);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::{Compression, write::DeflateEncoder, write::ZlibEncoder};
    use std::io::Write;

    #[test]
    fn deflate_with_and_without_its_head() {
        let plain = [7; 100_000];
        let mut packed = ZlibEncoder::new(Vec::new(), Compression::default());
        packed.write_all(&plain).expect("packed");
        let packed = packed.finish().expect("packed");
        let mut kept = Vec::new();
        let found = inflate(&packed, 100_000, |p| kept.extend_from_slice(p));
        // The check sum of four bytes is not read.
        assert_eq!(found, Ok((100_000, packed.len() - 6)));
        assert_eq!(kept, plain);
        assert_eq!(inflate(&packed, 99_999, |_| ()), Err(TooLong));
        let mut bare = DeflateEncoder::new(Vec::new(), Compression::default());
        bare.write_all(&plain).expect("packed");
        let bare = bare.finish().expect("packed");
        assert_eq!(inflate(&bare, 100_000, |_| ()).map(|f| f.0), Ok(100_000));
        assert_eq!(inflate(b"\xff no data", 9, |_| ()).map(|f| f.0), Ok(0));
    }

    /// The first example is that of ISO 32000-1, 7.4.4.2.
    #[test]
    fn the_other_filters() {
        let packed = [0x80, 0x0b, 0x60, 0x50, 0x22, 0x0c, 0x0c, 0x85, 0x01];
        assert_eq!(lzw(&packed, 10, true), Ok(10));
        assert_eq!(lzw(&packed, 9, true), Err(TooLong));
        assert_eq!(run_length(&[4, 1, 2, 3, 4, 5, 253, 3, 128], 9), Ok(9));
        assert_eq!(run_length(&[129, 3, 129, 4, 128], 255), Err(TooLong));
        assert_eq!(hex(b"AF3 E2 91>"), [0xaf, 0x3e, 0x29, 0x10]);
        assert_eq!(ascii_85(b"87cURD]i,\"Ebo80~>"), b"Hello World!");
        assert_eq!(ascii_85(b"z87~>"), b"\0\0\0\0H");
    }
}
