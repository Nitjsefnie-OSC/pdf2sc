//! The words behind a thread that change it or that nobody reads: TOE, BOTH ENDS, .90 MIN THD. The pattern of an inch thread takes
//! any words behind UNC, so they are looked at here.
//! Provenance: original code (#311).

use super::odd::Odd;
use super::pattern::patterns;

patterns! {
    /// Threaded one end, threaded both ends.
    ENDS = new(r"\b(?:TOE|TBE|(?:EACH|BOTH|ONE) ENDS?)\b");
    /// How long the thread has to be at least.
    LIMIT = new(r"(?:[X×] ?)?[\d.,/]*\d ?(?:MIN|MAX)\b\.?(?: (?:FULL )?(?:THREADS?|THDS?|THRDS?)\b\.?)?");
    /// What the thread itself, its count and its depth are written with. Left hand has a rule of its own, not here.
    KNOWN = new(r"(?<![A-Z])(?:UN[A-Z]*|N\.?[CFS]\.?|NPT[A-Z]*|NPS[A-Z]*|BSP[A-Z]*|ACME|TAP(?:PED)?|THREAD(?:S|ED)?|THDS?|THRDS?|PIPE|THRU|THROUGH|ALL|DURCH|DEEP|DEPTH|TIEF|HOLES?|PLACES?|PLCS?|TYP(?:ICAL)?|REF|(?:LEFT|RIGHT)[ -]HAND)(?![A-Z])");
    WORDS = new(r"(?<![A-Z])[A-Z]{{3,}}(?:[ -]+[A-Z]{{2,}})*");
}

/// `rest`: a thread without its count and without the words before it, in capital letters.
pub fn behind(rest: &str) -> Option<Odd> {
    let known = || WORDS.find(&KNOWN.replaced(rest, |_| "|".into()));
    let found = ENDS.find(rest).or_else(|| LIMIT.find(rest));
    found.or_else(known).map(|w| Odd::Behind(w.all()))
}

#[cfg(test)]
mod tests {
    use super::behind;

    #[test]
    fn a_word_that_nothing_reads_asks() {
        for text in [
            "1/2-13 UNC TOE",
            "3/8-16 UNC-2A TBE",
            "1/2-13 UNC BOTH ENDS",
            "1/2-13 UNC X .90 MIN THD",
            "1/4-20 UNC FAR SIDE",
        ] {
            assert!(behind(text).is_some(), "{text}");
        }
        for text in [
            "1/4-20 UNC-2B THRU",
            "M6X1 ↧12",
            "1/4-20 UNC X .50 DEEP",
            "#10-32 UNF TAP",
            "1/4-20 N.C.",
        ] {
            assert!(behind(text).is_none(), "{text}");
        }
    }
}
