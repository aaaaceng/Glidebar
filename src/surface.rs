//! Preallocated drawing surfaces.
//!
//! The maximum surface is allocated once and warmed before animation, so
//! resizing during a morph does not allocate or upload in the hot path.

pub struct SurfacePool {
    buffer: Vec<u8>,
    pub max_width: u32,
    pub max_height: u32,
    pub allocations: u64,
    pub reuses: u64,
    pub warmed: bool,
}

impl SurfacePool {
    pub fn new(max_width: u32, max_height: u32) -> Self {
        Self {
            buffer: vec![0u8; (max_width * max_height * 4) as usize],
            max_width,
            max_height,
            allocations: 1,
            reuses: 0,
            warmed: false,
        }
    }

    pub fn warm_up(&mut self) {
        for chunk in self.buffer.chunks_mut(4096) {
            chunk[0] = 0;
        }
        self.warmed = true;
    }

    pub fn acquire(&mut self, width: u32, height: u32) -> Option<&mut [u8]> {
        if width > self.max_width || height > self.max_height {
            return None;
        }
        self.reuses += 1;
        let len = (width * height * 4) as usize;
        Some(&mut self.buffer[..len])
    }
}
