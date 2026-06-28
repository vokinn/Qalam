use fontdue::{Font, FontSettings};

pub struct RasterizedGlyph {
    pub width: usize,
    pub height: usize,
    pub coverage: Vec<u8>,
    pub advance: f32,
    pub bearing: [f32; 2],
}

pub struct LineMetrics {
    pub ascent: f32,
    pub descent: f32,
    pub line_gap: f32,
}

impl LineMetrics {
    pub fn line_height(&self) -> f32 {
        self.ascent + self.descent + self.line_gap
    }
}

pub trait GlyphRasterizer {
    fn rasterize(&self, ch: char, px: f32) -> RasterizedGlyph;
    fn line_metrics(&self, px: f32) -> LineMetrics;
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

    fn line_metrics(&self, px: f32) -> LineMetrics {
        let metrics = self
            .font
            .horizontal_line_metrics(px)
            .expect("font has horizontal metrics");

        LineMetrics {
            ascent: metrics.ascent,
            descent: -metrics.descent,
            line_gap: metrics.line_gap,
        }
    }
}
