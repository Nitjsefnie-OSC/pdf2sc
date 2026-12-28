//! The SHA-256 of the file: by its first signs a parameter says which drawing it is from, as in the files of the web page.
//! Provenance: original code after FIPS 180-4, sections 4.1.2, 5.1.1 and 6.2; the constants are computed as 4.2.2 and 5.3.3 say.

/// The first 32 bits behind the point of the square root of `n`, or of its cube root.
fn fraction(n: u64, cube: bool) -> u32 {
    // The largest x with x² <= n * 2^64, or x³ <= n * 2^96: the root times 2^32.
    let (mut low, mut high) = (0_u128, 1_u128 << 40);
    let fits = |x: u128| {
        if cube {
            x * x * x <= u128::from(n) << 96
        } else {
            x * x <= u128::from(n) << 64
        }
    };
    while high - low > 1 {
        let middle = (low + high) / 2;
        if fits(middle) {
            low = middle;
        } else {
            high = middle;
        }
    }
    (low & 0xffff_ffff) as u32
}

fn primes() -> impl Iterator<Item = u64> {
    (2_u64..).filter(|n| {
        (2..*n)
            .take_while(|d| d * d <= *n)
            .all(|d| !n.is_multiple_of(d))
    })
}

pub fn sha256(bytes: &[u8]) -> String {
    let k: Vec<u32> = primes().take(64).map(|p| fraction(p, true)).collect();
    let mut h: Vec<u32> = primes().take(8).map(|p| fraction(p, false)).collect();
    let mut tail = bytes[bytes.len() / 64 * 64..].to_vec();
    tail.push(0x80);
    while tail.len() % 64 != 56 {
        tail.push(0);
    }
    tail.extend((bytes.len() as u64 * 8).to_be_bytes());
    for block in bytes.as_chunks::<64>().0.iter().chain(tail.as_chunks().0) {
        let mut w: Vec<u32> = block
            .as_chunks()
            .0
            .iter()
            .map(|b| u32::from_be_bytes(*b))
            .collect();
        for t in 16..64 {
            let (a, b) = (w[t - 15], w[t - 2]);
            let s0 = a.rotate_right(7) ^ a.rotate_right(18) ^ (a >> 3);
            let s1 = b.rotate_right(17) ^ b.rotate_right(19) ^ (b >> 10);
            let next = w[t - 16].wrapping_add(s0).wrapping_add(w[t - 7]);
            w.push(next.wrapping_add(s1));
        }
        let mut v = h.clone();
        for (k, w) in k.iter().zip(&w) {
            let (a, e) = (v[0], v[4]);
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let choice = (e & v[5]) ^ (!e & v[6]);
            let one = v[7].wrapping_add(s1).wrapping_add(choice);
            let one = one.wrapping_add(*k).wrapping_add(*w);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let two = s0.wrapping_add((a & v[1]) ^ (a & v[2]) ^ (v[1] & v[2]));
            v.rotate_right(1);
            v[4] = v[4].wrapping_add(one);
            v[0] = one.wrapping_add(two);
        }
        for (h, v) in h.iter_mut().zip(v) {
            *h = h.wrapping_add(v);
        }
    }
    h.iter().map(|n| format!("{n:08x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::sha256;

    /// The examples of NIST for this standard, and lengths at the ends of a block.
    #[test]
    fn it_is_the_sum_of_the_standard() {
        for (text, sum) in [
            (
                String::new(),
                "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
            ),
            (
                "abc".into(),
                "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
            ),
            (
                "abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq".into(),
                "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1",
            ),
            (
                "a".repeat(1_000_000),
                "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0",
            ),
        ] {
            assert_eq!(sha256(text.as_bytes()), sum);
        }
    }
}
