//! What the walk knows of variables: reading one, filling `#name#` tokens,
//! the arithmetic an Expression holds and the condition of an If.
use crate::export::uses::tokens;
use crate::model::pass::Value;
use std::collections::BTreeMap;

pub(super) type Vars = BTreeMap<String, Value>;

/// (name, value) of every parameter of a step, empty ones too.
pub(super) type Params = Vec<(String, String)>;

/// The value of parameter `key`; empty when the step has none.
pub(super) fn get<'a>(p: &'a Params, key: &str) -> &'a str {
    let found = p.iter().find(|(k, _)| k == key);
    found.map_or("", |(_, v)| v.as_str())
}

/// The key `vars` holds a variable under: MethodManager matches variable
/// names ignoring case, so `Volume2` is the `volume2` of the table.
pub(super) fn key(name: &str) -> String {
    name.to_lowercase()
}

/// The key under which `vars` holds why every variable may have changed.
pub(super) const ANY: &str = "*";

/// The value of `name`, or why the walk has none.
pub(super) fn read(vars: &Vars, name: &str) -> Result<String, String> {
    match (vars.get(&key(name)), vars.get(ANY)) {
        (Some(Value::Known(value)), _) => Ok(value.clone()),
        (Some(Value::Lost(why)), _) | (None, Some(Value::Lost(why))) => {
            Err(format!("'{name}' {why}"))
        }
        (None, _) => Err(format!(
            "'{name}' is set neither in the workspace table nor by an earlier step"
        )),
    }
}

/// `text` with every `#name#` replaced by the variable's value and every
/// `#name,D2#` by it as a whole number of at least that many digits (the
/// .NET format the fleet writes). A token with any other format is lost,
/// never left as text.
pub(super) fn fill(vars: &Vars, text: &str) -> Result<String, String> {
    let pieces: Vec<&str> = text.split('#').collect();
    let (mut out, mut filled) = (String::new(), true);
    for (i, piece) in pieces.iter().enumerate() {
        let (name, format) = match piece.split_once(',') {
            Some((name, format)) => (name, Some(format)),
            None => (*piece, None),
        };
        let closed = i % 2 == 1 && i + 1 < pieces.len();
        let token = closed && tokens(&format!("#{name}#")).len() == 1;
        // The `#` that split the text stays unless a token took it.
        out.push_str(if filled || token { "" } else { "#" });
        match (token, format) {
            (true, None) => out.push_str(&read(vars, name)?),
            (true, Some(format)) => out.push_str(&padded(&read(vars, name)?, name, format)?),
            (false, _) => out.push_str(piece),
        }
        filled = token;
    }
    Ok(out)
}

/// `held` as .NET's `D<n>` writes a whole number: at least `n` digits.
fn padded(held: &str, name: &str, format: &str) -> Result<String, String> {
    let digits = format.strip_prefix(['D', 'd']).map(str::trim);
    let width = digits.and_then(|d| match d.is_empty() {
        true => Some(0),
        false => d.parse::<usize>().ok(),
    });
    let width = width.ok_or(format!(
        "'#{name},{format}#' has a format the walk does not apply"
    ))?;
    let whole = held.trim().parse::<i64>();
    let whole =
        whole.map_err(|_| format!("'{name}' holds '{held}', which {format} does not take"))?;
    let sign = if whole < 0 { "-" } else { "" };
    Ok(format!("{sign}{:0width$}", whole.unsigned_abs()))
}

/// A number as a method writes it: whole numbers without a fraction.
pub(super) fn show(value: f64) -> String {
    match value.fract() == 0.0 && value.abs() < 1e15 {
        true => format!("{}", value as i64),
        false => format!("{value}"),
    }
}

/// The value of plain arithmetic: numbers, `+ - * %`, parentheses, and a
/// division that comes out whole (whether MethodManager divides as whole
/// numbers is not known). `None` for anything else.
pub(super) fn number(text: &str) -> Option<f64> {
    let chars: Vec<char> = text.chars().collect();
    let mut at = 0;
    let value = sum(&chars, &mut at)?;
    (peek(&chars, &mut at).is_none() && value.is_finite()).then_some(value)
}

fn peek(chars: &[char], at: &mut usize) -> Option<char> {
    while chars.get(*at).is_some_and(|c| c.is_whitespace()) {
        *at += 1;
    }
    chars.get(*at).copied()
}

fn sum(chars: &[char], at: &mut usize) -> Option<f64> {
    let mut value = product(chars, at)?;
    while let Some(op @ ('+' | '-')) = peek(chars, at) {
        *at += 1;
        let right = product(chars, at)?;
        value = if op == '+' {
            value + right
        } else {
            value - right
        };
    }
    Some(value)
}

fn product(chars: &[char], at: &mut usize) -> Option<f64> {
    let mut value = atom(chars, at)?;
    while let Some(op @ ('*' | '/' | '%')) = peek(chars, at) {
        *at += 1;
        let right = atom(chars, at)?;
        value = match op {
            '*' => value * right,
            '%' if right != 0.0 => value % right,
            '/' if right != 0.0 && (value / right).fract() == 0.0 => value / right,
            _ => return None,
        };
    }
    Some(value)
}

fn atom(chars: &[char], at: &mut usize) -> Option<f64> {
    match peek(chars, at)? {
        '-' => {
            *at += 1;
            Some(-atom(chars, at)?)
        }
        '(' => {
            *at += 1;
            let value = sum(chars, at)?;
            (peek(chars, at)? == ')').then(|| *at += 1)?;
            Some(value)
        }
        _ => {
            let start = *at;
            while chars
                .get(*at)
                .is_some_and(|c| c.is_ascii_digit() || *c == '.')
            {
                *at += 1;
            }
            let digits: String = chars[start..*at].iter().collect();
            digits.parse().ok()
        }
    }
}

/// Whether the condition of an If, Else If or Loop Until holds.
pub(super) fn holds(vars: &Vars, p: &Params) -> Result<bool, String> {
    let left = read(vars, get(p, "VariableName"))?;
    let right = match get(p, "UseValueVariable") == "True" {
        true => read(vars, get(p, "ValueVariable"))?,
        false => fill(vars, get(p, "VariableValue"))?,
    };
    compare(&left, get(p, "Operator"), &right)
}

/// Numbers compare as numbers; the word operators compare text.
fn compare(left: &str, op: &str, right: &str) -> Result<bool, String> {
    let parse = |s: &str| s.trim().parse::<f64>().ok();
    let numbers = parse(left).zip(parse(right));
    Ok(match (op, numbers) {
        ("==", Some((a, b))) => a == b,
        ("!=", Some((a, b))) => a != b,
        ("<", Some((a, b))) => a < b,
        ("<=", Some((a, b))) => a <= b,
        (">", Some((a, b))) => a > b,
        (">=", Some((a, b))) => a >= b,
        ("==" | "Matches", _) => left == right,
        ("!=", _) => left != right,
        ("Contains", _) => left.contains(right),
        ("Omits", _) => !left.contains(right),
        ("BeginsWith", _) => left.starts_with(right),
        ("EndsWith", _) => left.ends_with(right),
        ("IsEmpty", _) => left.is_empty(),
        ("NotEmpty", _) => !left.is_empty(),
        _ => {
            return Err(format!(
                "'{left}' {op} '{right}' is not a comparison the walk makes"
            ))
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_variable_reads_whatever_case_names_it() {
        let vars: Vars = [(key("Volume2"), Value::Known("5".into()))].into();
        assert_eq!(read(&vars, "volume2"), Ok("5".to_string()));
        assert_eq!(read(&vars, "VOLUME2"), Ok("5".to_string()));
    }
}
