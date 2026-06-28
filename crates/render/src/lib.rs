mod atlas;
mod buffer;
mod font;
mod instance;

use wgpu::util::DeviceExt;
use zerocopy::IntoBytes;

use crate::{
    atlas::{AtlasError, GlyphAtlas},
    buffer::Buffer,
    font::{FontdueRasterizer, GlyphRasterizer},
    instance::{Globals, QUAD_INDICES, QUAD_VERTICES, RectInstance},
};

const MARGIN_X: f32 = 8.0;

#[derive(thiserror::Error, Debug)]
pub enum RenderError {
    #[error(transparent)]
    Atlas(#[from] AtlasError),
}

pub struct Renderer {
    viewport: [f32; 2],
    pipeline: wgpu::RenderPipeline,
    quad_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,

    globals_buffer: wgpu::Buffer,
    globals_bind_group: wgpu::BindGroup,

    atlas: GlyphAtlas,
    atlas_bind_group: wgpu::BindGroup,

    instances: Vec<RectInstance>,
    instance_buffer: Buffer<RectInstance>,
    raster: FontdueRasterizer,
    font_px: f32,
}

impl Renderer {
    fn build_globals(
        device: &wgpu::Device,
        width: u32,
        height: u32,
    ) -> (wgpu::Buffer, wgpu::BindGroupLayout, wgpu::BindGroup) {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("globals_bind_group_layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let initial_globals = Globals {
            viewport: [width as f32, height as f32],
            padding: [0.0, 0.0],
        };

        let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("globals_uniform_buffer"),
            contents: initial_globals.as_bytes(),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("globals_bind_group"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: buffer.as_entire_binding(),
            }],
        });

        (buffer, layout, bind_group)
    }

    fn build_pipeline(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        globals_layout: &wgpu::BindGroupLayout,
        atlas_layout: &wgpu::BindGroupLayout,
    ) -> wgpu::RenderPipeline {
        let shader = device.create_shader_module(wgpu::include_wgsl!("shader.wgsl"));

        let quad_vertex_layout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<[f32; 2]>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[wgpu::VertexAttribute {
                offset: 0,
                shader_location: 0, // @location(0) corner: vec2<f32>
                format: wgpu::VertexFormat::Float32x2,
            }],
        };

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("render_pipeline_layout"),
            bind_group_layouts: &[Some(globals_layout), Some(atlas_layout)],
            immediate_size: 0,
        });

        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("render_pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[quad_vertex_layout, RectInstance::desc()],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },

            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),

            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                ..Default::default()
            },

            depth_stencil: None,
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview_mask: None,
            cache: None,
        })
    }

    fn build_quad_buffers(device: &wgpu::Device) -> (wgpu::Buffer, wgpu::Buffer) {
        let quad_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("quad_vertex_buffer"),
            contents: QUAD_VERTICES.as_bytes(),
            usage: wgpu::BufferUsages::VERTEX,
        });

        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("quad_index_buffer"),
            contents: QUAD_INDICES.as_bytes(),
            usage: wgpu::BufferUsages::INDEX,
        });

        (quad_buffer, index_buffer)
    }

    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        width: u32,
        height: u32,
    ) -> Result<Self, RenderError> {
        let (globals_buffer, globals_layout, globals_bind_group) =
            Self::build_globals(device, width, height);

        let atlas = GlyphAtlas::new(device);
        let atlas_layout = GlyphAtlas::bind_group_layout(device);
        let atlas_bind_group = atlas.bind_group(device, &atlas_layout);

        let pipeline = Self::build_pipeline(device, format, &globals_layout, &atlas_layout);
        let (quad_buffer, index_buffer) = Self::build_quad_buffers(device);

        let raster = FontdueRasterizer::new(include_bytes!(
            "../assets/JetBrainsMonoNerdFont-Regular.ttf"
        ));

        let instance_buffer =
            Buffer::new(device, wgpu::BufferUsages::VERTEX, 256, "glyph_instances");

        let mut renderer = Self {
            viewport: [width as f32, height as f32],
            globals_buffer,
            globals_bind_group,

            pipeline,

            quad_buffer,
            index_buffer,
            instance_buffer,

            instances: Vec::new(),
            font_px: 32.0,
            atlas,
            atlas_bind_group,
            raster,
        };

        renderer.prepare(device, queue, &["Qalam test 123"], 0.0)?;
        Ok(renderer)
    }

    pub fn resize(&mut self, queue: &wgpu::Queue, width: u32, height: u32) {
        let viewport = [width as f32, height as f32];
        let updated_globals = Globals {
            viewport,
            padding: [0.0, 0.0],
        };

        self.viewport = viewport;
        queue.write_buffer(&self.globals_buffer, 0, updated_globals.as_bytes());
    }

    pub fn line_height(&self) -> f32 {
        self.raster.line_metrics(self.font_px).line_height()
    }

    pub fn draw(&self, encoder: &mut wgpu::CommandEncoder, view: &wgpu::TextureView) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("render_pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        // my terminal background color
                        r: 0.012286,
                        g: 0.014438,
                        b: 0.015203,
                        a: 1.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],

            depth_stencil_attachment: None,
            occlusion_query_set: None,
            timestamp_writes: None,
            multiview_mask: None,
        });

        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.globals_bind_group, &[]);
        pass.set_bind_group(1, &self.atlas_bind_group, &[]);

        pass.set_vertex_buffer(0, self.quad_buffer.slice(..));
        pass.set_vertex_buffer(1, self.instance_buffer.slice());

        pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint16);
        pass.draw_indexed(0..6, 0, 0..self.instance_buffer.len());
    }

    pub fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        lines: &[&str],
        scroll_y: f32,
    ) -> Result<(), RenderError> {
        self.instances.clear(); // keep allocation

        let line_metrics = self.raster.line_metrics(self.font_px);
        let line_height = line_metrics.line_height();
        let viewport_h = self.viewport[1];

        let first = (scroll_y / line_height).floor().max(0.0) as usize;
        let last = (((scroll_y + viewport_h) / line_height).ceil() as usize).min(lines.len());

        for (row, line) in lines.iter().enumerate().take(last).skip(first) {
            let line_top = row as f32 * line_height - scroll_y;
            let baseline = line_top + line_metrics.ascent;
            let mut cursor_x = MARGIN_X;

            for ch in line.chars() {
                let glyph = self.atlas.glyph(queue, &self.raster, ch, self.font_px)?;

                if glyph.size[0] > 0.0 && glyph.size[1] > 0.0 {
                    self.instances.push(RectInstance {
                        pos: [
                            (cursor_x + glyph.bearing[0]).round(),
                            (baseline - glyph.bearing[1]).round(),
                        ],
                        size: glyph.size,
                        uv: glyph.uv,
                        color: [0.9, 0.9, 0.9, 1.0],
                    });
                }

                cursor_x += glyph.advance;
            }
        }

        self.instance_buffer.upload(device, queue, &self.instances);
        Ok(())
    }
}
