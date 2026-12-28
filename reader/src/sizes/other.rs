//! Texts that are no plain size: a thread, a chamfer, a depth. Here they are only told apart from sizes, and not read (#167).
//! Provenance: the forms are those of `THREAD`, `BARE`, `SHORT`, `CHAMFER` and `DEPTH` in `web/page/read-words.js`, of this
//! repository. The numbered pairs: en.wikipedia.org/wiki/Unified_Thread_Standard, as named there.

use super::scan::{COUNTED, Scan};

/// The numbered sizes with their threads for an inch.
const NUMBERED: [&str; 21] = [
    "0-80", "1-64", "1-72", "2-56", "2-64", "3-48", "3-56", "4-40", "4-48", "5-40", "5-44", "6-32",
    "6-40", "8-32", "8-36", "10-24", "10-32", "12-24", "12-28", "12-32", "14-20",
];
const TAPPED: [&str; 8] = [
    "THREADS", "THREADED", "THREAD", "TAPPED", "TAP", "THDS", "THD", "THRD",
];

/// How often a note is there: 2X M6, 1/4-20 UNC 4 PLACES. 1 when nothing says it.
pub fn times_in(text: &str) -> u32 {
    let up = super::letters::upper(text);
    let mut s = Scan::new(&up);
    if let Some((n, _)) = s.times_before() {
        return n.max(1);
    }
    let words: Vec<&str> = up.split(' ').collect();
    let counts = words.iter().enumerate().filter_map(|(i, w)| {
        let w = w.trim_matches(['(', ')', ',']);
        let next = words.get(i + 1).map(|n| n.trim_end_matches([')', '.']));
        let n = w.strip_suffix(['X', '×']);
        let n = n.or_else(|| next.filter(|n| COUNTED.contains(n)).map(|_| w));
        n?.parse().ok()
    });
    counts.max().unwrap_or(1).max(1)
}

fn pitch(s: &mut Scan) -> Option<String> {
    s.maybe(|s| {
        s.space();
        s.any("-")?;
        s.space();
        s.plain_number()
    })
}

/// M6, 1/4-20 UNC, #4-40, 10-32 THD: a thread is known by its own letters, or by a usual pair.
pub fn is_thread(up: &str) -> bool {
    let mut s = Scan::new(up);
    if !up.starts_with('M') {
        let _ = s.times_before();
        let _ = s.maybe(|s| {
            s.short()?;
            s.space();
            s.any("X×")?;
            s.space();
            (s.peek() == Some('M') || s.peek() == Some('#')).then_some(())
        });
    }
    for lead in ["DRILL AND ", "DRILL & "] {
        let _ = s.word(lead);
    }
    let mut tapped = false;
    if s.any_word(&TAPPED).is_some() {
        s.space();
        tapped = true;
    }
    if s.any("M").is_some() {
        let number = s.plain_number().is_some();
        return number && s.peek().is_none_or(|c| " -X×,(".contains(c));
    }
    if (s.word("G") || s.word("TR"))
        && s.maybe(|s| {
            s.space();
            s.number()
        })
        .is_some()
    {
        return true;
    }
    let hash = s.any("#").is_some();
    let from = s.at;
    let Some(number) = s.number() else {
        return false;
    };
    let fraction = number.contains('/');
    if fraction && [" NPT", "NPT", " BSP", "BSP"].iter().any(|w| s.word(w)) {
        return true;
    }
    let Some(per_inch) = pitch(&mut s) else {
        return false;
    };
    let pair = s.since(from).replace(' ', "");
    let rest = s.rest();
    let rest = rest.trim_start_matches([' ', '-']);
    let named = ["UN", "NC", "NF", "NS", "NPT", "ACME"];
    if named.iter().any(|n| rest.starts_with(n)) || tapped {
        return true;
    }
    if rest.split(' ').any(|w| TAPPED.contains(&w)) && per_inch.len() <= 4 {
        return true;
    }
    // Its class can stand behind it: 3/8-16 2A.
    let short = rest.is_empty() || rest.len() == 2 && rest.starts_with(['1', '2', '3']);
    let usual = hash || fraction || NUMBERED.contains(&pair.as_str());
    let goes_on = rest.starts_with("THRU") || rest.starts_with("LH");
    usual && per_inch.len() <= 2 && (short || goes_on)
}

/// 2 x 45°, .06 X 45° or the word itself.
pub fn is_chamfer(up: &str) -> bool {
    if up.contains("CHAM") {
        return true;
    }
    let pair = |s: &mut Scan| {
        s.maybe(|s| {
            let n = s.number()?;
            s.space();
            s.any("X×")?;
            s.space();
            s.number()?;
            let ends = |s: &Scan| s.peek().is_none_or(|c| c == ' ');
            let angle = s.degree();
            ((angle || n.contains(['.', ',', '/'])) && ends(s)).then_some(())
        })
        .is_some()
    };
    let mut s = Scan::new(up);
    if pair(&mut s) {
        return true;
    }
    let counted = s.maybe(|s| {
        s.short()?;
        s.space();
        s.any("X×")?;
        s.space();
        Some(())
    });
    counted.is_some() && pair(&mut s)
}

/// Where the depth of a hole begins in its text, which it ends: ↧12, X 12 DEEP.
pub fn depth_at(up: &str) -> Option<usize> {
    let chars: Vec<char> = up.chars().collect();
    let ends = |s: &mut Scan| {
        s.space();
        let _ = s.any_word(&["MIN", "MAX"]);
        s.at_end()
    };
    if let Some(at) = chars.iter().position(|c| *c == '↧') {
        let mut s = Scan::new(up);
        s.at = at + 1;
        s.space();
        return (s.number().is_some() && ends(&mut s)).then_some(at);
    }
    (0..chars.len()).find(|at| {
        // A number begins here, and no other one ends here.
        let begins = chars[*at].is_ascii_digit() || matches!(chars[*at], '.' | ',');
        let inside = *at > 0 && (chars[at - 1].is_ascii_digit() || "./,-".contains(chars[at - 1]));
        if !begins || inside {
            return false;
        }
        let mut s = Scan::new(up);
        s.at = *at;
        if s.number().is_none() {
            return false;
        }
        s.space();
        s.any_word(&["DEEP", "DEPTH", "DP"]).is_some() && ends(&mut s)
    })
}
