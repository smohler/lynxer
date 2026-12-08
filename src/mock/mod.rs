//! `lynxer mock`: seeded generator of synthetic Lynx instruments and the
//! methods written on them. Specified by `tests/features/tool/mock.feature`.
pub mod catalog;
pub mod cover;
pub mod devices;
pub mod dims;
pub mod errors;
pub mod extras;
pub mod instrument;
pub mod labware;
pub mod method;
pub mod parts;
pub mod profiles;
pub mod rig;
pub mod run;
pub mod script;
pub mod sibling;
pub mod stamp;
pub mod tips;
pub mod variables;
pub mod workspace;
pub mod worktable;
pub mod write;

pub const XSI: &str = "http://www.w3.org/2001/XMLSchema-instance";
pub const XSD: &str = "http://www.w3.org/2001/XMLSchema";
