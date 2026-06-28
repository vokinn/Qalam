use std::marker::PhantomData;

use zerocopy::{Immutable, IntoBytes};

pub struct Buffer<T> {
    buffer: wgpu::Buffer,
    capacity: usize,
    len: usize,
    usage: wgpu::BufferUsages,
    label: &'static str,
    _marker: PhantomData<T>,
}

impl<T: IntoBytes + Immutable> Buffer<T> {
    pub fn new(
        device: &wgpu::Device,
        usage: wgpu::BufferUsages,
        capacity: usize,
        label: &'static str,
    ) -> Self {
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: (capacity * size_of::<T>()) as u64,
            usage: usage | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        Self {
            buffer,
            capacity,
            len: 0,
            usage,
            label,
            _marker: PhantomData,
        }
    }

    pub fn upload(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, data: &[T]) {
        if data.len() > self.capacity {
            self.capacity = data.len().next_power_of_two();
            self.buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(self.label),
                size: (self.capacity * size_of::<T>()) as u64,
                usage: self.usage | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }

        if !data.is_empty() {
            queue.write_buffer(&self.buffer, 0, data.as_bytes());
        }

        self.len = data.len();
    }

    pub fn slice(&self) -> wgpu::BufferSlice<'_> {
        self.buffer.slice(..(self.len * size_of::<T>()) as u64)
    }

    pub fn len(&self) -> u32 {
        self.len as u32
    }
}
