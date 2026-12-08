//! Records of a MethodManager XML file edited as text, so what stays keeps
//! MethodManager's own bytes (declarations, number formats, element order)
//! instead of a serde round trip.
use quick_xml::events::Event;
use quick_xml::Reader;

pub use crate::model::bundle::Span;

/// `xml` without the `<tag>` records whose direct `Name` and `Id` children
/// fail `keep(name, id)`. Records may sit at any depth.
pub fn prune(
    xml: &str,
    tag: &str,
    keep: impl Fn(&str, &str) -> bool,
) -> Result<String, quick_xml::Error> {
    let mut out = String::new();
    let mut at = 0;
    for span in spans(xml, tag)?.iter().filter(|s| !keep(&s.name, &s.id)) {
        // Take the record's indentation and line break with it.
        let start = xml[..span.start].trim_end().len();
        out.push_str(&xml[at..start]);
        at = span.end;
    }
    out.push_str(&xml[at..]);
    Ok(out)
}

/// `record` appended inside the last `<container>` element, indented one
/// level below it. A self-closing `<container/>` is opened up.
pub fn insert(xml: &str, container: &str, record: &str) -> Option<String> {
    let close = format!("</{container}>");
    if let Some(at) = xml.rfind(&close) {
        let line = xml[..at].rfind('\n').map_or(0, |n| n + 1);
        let indent = &xml[line..at];
        let head = xml[..at].trim_end();
        return Some(format!(
            "{head}\n{indent}  {record}\n{indent}{}",
            &xml[at..]
        ));
    }
    let open = xml.find(&format!("<{container}"))?;
    let end = open + xml[open..].find("/>")?;
    let line = xml[..open].rfind('\n').map_or(0, |n| n + 1);
    let indent = &xml[line..open];
    let (before, after) = (&xml[..end], &xml[end + 2..]);
    Some(format!(
        "{before}>\n{indent}  {record}\n{indent}{close}{after}"
    ))
}

/// Every `<tag>` record, at any depth, in document order.
pub fn spans(xml: &str, tag: &str) -> Result<Vec<Span>, quick_xml::Error> {
    // Offsets count from the start of `xml`, past any BOM the reader skips.
    let bom = xml.len() - xml.trim_start_matches('\u{feff}').len();
    let mut reader = Reader::from_str(&xml[bom..]);
    let mut walk = Walk {
        tag: tag.as_bytes(),
        depth: 0,
        child: String::new(),
        span: blank(0),
        out: Vec::new(),
    };
    loop {
        let before = bom + reader.buffer_position() as usize;
        let event = reader.read_event()?;
        if let Event::Eof = event {
            return Ok(walk.out);
        }
        walk.on(event, before, bom + reader.buffer_position() as usize)?;
    }
}

/// Where the reader is: inside a record (depth > 0) and which child.
struct Walk<'a> {
    tag: &'a [u8],
    depth: usize,
    child: String,
    span: Span,
    out: Vec<Span>,
}

impl Walk<'_> {
    fn on(&mut self, event: Event, before: usize, after: usize) -> Result<(), quick_xml::Error> {
        match event {
            Event::Start(e) if self.depth == 0 && e.name().as_ref() == self.tag => {
                (self.depth, self.span) = (1, blank(before));
            }
            Event::Start(e) if self.depth > 0 => {
                self.depth += 1;
                self.child = String::from_utf8_lossy(e.name().as_ref()).into_owned();
            }
            Event::Text(t) if self.depth == 2 => match self.child.as_str() {
                "Name" => self.span.name = t.unescape()?.into_owned(),
                "Id" => self.span.id = t.unescape()?.into_owned(),
                _ => {}
            },
            Event::End(_) if self.depth > 0 => {
                self.depth -= 1;
                self.child.clear();
                if self.depth == 0 {
                    self.span.end = after;
                    self.out.push(self.span.clone());
                }
            }
            Event::Empty(e) if self.depth == 0 && e.name().as_ref() == self.tag => {
                self.out.push(Span {
                    end: after,
                    ..blank(before)
                });
            }
            _ => {}
        }
        Ok(())
    }
}

fn blank(start: usize) -> Span {
    Span {
        name: String::new(),
        id: String::new(),
        start,
        end: start,
    }
}

#[cfg(test)]
mod tests {
    use super::{insert, prune};

    #[test]
    fn drops_records_with_their_lines() {
        let xml = "<?xml version=\"1.0\"?>\n<A>\n  <R>\n    <Name>x</Name>\n  </R>\n  <R>\n    <Name>y</Name>\n    <Inner><Name>z</Name></Inner>\n  </R>\n</A>";
        let out = prune(xml, "R", |name, _| name == "y").unwrap();
        assert_eq!(
            out,
            "<?xml version=\"1.0\"?>\n<A>\n  <R>\n    <Name>y</Name>\n    <Inner><Name>z</Name></Inner>\n  </R>\n</A>"
        );
    }

    #[test]
    fn matches_ids_and_keeps_the_bom() {
        let xml = "\u{feff}<A><R><Id>1</Id></R><R><Id>2</Id></R></A>";
        assert_eq!(
            prune(xml, "R", |_, id| id == "2").unwrap(),
            "\u{feff}<A><R><Id>2</Id></R></A>"
        );
    }

    #[test]
    fn inserts_inside_open_and_self_closing_containers() {
        let open = "<A>\n  <R>1</R>\n</A>\n";
        assert_eq!(
            insert(open, "A", "<R>2</R>").unwrap(),
            "<A>\n  <R>1</R>\n  <R>2</R>\n</A>\n"
        );
        let empty = "<?xml?>\n<A v=\"0\"/>";
        assert_eq!(
            insert(empty, "A", "<R>2</R>").unwrap(),
            "<?xml?>\n<A v=\"0\">\n  <R>2</R>\n</A>"
        );
    }
}
