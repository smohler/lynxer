//src/model/workspace/device.rs
use crate::model::traits::MM4File;
use arbitrary::Arbitrary;
use serde::{Deserialize, Serialize};

impl MM4File for DeviceList {}

#[derive(Debug,Clone, Serialize, Deserialize, Arbitrary)]
pub struct DeviceList {
    pub Device: Vec<Device>,
}

#[derive(Debug,Clone, Serialize, Deserialize, Arbitrary)]
pub struct Device {
    pub Name: String,
    pub Id: String,
    pub ClassId: String,
    pub ClassName: String,
    pub DeviceType: String,
}
