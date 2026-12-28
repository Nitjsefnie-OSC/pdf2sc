//! The value of a number as it stands on a drawing: 40, 1.375, 12,5, 3 7/16. What can mean two things has none.
//! Provenance: port of `size`, `decimal` and `parseValue` in `web/page/values.js`, of this repository.

const MAX: f64 = 1e6;
/// How an inch is divided on a drawing.
const PARTS: [u64; 7] = [2, 4, 8, 16, 32, 64, 128];

fn decimal(s: &str) -> Result<f64, String> {
    // 0,125 can only be a decimal comma.
    if let Some((whole, part)) = s.split_once(',')
        && part.len() == 3
        && (1..=3).contains(&whole.len())
        && whole != "0"
    {
        return Err(format!(
            "{s} can mean two numbers, {whole}.{part} or {whole}{part}."
        ));
    }
    let plain = s.replace(',', ".");
    let digits = plain.chars().all(|c| c.is_ascii_digit() || c == '.');
    let number = digits.then(|| plain.parse().ok()).flatten();
    number.ok_or_else(|| format!("{s} is no number that can be read."))
}

/// `number` as `Scan::number` gives it.
pub fn value(number: &str) -> Result<f64, String> {
    let n = match number.split_once('/') {
        None => decimal(number)?,
        Some((left, bottom)) => {
            let (whole, top) = left.split_once(' ').unwrap_or(("", left));
            let read = |s: &str| {
                s.parse::<u64>()
                    .map_err(|_| format!("{number} is too long."))
            };
            let (top, bottom) = (read(top)?, read(bottom)?);
            if bottom == 0 {
                return Err("A fraction cannot have 0 below its line.".into());
            }
            if !whole.is_empty() && (top >= bottom || read(whole)? == 0) {
                return Err(format!("{number} is not written as a fraction is."));
            }
            // 630/620 are the two limits of a size and no fraction.
            if (top >= 10 || top >= bottom) && !PARTS.contains(&bottom) {
                return Err(format!("{number} can be a fraction or two limits."));
            }
            let whole = if whole.is_empty() { 0 } else { read(whole)? };
            whole as f64 + top as f64 / bottom as f64
        }
    };
    match n {
        n if n <= 0.0 => Err("The value must be more than 0.".into()),
        n if n > MAX => Err("The value is too large.".into()),
        n => Ok(n),
    }
}
