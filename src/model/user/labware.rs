//src/model/labware.rs
use crate::model::user::plate::Plate;
use crate::model::user::tips::Tipbox;
use arbitrary::Arbitrary;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Arbitrary)]
pub struct LabwareCollection {
    pub labware: Vec<Labware>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Arbitrary)]
pub enum LabwareCategory {
    Plate,
    Tipbox,
    Waste,
    Reservoir,
}

#[derive(Debug, Clone, Serialize, Deserialize, Arbitrary)]
#[serde(tag = "Category")]
pub enum Labware {
    Tipbox(Tipbox),
    Plate(Plate),
    Waste(Plate),
    Reservoir(Plate),
}
