//! Reads a file of dimensions, version 1, and refuses everything else with a plain message.
//! Provenance: original code after docs/format.md and format/pdf2sc-1.schema.json of this repository.

use crate::general::General;
use crate::{rules, short};
use serde::{Deserialize, Deserializer, Serialize};

/// As format/check.js: a larger file is refused before it is read.
pub const MAX_BYTES: usize = 2 * 1024 * 1024;

#[derive(Deserialize, Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Length,
    Diameter,
    Radius,
    Angle,
    Note,
}

#[derive(Deserialize, Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Unit {
    Mm,
    Inch,
    Degree,
}

impl Unit {
    /// The unit as SolidCraft's expressions write it.
    pub fn sign(self) -> &'static str {
        match self {
            Unit::Mm => "mm",
            Unit::Inch => "in",
            Unit::Degree => "deg",
        }
    }

    /// How many mm or degrees one of it is: SolidCraft replies in these.
    pub fn factor(self) -> f64 {
        if self == Unit::Inch { 25.4 } else { 1.0 }
    }
}

/// Who said the unit of the drawing.
#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum UnitFrom {
    Person,
    Drawing,
    LastTime,
    Default,
}

#[derive(Deserialize, Serialize, Clone, Copy, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Tolerance {
    pub upper: f64,
    pub lower: f64,
}

/// A field that may be null but has to be there: serde alone takes a missing one for null.
pub fn given<'de, D: Deserializer<'de>, T: Deserialize<'de>>(d: D) -> Result<Option<T>, D::Error> {
    Option::deserialize(d)
}

