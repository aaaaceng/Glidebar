//! A single frame clock for every animation.
//!
//! All motion advances from the same frame delta. On Windows the clock is
//! backed by `DwmFlush`; tests and the demo use a fixed-rate clock.

use std::collections::VecDeque;
#[cfg(windows)]
use std::time::Instant;

pub trait FrameClock {
    fn wait_next_frame(&mut self) -> f64;
}

pub struct FixedClock {
    pub dt: f64,
}

impl FixedClock {
    pub fn hz(hz: f64) -> Self {
        Self { dt: 1.0 / hz }
    }
}

impl FrameClock for FixedClock {
    fn wait_next_frame(&mut self) -> f64 {
        self.dt
    }
}

#[cfg(windows)]
pub struct DwmClock {
    last: Instant,
}

#[cfg(windows)]
#[link(name = "dwmapi")]
extern "system" {
    fn DwmFlush() -> i32;
}

#[cfg(windows)]
impl DwmClock {
    pub fn new() -> Self {
        Self {
            last: Instant::now(),
        }
    }
}

#[cfg(windows)]
impl Default for DwmClock {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(windows)]
impl FrameClock for DwmClock {
    fn wait_next_frame(&mut self) -> f64 {
        unsafe {
            DwmFlush();
        }
        let now = Instant::now();
        let dt = now.duration_since(self.last).as_secs_f64();
        self.last = now;
        dt.clamp(0.000_1, 0.1)
    }
}

#[derive(Default)]
pub struct FrameStats {
    samples_ms: VecDeque<f64>,
    capacity: usize,
}

impl FrameStats {
    pub fn new(capacity: usize) -> Self {
        Self {
            samples_ms: VecDeque::new(),
            capacity: capacity.max(1),
        }
    }

    pub fn record(&mut self, frame_ms: f64) {
        if self.samples_ms.len() == self.capacity {
            self.samples_ms.pop_front();
        }
        self.samples_ms.push_back(frame_ms);
    }

    pub fn count(&self) -> usize {
        self.samples_ms.len()
    }

    pub fn mean_ms(&self) -> f64 {
        if self.samples_ms.is_empty() {
            return 0.0;
        }
        self.samples_ms.iter().sum::<f64>() / self.samples_ms.len() as f64
    }

    pub fn p95_ms(&self) -> f64 {
        if self.samples_ms.is_empty() {
            return 0.0;
        }
        let mut sorted: Vec<f64> = self.samples_ms.iter().copied().collect();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let idx = ((sorted.len() as f64 * 0.95).ceil() as usize).saturating_sub(1);
        sorted[idx.min(sorted.len() - 1)]
    }

    pub fn max_ms(&self) -> f64 {
        self.samples_ms.iter().copied().fold(0.0, f64::max)
    }
}
