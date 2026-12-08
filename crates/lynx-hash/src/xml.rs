//! Config files rewritten in place: only the text of leaf elements
//! (`<Name>Bench Feed</Name>`) changes; every other byte stays as MM4 wrote
//! it, so nothing a typed model would drop is lost.
use crate::model::Mapper;
use quick_xml::escape::{escape, unescape};

/// The text of every leaf element named `tag`, unescaped.
pub fn texts(xml: &str, tag: &str) -> Vec<String> {
    let mut out = Vec::new();
    leaves(xml, |name, text| {
        if name == tag {
            out.push(text.to_string());
        }
        None
    });
    out
}

/// Every leaf text and attribute value of `xml`, one a line: what it
/// says, without the element and attribute names MM4 defines.
pub fn values(xml: &str) -> String {
    let mut out = String::new();
    leaves(xml, |_, text| {
        out.push_str(text);
        out.push('\n');
        None
    });
    for tag in xml
        .split('<')
        .filter_map(|t| t.split_once('>'))
        .map(|t| t.0)
    {
        for value in tag.split("=\"").skip(1) {
            out.push_str(value.split('"').next().unwrap_or_default());
            out.push('\n');
        }
    }
    out
}

/// `xml` with each leaf element's text rewritten by `map`.
pub fn rewrite(xml: &str, map: &mut Mapper) -> String {
    leaves(xml, |_, text| map.value(text))
}

/// Walk the leaf elements of `xml`, replacing a text where `each` gives a
/// new one, and return the result.
fn leaves(xml: &str, mut each: impl FnMut(&str, &str) -> Option<String>) -> String {
    let mut out = String::with_capacity(xml.len());
    let mut rest = xml;
    while let Some(open) = rest.find('<') {
        let Some(close) = rest[open..].find('>').map(|c| open + c) else {
            break;
        };
        out.push_str(&rest[..=close]);
        let tag = &rest[open + 1..close];
        rest = &rest[close + 1..];
        let Some(name) = opening(tag) else {
            continue;
        };
        let end = rest.find('<').unwrap_or(rest.len());
        if !rest[end..].starts_with(&format!("</{name}>")) {
            continue;
        }
        let raw = &rest[..end];
        let text = unescape(raw).map(|t| t.into_owned());
        match text.ok().and_then(|t| each(name, &t)) {
            Some(new) => out.push_str(&escape(&new)),
            None => out.push_str(raw),
        }
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

/// The element name of an opening tag's inside (`Name`, `Item a="1"`);
/// `None` for a closing, empty, comment or declaration tag.
fn opening(tag: &str) -> Option<&str> {
    let first = tag.chars().next()?;
    if matches!(first, '/' | '?' | '!') || tag.ends_with('/') {
        return None;
    }
    tag.split_whitespace().next()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Key, Names};

    const CONFIG: &str = "<?xml version=\"1.0\"?>\n<A>\n  <Name>KA &amp; JN</Name>\n  <Gone />\n  <Item x=\"1\"><Name>Left</Name></Item>\n</A>";

    #[test]
    fn leaf_texts_change_and_nothing_else_does() {
        assert_eq!(texts(CONFIG, "Name"), ["KA & JN", "Left"]);
        let names = Names {
            names: ["ka & jn".to_string()].into(),
            ..Names::default()
        };
        let mut key = Key::new("pepper");
        let token = key.token("ka & jn");
        let mut map = Mapper {
            names: &names,
            key: &mut key,
            strip: false,
        };
        let out = rewrite(CONFIG, &mut map);
        assert_eq!(out, CONFIG.replace("KA &amp; JN", &token));
    }
}
