//! The finder on the command line: cases in on standard input, one answer each out. It opens no file and has no network.
//! Provenance: original code. The format is that of tests/measured/README.md: one fact in a line, `end` closes a case.

use std::io::{self, BufRead, Write};

use pdf2sc_measured::{
    Edges, Found, Known, Lines, Lone, Of, Read, Round, Sheet, Unit, Verdict, Way, find, named,
    plain, say, text_note, with_text,
};

#[derive(Default)]
struct Case {
    id: String,
    lines: Lines,
    sheet: Sheet,
    /// Each with whether its line runs up the page.
    reads: Vec<(bool, Read)>,
}

fn main() -> io::Result<()> {
    let words = std::env::args().any(|a| a == "--say");
    let out = io::stdout();
    let mut out = io::BufWriter::new(out.lock());
    let mut case = Case::default();
    for (at, line) in io::stdin().lock().lines().enumerate() {
        let line = line?;
        let line = line.trim();
        if line == "end" {
            answer(&case, words, &mut out)?;
            case = Case::default();
        } else if !line.is_empty() && fact(&mut case, line).is_none() {
            writeln!(out, "refused {} line {} is not understood", case.id, at + 1)?;
        }
    }
    Ok(())
}

fn unit(word: &str) -> Option<Unit> {
    match word {
        "mm" => Some(Unit::Mm),
        "inch" => Some(Unit::Inch),
        _ => None,
    }
}

fn way(word: &str) -> Option<Way> {
    match word {
        "across" => Some(Way::Across),
        "up" => Some(Way::Up),
        "free" => Some(Way::Free),
        _ => None,
    }
}

fn numbers(words: &[&str]) -> Option<Vec<f64>> {
    words.iter().map(|w| w.parse::<f64>().ok()).collect()
}

/// One line of a case. None: it is not understood.
fn fact(case: &mut Case, line: &str) -> Option<()> {
    let (key, rest) = line.split_once(' ').unwrap_or((line, ""));
    let words: Vec<&str> = rest.split_whitespace().collect();
    match key {
        "case" => case.id = rest.to_string(),
        "unit" => case.sheet.unit = Some(unit(rest)?),
        "scale" => case.sheet.scale = Some(rest.parse().ok()?),
        "paper" => case.sheet.paper = Some(<[f64; 2]>::try_from(numbers(&words)?).ok()?),
        "frame" => case.sheet.frame = Some(<[f64; 2]>::try_from(numbers(&words)?).ok()?),
        "error" => case.lines.error = rest.parse().ok()?,
        "trust_fit" => case.sheet.trust_fit = true,
        "known" => {
            let [long, is] = <[f64; 2]>::try_from(numbers(words.get(..2)?)?).ok()?;
            case.sheet.known = Some(Known {
                way: way(words.get(3)?)?,
                long,
                is,
                unit: unit(words.get(2)?)?,
            });
        }
        "edges" => case.lines.edges.push(Edges {
            way: way(words.first()?)?,
            at: numbers(&words[1..])?,
        }),
        "round" => {
            let [wide, high] = <[f64; 2]>::try_from(numbers(words.get(..2)?)?).ok()?;
            case.lines.rounds.push(Round {
                wide,
                high,
                arc: words.get(2) == Some(&"arc"),
            });
        }
        "lone" => case.lines.lone.push(Lone {
            way: way(words.first()?)?,
            long: words.get(1)?.parse().ok()?,
        }),
        "same" => case
            .lines
            .same
            .push(<[f64; 2]>::try_from(numbers(&words)?).ok()?),
        "text" => {
            let up = way(words.first()?)? == Way::Up;
            let [long, err] = <[f64; 2]>::try_from(numbers(words.get(1..3)?)?).ok()?;
            let exact = match *words.get(3)? {
                "exact" => true,
                "picture" => false,
                _ => return None,
            };
            case.reads.push((
                up,
                Read {
                    text: words[4..].join(" "),
                    exact,
                    long,
                    err,
                },
            ));
        }
        _ => return None,
    }
    Some(())
}

fn short(unit: Unit) -> &'static str {
    match unit {
        Unit::Mm => "mm",
        Unit::Inch => "inch",
    }
}

