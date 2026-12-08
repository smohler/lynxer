// src/model/configuration/mod.rs
pub mod hardware;
pub mod warp3;
pub mod worktable;
use crate::model::traits::MM4File;
use arbitrary::Arbitrary;
use serde::{Deserialize, Serialize};

impl MM4File for ServerConfig {}

/// ServerConfig
/// This struct is used to store the configuration of the server
/// an example file looks like...
/*
 <Complex name="Root" type="MethodManager.DX.Models.MMServerSettings, MethodManager.DX">
  <Properties>
    <Simple name="TcpServerEnabled" value="False" />
    <Simple name="TcpServerAddress" value="" />
    <Simple name="TcpServerPort" value="47000" />
    <Simple name="TraceOn" value="False" />
    <Simple name="EnableAllUserLevels" value="False" />
  </Properties>
</Complex>
*/

#[derive(Debug, Clone, Default, Serialize, Deserialize, Arbitrary)]
#[serde(rename = "Complex")]
pub struct ServerConfig {
    #[serde(rename = "@name")]
    pub name: String,
    #[serde(rename = "@type")]
    pub server_type: String,
    #[serde(rename = "Properties")]
    properties: Properties,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Arbitrary)]
struct Properties {
    #[serde(rename = "Simple")]
    simple: Vec<Simple>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Arbitrary)]
struct Simple {
    #[serde(rename = "@name")]
    name: String,
    #[serde(rename = "@value")]
    value: String,
}
