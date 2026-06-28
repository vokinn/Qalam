use zerocopy::{FromZeros, Immutable, IntoBytes};

pub const QUAD_VERTICES: [[f32; 2]; 4] = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
pub const QUAD_INDICES: [u16; 6] = [0, 1, 2, 2, 1, 3];

#[repr(C)]
#[derive(Clone, Copy, IntoBytes, FromZeros, Immutable)]
pub struct RectInstance {
    pub pos: [f32; 2],  // top left
    pub size: [f32; 2], // width, height
    pub uv: [f32; 4],
    pub color: [f32; 4],
}

impl RectInstance {
    const ATTRIBUTES: [wgpu::VertexAttribute; 4] = wgpu::vertex_attr_array![
        1 => Float32x2, // instance_pos
        2 => Float32x2, // instance_size
        3 => Float32x4, // instance_uv
        4 => Float32x4, // instance_color
    ];

    pub fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Self>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &Self::ATTRIBUTES,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, IntoBytes, FromZeros, Immutable)]
pub struct Globals {
    pub viewport: [f32; 2],
    pub padding: [f32; 2],
}
