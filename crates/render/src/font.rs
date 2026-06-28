use fontdue::{Font, FontSettings};

pub struct RasterizedGlyph {
    pub width: usize,
    pub height: usize,
    pub coverage: Vec<u8>,
    pub advance: f32,
    pub bearing: [f32; 2],
}

pub trait GlyphRasterizer {
    fn rasterize(&self, ch: char, px: f32) -> RasterizedGlyph;
    fn ascent(&self, px: f32) -> f32;
}

pub struct FontdueRasterizer {
    font: fontdue::Font,
}

impl FontdueRasterizer {
    pub fn new(ttf_bytes: &[u8]) -> Self {
        // used expect instead of an error enum here because the font is embedded
        let font =
            Font::from_bytes(ttf_bytes, FontSettings::default()).expect("font failed to parse");
        Self { font }
    }
}

impl GlyphRasterizer for FontdueRasterizer {
    fn rasterize(&self, ch: char, px: f32) -> RasterizedGlyph {
        let (metrics, coverage) = self.font.rasterize(ch, px);

        RasterizedGlyph {
            width: metrics.width,
            height: metrics.height,
            coverage,
            advance: metrics.advance_width,
            bearing: [
                metrics.xmin as f32,
                (metrics.height as i32 + metrics.ymin) as f32,
            ],
        }
    }

    fn ascent(&self, px: f32) -> f32 {
        self.font
            .horizontal_line_metrics(px)
            .map(|m| m.ascent)
            .unwrap_or(px)
    }
}
