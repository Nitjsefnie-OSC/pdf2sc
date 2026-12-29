//! The fields of the title block and of the views in a file of dimensions.
//! Provenance: original code after docs/format.md of this repository.

use crate::file::given;
use serde::Deserialize;

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TitleBlock {
    #[serde(deserialize_with = "given")]
    pub part_name: Option<String>,
    #[serde(deserialize_with = "given")]
    pub drawing_number: Option<String>,
    #[serde(deserialize_with = "given")]
    pub revision: Option<String>,
    #[serde(deserialize_with = "given")]
    pub material: Option<String>,
    #[serde(deserialize_with = "given")]
    pub scale: Option<String>,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ViewKind {
    Front,
    Top,
    Bottom,
    Left,
    Right,
    Back,
    Section,
    Detail,
    Other,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Along {
    Horizontal,
    Vertical,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct View {
    pub id: String,
    #[serde(rename = "kind")]
    pub _kind: ViewKind,
    #[serde(deserialize_with = "given")]
    pub name: Option<String>,
    #[serde(rename = "box", deserialize_with = "given")]
    pub _box: Option<[f64; 4]>,
    pub lines_up_with: Vec<LinesUp>,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LinesUp {
    pub view: String,
    #[serde(rename = "along")]
    pub _along: Along,
}
