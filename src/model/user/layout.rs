//! `.worktable` files saved beside methods: the labware layout of one
//! worktable (`ArrayOfMMSerializableLabwareStack`), the same stack/element
//! shape a method's `WorktableResourceMaps` carries inline.
use crate::model::method::resource::LabwareStackElem;
use crate::model::traits::MM4File;
use arbitrary::Arbitrary;
use serde::{Deserialize, Serialize};

impl MM4File for LabwareLayout {}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, Arbitrary)]
#[serde(rename = "ArrayOfMMSerializableLabwareStack")]
pub struct LabwareLayout {
    #[serde(
        rename = "@xmlns:xsi",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub xmlns_xsi: Option<String>,
    #[serde(
        rename = "@xmlns:xsd",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub xmlns_xsd: Option<String>,
    #[serde(rename = "MMSerializableLabwareStack", default)]
    pub stacks: Vec<LayoutStack>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, Arbitrary)]
pub struct LayoutStack {
    #[serde(rename = "LabwareStackElems", default)]
    pub elements: LayoutElems,
    #[serde(rename = "LocationName")]
    pub location_name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, Arbitrary)]
pub struct LayoutElems {
    #[serde(rename = "MMLabwareVec", default)]
    pub items: Vec<LabwareStackElem>,
}
