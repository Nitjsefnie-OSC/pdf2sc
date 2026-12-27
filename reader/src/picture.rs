//! Paints one page as a PNG picture, so that a person sees the drawing behind its lines.
//! Provenance: original code on the public interface of hayro (MIT or Apache-2.0).

use crate::{Drawing, Refusal};
use hayro::hayro_interpret::InterpreterSettings;
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::{PixmapSettings, RenderCache, RenderSettings, render};

/// Two pixels for each point, 144 to the inch: the thinnest lines and the numbers of a sheet stay sharp.
const SCALE: f32 = 2.0;
/// A larger page gets fewer pixels for each point: the picture is held in memory, four bytes for each pixel.
const MOST_PIXELS: f32 = 8000.0;

pub struct Picture {
    pub png: Vec<u8>,
    pub pixels: [u32; 2],
}

impl Drawing {
    /// Page `number` (from 0) as a picture; `None` when no PNG could be made of it.
    pub fn paint(&self, number: usize) -> Result<Option<Picture>, Refusal> {
        let page = self.page(number)?;
        let (width, height) = page.render_dimensions();
        let scale = SCALE.min(MOST_PIXELS / width.max(height));
        // A very long and narrow page would lose its shorter side.
        if width.min(height) * scale < 1.0 {
            return Ok(None);
        }
        let settings = PixmapSettings {
            x_scale: scale,
            y_scale: scale,
            bg_color: WHITE,
        };
        let picture = render(
            page,
            &RenderCache::new(),
            &InterpreterSettings::default(),
            &RenderSettings::default(),
            &settings,
        );
        let pixels = [u32::from(picture.width()), u32::from(picture.height())];
        Ok(picture.into_png().ok().map(|png| Picture { png, pixels }))
    }
}
