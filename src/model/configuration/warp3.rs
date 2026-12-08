//! Warp3 motor-controller configuration (`Warp3Configuration` root): the
//! per-axis `* Axis.xml`, `BarCode Z*.xml`, `* Head.xml` and `MultiTool.xml`
//! files under `Configuration/`.
use crate::model::traits::MM4File;
use arbitrary::Arbitrary;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

impl MM4File for Warp3Config {}

/// Flat `tag -> text` record; root attributes live under `@`-prefixed keys.
///
/// The 43 fixture files share 50 settings and vary in 30 more by axis role
/// and controller generation. Three typed structs per role each dropped
/// fields, and nothing reads individual settings yet, so a map is lossless.
// ponytail: BTreeMap alphabetizes on write; .NET XmlSerializer is
// order-insensitive. Use an ordered map if byte-faithful output matters.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, Arbitrary)]
#[serde(rename = "Warp3Configuration")]
pub struct Warp3Config(pub BTreeMap<String, String>);
