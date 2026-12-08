// src/model/workspace/mod.rs
pub mod iolabels;
pub mod order;
pub mod recent;
pub mod scripts;
pub mod settings;
pub mod variables;

use crate::model::traits::MM4File;
use crate::model::workspace::{
    iolabels::IoLabels, scripts::CustomScriptDependencies, settings::WorkspaceSettings,
    variables::WorkspaceVariables,
};
use arbitrary::Arbitrary;
use serde::{Deserialize, Serialize};

#[derive(Arbitrary, Debug)]
pub struct Workspace {
    pub settings: WorkspaceSettings,
    pub scripts: CustomScriptDependencies,
    pub iolabels: IoLabels,
    pub variables: WorkspaceVariables,
    pub name: String,
    pub devices: Vec<Device>,
}

impl MM4File for MM4Workspace {}
#[derive(Debug, Clone, Default, Serialize, Deserialize, Arbitrary)]
#[serde(rename = "Workspace")]
pub struct MM4Workspace {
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
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Devices")]
    pub devices: Devices,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Arbitrary)]
pub struct Devices {
    #[serde(rename = "Device")]
    pub device: Vec<Device>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Arbitrary, PartialEq)]
pub struct Device {
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Id")]
    pub id: String,
    #[serde(rename = "ClassId")]
    pub class_id: String,
    #[serde(rename = "ClassName")]
    pub class_name: String,
    #[serde(rename = "DeviceType")]
    pub device_type: String,
}

#[test]
fn test_parse_xml() {
    use serde_xml_rs::from_str;
    let xml = r#"<?xml version="1.0" encoding="utf-8"?>
<Workspace xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xmlns:xsd="http://www.w3.org/2001/XMLSchema">
  <Name>LM400</Name>
  <Devices>
    <Device>
      <Name>Logic</Name>
      <Id>05fb9ae8-0bef-44ae-939d-9bcda4238c84</Id>
      <ClassId>96875bc4-0900-4418-84f2-2d6069cb78fb</ClassId>
      <ClassName>Core</ClassName>
      <DeviceType>MethodManager.CoreDevice.Device.MMCoreDevice</DeviceType>
    </Device>
    <Device>
      <Name>Lynx</Name>
      <Id>2776287b-aaeb-4fcc-9481-c994542e4ade</Id>
      <ClassId>7d57d0f8-0b50-462e-a49e-baf3eb24b66b</ClassId>
      <ClassName>Liquid Handler Device</ClassName>
      <DeviceType>MMRobotDevices.MMLiquidHandler</DeviceType>
    </Device>
  </Devices>
</Workspace>
"#;

    let workspace: MM4Workspace = from_str(xml).unwrap();
    println!("{:?}", workspace);
}
