//! Parse state for the method reader: where in the property bag the reader
//! is, which element an event names, and the attributes it reads.

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ParseState {
    Root,
    Properties,
    Collection,
    Items,
    Complex,
    Dictionary,
    DictItems,
    DictItem,
    Simple,
}

/// The element an event names; every other element is `Other`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tag {
    Complex,
    Properties,
    Collection,
    Items,
    Dictionary,
    Item,
    Simple,
    Null,
    Other,
}

impl Tag {
    pub fn of(name: &[u8]) -> Self {
        match name {
            b"Complex" => Tag::Complex,
            b"Properties" => Tag::Properties,
            b"Collection" => Tag::Collection,
            b"Items" => Tag::Items,
            b"Dictionary" => Tag::Dictionary,
            b"Item" => Tag::Item,
            b"Simple" => Tag::Simple,
            b"Null" => Tag::Null,
            _ => Tag::Other,
        }
    }
}

/// The only attributes the reader looks at, unescaped. A repeated
/// attribute keeps its last value.
#[derive(Debug, Default)]
pub struct Attrs {
    pub name: Option<String>,
    pub value: Option<String>,
    /// The `type` attribute.
    pub kind: Option<String>,
}
