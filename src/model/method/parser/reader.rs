//! XML reader for Lynx methods: quick-xml events driven through the
//! property-bag state machine (`steps.rs`) or, inside
//! `WorktableResourceMaps`, the resource-map sub-parser (`maps.rs`).

use super::state::{Attrs, ParseState, Tag};
use crate::model::method::resource::{LabwareStack, LabwareStackElem, WorktableResourceMap};
use crate::model::method::{
    MM4Method, ParameterDictionary, ParameterItem, SimpleParameter, Step, StepProperties,
    StepsCollection,
};
use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use std::io::BufRead;

/// Where the reader's events come from: a file read through a buffer, or
/// text already in memory, read in place.
pub trait Events {
    fn next(&mut self) -> Result<Event<'_>, quick_xml::Error>;
}

/// Events copied out of a buffered reader.
pub struct Buffered<R: BufRead> {
    reader: Reader<R>,
    buf: Vec<u8>,
}

impl<R: BufRead> Buffered<R> {
    pub fn new(reader: R) -> Self {
        let mut reader = Reader::from_reader(reader);
        reader.config_mut().trim_text(true);
        Self {
            reader,
            buf: Vec::new(),
        }
    }
}

impl<R: BufRead> Events for Buffered<R> {
    fn next(&mut self) -> Result<Event<'_>, quick_xml::Error> {
        self.buf.clear();
        self.reader.read_event_into(&mut self.buf)
    }
}

/// Events borrowed from text in memory: nothing is copied.
pub struct InPlace<'a>(Reader<&'a [u8]>);

impl<'a> InPlace<'a> {
    pub fn new(text: &'a str) -> Self {
        let mut reader = Reader::from_str(text);
        reader.config_mut().trim_text(true);
        Self(reader)
    }
}

impl Events for InPlace<'_> {
    fn next(&mut self) -> Result<Event<'_>, quick_xml::Error> {
        self.0.read_event()
    }
}

pub struct MethodReader {
    pub(super) stack: Vec<ParseState>,
    pub(super) current_method: MM4Method,
    pub(super) current_step: Step,
    pub(super) current_step_props: StepProperties,
    pub(super) current_collection: StepsCollection,
    pub(super) current_param_dict: ParameterDictionary,
    pub(super) current_param_item: ParameterItem,
    pub(super) current_simple_params: Vec<SimpleParameter>,
    // WorktableResourceMaps sub-parser state. While `rm_collection_depth > 0`
    // the main state machine is bypassed entirely, so resource-map complexes
    // never leak into the steps collection.
    pub(super) rm_collection_depth: usize,
    pub(super) rm_complex_depth: usize,
    pub(super) current_rm: WorktableResourceMap,
    pub(super) current_rm_stack: LabwareStack,
    pub(super) current_rm_elem: LabwareStackElem,
}

impl MethodReader {
    pub fn new() -> Self {
        Self {
            stack: vec![ParseState::Root],
            current_method: MM4Method::default(),
            current_step: Step::default(),
            current_step_props: StepProperties::default(),
            current_collection: super::steps::fresh_collection(),
            current_param_dict: ParameterDictionary::default(),
            current_param_item: ParameterItem::default(),
            current_simple_params: Vec::new(),
            rm_collection_depth: 0,
            rm_complex_depth: 0,
            current_rm: WorktableResourceMap::default(),
            current_rm_stack: LabwareStack::default(),
            current_rm_elem: LabwareStackElem::default(),
        }
    }

    pub fn parse(&mut self, events: &mut impl Events) -> Result<MM4Method, String> {
        loop {
            let event = events
                .next()
                .map_err(|e| format!("Error parsing XML: {:?}", e))?;
            match event {
                Event::Start(e) => {
                    let (tag, attrs) = (Tag::of(e.name().as_ref()), attributes(&e));
                    self.handle_start(tag, attrs);
                }
                Event::End(e) => self.handle_end(Tag::of(e.name().as_ref())),
                Event::Empty(e) => {
                    let (tag, attrs) = (Tag::of(e.name().as_ref()), attributes(&e));
                    self.handle_start(tag, attrs);
                    self.handle_end(tag);
                }
                Event::Eof => break,
                _ => {}
            }
        }
        // Ensure we have at least one steps collection
        if self.current_method.properties.collections.is_empty() {
            let collection = std::mem::take(&mut self.current_collection);
            self.current_method.properties.collections.push(collection);
        }
        Ok(std::mem::take(&mut self.current_method))
    }

    fn handle_start(&mut self, tag: Tag, attrs: Attrs) {
        match self.rm_collection_depth > 0 {
            true => self.handle_rm_start(tag, attrs),
            false => self.handle_step_start(tag, attrs),
        }
    }

    fn handle_end(&mut self, tag: Tag) {
        match self.rm_collection_depth > 0 {
            true => self.handle_rm_end(tag),
            false => self.handle_step_end(tag),
        }
    }
}

/// The `name`, `value` and `type` attributes of an element, unescaped so
/// values hold real text; the writer re-escapes symmetrically on export.
fn attributes(e: &BytesStart) -> Attrs {
    let mut attrs = Attrs::default();
    for attr in e.attributes().flatten() {
        let slot = match attr.key.as_ref() {
            b"name" => &mut attrs.name,
            b"value" => &mut attrs.value,
            b"type" => &mut attrs.kind,
            _ => continue,
        };
        let value = attr
            .unescape_value()
            .map(|v| v.into_owned())
            .unwrap_or_else(|_| String::from_utf8_lossy(&attr.value).into_owned());
        *slot = Some(value);
    }
    attrs
}
