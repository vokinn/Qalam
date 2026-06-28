use crate::font::GlyphRasterizer;
use std::collections::HashMap;

pub const ATLAS_SIZE: u32 = 1024;
const PAD: u32 = 1;

#[derive(thiserror::Error, Debug)]
pub enum AtlasError {
    #[error("glyph atlas is full")]
    Full,
}

#[derive(Clone, Copy)]
pub struct GlyphInfo {
    pub uv: [f32; 4],
    pub size: [f32; 2],
    pub advance: f32,
    pub bearing: [f32; 2],
}

#[derive(Default)]
struct Shelf {
    cursor_x: u32,
    shelf_y: u32,
    shelf_h: u32,
}

pub struct GlyphAtlas {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    sampler: wgpu::Sampler,
    shelf: Shelf,
    cache: HashMap<(char, u32), GlyphInfo>,
}

impl GlyphAtlas {
    pub fn new(device: &wgpu::Device) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("glyph_atlas"),
            size: wgpu::Extent3d {
                width: ATLAS_SIZE,
                height: ATLAS_SIZE,
                depth_or_array_layers: 1,
            },

            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("glyph_atlas_sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });

        Self {
            texture,
            view,
            sampler,
            shelf: Shelf::default(),
            cache: HashMap::new(),
        }
    }

    pub fn bind_group_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("glyph_atlas_bind_group_layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },

                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        })
    }

    pub fn bind_group(
        &self,
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
    ) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("glyph_atlas_bind_group"),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&self.view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        })
    }

    pub fn write_region(
        &self,
        queue: &wgpu::Queue,
        x: u32,
        y: u32,
        width: u32,
        height: u32,
        data: &[u8],
    ) {
        debug_assert_eq!(data.len(), (width * height) as usize);
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d { x, y, z: 0 },
                aspect: wgpu::TextureAspect::All,
            },
            data,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width),
                rows_per_image: Some(height),
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
    }

    fn reserve(&mut self, width: u32, height: u32) -> Option<(u32, u32)> {
        if self.shelf.cursor_x + width + PAD > ATLAS_SIZE {
            self.shelf.shelf_y += self.shelf.shelf_h + PAD;
            self.shelf.cursor_x = 0;
            self.shelf.shelf_h = 0;
        }

        if self.shelf.shelf_y + height + PAD > ATLAS_SIZE {
            return None;
        }

        let origin = (self.shelf.cursor_x, self.shelf.shelf_y);
        self.shelf.cursor_x += width + PAD;
        self.shelf.shelf_h = self.shelf.shelf_h.max(height);
        Some(origin)
    }

    pub fn glyph(
        &mut self,
        queue: &wgpu::Queue,
        raster: &dyn GlyphRasterizer,
        ch: char,
        px: f32,
    ) -> Result<GlyphInfo, AtlasError> {
        let key = (ch, px.to_bits());
        if let Some(info) = self.cache.get(&key) {
            return Ok(*info);
        }

        let glyph = raster.rasterize(ch, px);
        let (width, height) = (glyph.width as u32, glyph.height as u32);

        let (x, y) = if width > 0 && height > 0 {
            let (x, y) = self.reserve(width, height).ok_or(AtlasError::Full)?;
            self.write_region(queue, x, y, width, height, &glyph.coverage);
            (x, y)
        } else {
            (0, 0)
        };

        let atlas = ATLAS_SIZE as f32;
        let info = GlyphInfo {
            uv: [
                x as f32 / atlas,
                y as f32 / atlas,
                (x + width) as f32 / atlas,
                (y + height) as f32 / atlas,
            ],
            size: [glyph.width as f32, glyph.height as f32],
            advance: glyph.advance,
            bearing: glyph.bearing,
        };
        self.cache.insert(key, info);
        Ok(info)
    }
}