/// A field that may be missing, but not null.
fn maybe<'de, D: Deserializer<'de>, T: Deserialize<'de>>(d: D) -> Result<Option<T>, D::Error> {
    T::deserialize(d).map(Some)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct File {
    #[serde(rename = "format")]
    _format: String,
    #[serde(rename = "version")]
    _version: f64,
    pub drawing: Drawing,
    pub dimensions: Vec<Dimension>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Drawing {
    pub sha256: String,
    #[serde(deserialize_with = "given")]
    pub file_name: Option<String>,
    #[serde(rename = "kind")]
    pub _kind: DrawingKind,
    pub page: Page,
    pub turn: f64,
    #[serde(deserialize_with = "given")]
    pub unit: Option<Unit>,
    /// None in a file from before it was added.
    #[serde(default, deserialize_with = "maybe")]
    pub unit_from: Option<UnitFrom>,
    /// None when nobody said one, and in a file from before it was added.
    #[serde(default, deserialize_with = "maybe")]
    pub general_tolerance: Option<General>,
    #[serde(deserialize_with = "given")]
    pub scale: Option<Scale>,
    pub title_block: TitleBlock,
    pub views: Vec<View>,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DrawingKind {
    Pdf,
    Png,
    Jpeg,
    Webp,
    Gif,
    Bmp,
    Avif,
    Heic,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PageUnit {
    Pt,
    Px,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Page {
    pub number: f64,
    pub of: f64,
    pub width: f64,
    pub height: f64,
    #[serde(rename = "unit")]
    pub _unit: PageUnit,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scale {
    pub from: [f64; 2],
    pub to: [f64; 2],
    pub distance: f64,
    pub text: String,
}

#[derive(Deserialize)]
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

#[derive(Deserialize)]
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

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Along {
    Horizontal,
    Vertical,
}

#[derive(Deserialize)]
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

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LinesUp {
    pub view: String,
    #[serde(rename = "along")]
    pub _along: Along,
}

#[derive(Deserialize, Serialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum About {
    Thread,
    Material,
    Depth,
    Surface,
    Other,
}

/// A size that gets no general tolerance.
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Reference,
    Basic,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Who {
    Person,
    Reader,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReadBy {
    pub who: Who,
    #[serde(deserialize_with = "given")]
    pub name: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct First {
    #[serde(deserialize_with = "given")]
    pub text: Option<String>,
    #[serde(deserialize_with = "given")]
    pub value: Option<f64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dimension {
    pub id: String,
    /// Random, for this one mark; none in a file from before it was added.
    #[serde(default, deserialize_with = "maybe")]
    pub key: Option<String>,
    pub kind: Kind,
    #[serde(deserialize_with = "given")]
    pub about: Option<About>,
    #[serde(deserialize_with = "given")]
    pub name: Option<String>,
    #[serde(deserialize_with = "given")]
    pub text: Option<String>,
    #[serde(deserialize_with = "given")]
    pub value: Option<f64>,
    #[serde(deserialize_with = "given")]
    pub unit: Option<Unit>,
    #[serde(deserialize_with = "given")]
    pub tolerance: Option<Tolerance>,
    /// None for an ordinary size.
    #[serde(default, deserialize_with = "maybe")]
    pub role: Option<Role>,
    pub count: f64,
    pub points: Vec<[f64; 2]>,
    #[serde(deserialize_with = "given")]
    pub view: Option<String>,
    pub read_by: ReadBy,
    #[serde(deserialize_with = "given")]
    pub confidence: Option<f64>,
    pub doubtful: bool,
    pub other_readings: Vec<String>,
    #[serde(deserialize_with = "given")]
    pub corrected_from: Option<First>,
    pub confirmed: bool,
}

/// Why a file is not taken.
#[derive(Debug, PartialEq, Eq)]
pub enum Refused {
    /// It is broken, or it is something else.
    Broken(String),
    /// It is right, but not for this plugin.
    NotForUs(String),
}

#[derive(Deserialize)]
struct Head {
    format: String,
    version: f64,
}

const OTHER: &str = "This is not a file of pdf2sc. Choose the file that the web page saved: its name ends in .pdf2sc.json.";

const WITH_PICTURE: &str = "This file holds the picture too, and the plugin takes only the sizes. Open it on the web page, press \"Save only the sizes\" in step 3 and choose that file: its name ends in .pdf2sc.json.";

/// What to say of a file above the limit, by its first bytes.
pub fn too_large(start: &[u8]) -> &'static str {
    if has_picture(start) {
        WITH_PICTURE
    } else {
        "The file is too large: a file of pdf2sc has at most 2 MB."
    }
}

/// Whether it is a work with its picture: docs/format.md puts `format` first, so its start is enough.
fn has_picture(bytes: &[u8]) -> bool {
    let mut rest = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    for word in ["{", "\"format\"", ":", "\"pdf2sc-work\""] {
        let Some(after) = rest.trim_ascii_start().strip_prefix(word.as_bytes()) else {
            return false;
        };
        rest = after;
    }
    true
}

/// The file, checked against the format.
pub fn read(bytes: &[u8]) -> Result<File, Refused> {
    let broken = |text: String| Refused::Broken(text);
    if has_picture(bytes) {
        return Err(Refused::NotForUs(WITH_PICTURE.into()));
    }
    if bytes.len() > MAX_BYTES {
        return Err(broken(too_large(bytes).into()));
    }
    let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    let head: Head = serde_json::from_slice(bytes).map_err(|e| {
        broken(if e.is_data() {
            OTHER.into()
        } else {
            format!("The file is damaged, or it is another kind of file. {OTHER}")
        })
    })?;
    if head.format != "pdf2sc-dimensions" {
        return Err(broken(OTHER.into()));
    }
    if head.version > 1.0 && head.version.fract() == 0.0 {
        return Err(Refused::NotForUs(format!(
            "The file has version {} of the format, and this plugin knows only version 1. Install a newer pdf2sc plugin.",
            head.version
        )));
    }
    if head.version != 1.0 {
        return Err(broken(
            "The file does not say which version of the format it has.".into(),
        ));
    }
    let changed = |detail: &str| {
        broken(format!(
            "The file is damaged or was changed by hand. Save it again on the web page. What is wrong: {}",
            short(detail, 160)
        ))
    };
    let file: File = serde_json::from_slice(bytes).map_err(|e| changed(&e.to_string()))?;
    rules::check(&file).map_err(|e| changed(&e))?;
    if file.dimensions.len() > crate::MAX_ROWS {
        return Err(Refused::NotForUs(format!(
            "The file has {} dimensions, and this plugin takes at most {}. Split them into two files on the web page.",
            file.dimensions.len(),
            crate::MAX_ROWS
        )));
    }
    Ok(file)
}
