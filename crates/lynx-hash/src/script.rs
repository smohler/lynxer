//! C# scripts: the names a script uses sit in its string literals
//! (`app.SetVariable("STATUS.mode", ...)`, `@"Methods\PARTS\LOAD.met"`) and
//! its comments, so each literal is rewritten as a value, each comment as
//! running text, and the code around them is kept.
use crate::model::Mapper;

/// What a span of a script is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Span {
    Literal,
    Comment,
}

/// `code` with the names in its string literals and comments hashed.
pub fn rewrite(code: &str, map: &mut Mapper) -> String {
    spans(code, |span, text| match span {
        Span::Literal => map.value(text).unwrap_or_else(|| text.to_string()),
        Span::Comment => map.words(text),
    })
}

/// The literals and comments of `code`, one a line: what a reader sees.
pub fn text(code: &str) -> String {
    let mut out = String::new();
    spans(code, |_, text| {
        out.push_str(text);
        out.push('\n');
        text.to_string()
    });
    out
}

/// `code` with each literal's content and each comment replaced by what
/// `each` makes of it.
fn spans(code: &str, mut each: impl FnMut(Span, &str) -> String) -> String {
    let chars: Vec<char> = code.chars().collect();
    let mut out = String::with_capacity(code.len());
    let mut i = 0;
    while i < chars.len() {
        let Some((open, (close, past), span)) = at(&chars, i) else {
            out.push(chars[i]);
            i += 1;
            continue;
        };
        out.extend(&chars[i..open]);
        let content: String = chars[open..close].iter().collect();
        out.push_str(&match chars[i] {
            '\'' => content,
            _ => each(span, &content),
        });
        out.extend(&chars[close..past]);
        i = past;
    }
    out
}

/// The span starting at `i`, if one does: where its content opens, where
/// it closes and where the span ends. A char literal counts as a comment
/// left as it is, so its quote opens no string.
#[allow(clippy::type_complexity)]
fn at(chars: &[char], i: usize) -> Option<(usize, (usize, usize), Span)> {
    let whole = |end: usize| (end, end);
    Some(match (chars[i], chars.get(i + 1).copied()) {
        ('/', Some('/')) => (i, whole(until(chars, i, "\n")), Span::Comment),
        ('/', Some('*')) => (i, whole(until(chars, i + 2, "*/")), Span::Comment),
        ('\'', _) => (i, whole(quoted(chars, i + 1, '\'', false).0), Span::Comment),
        ('@', Some('"')) => (i + 2, inner(quoted(chars, i + 2, '"', true)), Span::Literal),
        ('"', _) => (
            i + 1,
            inner(quoted(chars, i + 1, '"', false)),
            Span::Literal,
        ),
        _ => return None,
    })
}

/// The first string argument of each `SetVariable("...")` or
/// `GetVariableValue("...")`: the variables a script sets and reads.
pub fn variables(code: &str) -> Vec<String> {
    let mut out = Vec::new();
    for call in ["SetVariable(", "GetVariableValue("] {
        for (at, _) in code.match_indices(call) {
            let rest = code[at + call.len()..].trim_start();
            let rest = rest.strip_prefix('@').unwrap_or(rest);
            let name = rest.strip_prefix('"').and_then(|r| r.split_once('"'));
            out.extend(name.map(|(n, _)| n.to_string()));
        }
    }
    out
}

/// A literal's (content end, past) from [`quoted`]'s (past, content end).
fn inner((past, end): (usize, usize)) -> (usize, usize) {
    (end, past)
}

/// Index just past the first `end` at or after `from`, or the end.
fn until(chars: &[char], from: usize, end: &str) -> usize {
    let end: Vec<char> = end.chars().collect();
    (from..chars.len())
        .find(|&j| chars[j..].starts_with(&end))
        .map_or(chars.len(), |j| j + end.len())
}

/// The index past a literal opened just before `from`, and where its
/// content ends. A verbatim string escapes a quote by doubling it.
fn quoted(chars: &[char], from: usize, quote: char, verbatim: bool) -> (usize, usize) {
    let mut j = from;
    while j < chars.len() {
        match chars[j] {
            '\\' if !verbatim => j += 2,
            c if c == quote && verbatim && chars.get(j + 1) == Some(&quote) => j += 2,
            c if c == quote => return (j + 1, j),
            '\n' if !verbatim => break,
            _ => j += 1,
        }
    }
    (j.min(chars.len()), j.min(chars.len()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Key, Names};

    #[test]
    fn literals_and_comments_change_and_code_does_not() {
        let names = Names {
            variables: ["status.mode".to_string()].into(),
            files: ["parts".to_string()].into(),
            ..Names::default()
        };
        let mut key = Key::new("pepper");
        let (status, parts) = (key.token("status.mode"), key.token("parts"));
        let mut map = Mapper {
            names: &names,
            key: &mut key,
            strip: false,
        };
        let code = "// \"STATUS.mode\"\napp.SetVariable(\"STATUS.mode\", 'x');\nvar p = @\"a\\PARTS\\\"\"\"; /* \"PARTS\" */ s = \"\\\"\"; int parts;";
        let out = rewrite(code, &mut map);
        let want = format!("// \"{status}\"\napp.SetVariable(\"{status}\", 'x');\nvar p = @\"a\\{parts}\\\"\"\"; /* \"{parts}\" */ s = \"\\\"\"; int parts;");
        assert_eq!(out, want);
        assert_eq!(variables(code), ["STATUS.mode"]);
        assert!(!text(code).contains("int parts"));
    }
}