fn answer(case: &Case, words: bool, out: &mut impl Write) -> io::Result<()> {
    let id = &case.id;
    let found = match find(&case.lines, &case.sheet) {
        Ok(found) => found,
        Err(refused) => return writeln!(out, "refused {id} {refused}"),
    };
    found_line(id, &found, out)?;
    for size in &found.sizes {
        let of = match size.of {
            Of::Edge { group, from, to } => format!("e {group} {from} {to}"),
            Of::Round(i) => format!("r {i}"),
            Of::Lone(i) => format!("l {i}"),
        };
        let neat = size.neat.map_or("-".to_string(), |n| plain(n, 6));
        writeln!(
            out,
            "size {id} {of} {} {} {neat} {}",
            plain(size.measured, 5),
            plain(size.error, 5),
            short(size.unit)
        )?;
    }
    if !case.reads.is_empty() {
        // A line that runs up is as long as the page shows it, less its stretch.
        let level = |(up, r): &(bool, Read)| Read {
            long: if *up { r.long / found.stretch } else { r.long },
            ..r.clone()
        };
        let reads: Vec<Read> = case.reads.iter().map(level).collect();
        let blank: Vec<Read> = reads
            .iter()
            .map(|r| Read {
                text: String::new(),
                ..r.clone()
            })
            .collect();
        let sure = found.is_sure().then(|| found.factor.value().k);
        let unit = found.texts_in;
        for (name, reads) in [("line", &blank), ("read", &reads)] {
            let (k, verdicts) = with_text(reads, unit, sure);
            writeln!(
                out,
                "{name}s {id} {}",
                k.map_or("-".to_string(), |k| plain(k, 6))
            )?;
            for (n, verdict) in verdicts.iter().enumerate() {
                let (what, value) = match verdict {
                    Verdict::Agrees(v) => ("agrees", Some(v)),
                    Verdict::Slip { taken, .. } => ("slip", Some(taken)),
                    Verdict::Against { read, .. } => ("against", Some(read)),
                    Verdict::Measured(v) => ("measured", Some(v)),
                    Verdict::Unchecked(v) => ("unchecked", Some(v)),
                    Verdict::Ask => ("ask", None),
                };
                writeln!(
                    out,
                    "{name} {id} {n} {what} {}",
                    value.map_or("-".to_string(), |v| plain(*v, 6))
                )?;
                if words
                    && name == "read"
                    && let Some(note) = text_note(&reads[n], verdict, unit)
                {
                    writeln!(out, "mark {id} {n} {note}")?;
                }
            }
        }
    }
    if words {
        let said = say(&found, &case.sheet);
        for row in &said.rows {
            writeln!(out, "said {id} {row}")?;
        }
        if let Some(question) = said.question {
            writeln!(out, "said {id} {question}")?;
        }
        for note in &said.sizes {
            writeln!(out, "note {id} {note}")?;
        }
    }
    Ok(())
}

fn found_line(id: &str, found: &Found, out: &mut impl Write) -> io::Result<()> {
    let factor = found.factor.value();
    let doubts: Vec<String> = named(&found.factor).map(|d| format!("{d:?}")).collect();
    let others: Vec<String> = found
        .factor
        .others()
        .iter()
        .take(6)
        .map(|o| format!("{}:{}", plain(o.k, 6), short(o.unit)))
        .collect();
    let or_dash = |all: Vec<String>, with: &str| {
        if all.is_empty() {
            "-".to_string()
        } else {
            all.join(with)
        }
    };
    writeln!(
        out,
        "found {id} {} k={} round_in={} unit={} unit_sure={} stretch={} print={} stated={} by={:?} round={} evidence={} lead={} doubts={} others={}",
        if found.is_sure() { "sure" } else { "ask" },
        plain(factor.k, 6),
        short(factor.unit),
        short(*found.unit.value()),
        if found.unit.is_sure() { "yes" } else { "no" },
        plain(found.stretch, 5),
        found.print.map_or("-".to_string(), |p| plain(p, 5)),
        found.stated.map_or("-".to_string(), |s| plain(s, 6)),
        found.by,
        if found.round { "yes" } else { "no" },
        plain(factor.evidence, 1),
        plain(found.lead, 1),
        or_dash(doubts, "+"),
        or_dash(others, ","),
    )
}
