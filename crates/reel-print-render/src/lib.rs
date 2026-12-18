//! Rendering primitives over caller-supplied page data and fonts.

use serde::{Deserialize, Serialize};

pub mod packet;
pub mod pages;
pub mod pdf;
pub mod vector;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Page {
    pub entry: String,
    pub kind: String,
    pub width: f32,
    pub height: f32,
    pub source_band: Option<[f32; 2]>,
}
