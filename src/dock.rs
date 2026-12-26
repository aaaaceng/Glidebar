//! Continuous dock magnification and tab indication.
//!
//! Cursor position is spring-smoothed and icon scale is evaluated from the
//! shared frame clock, avoiding fixed-timer steps and refresh-rate jitter.

use crate::spring::{Spring, SpringParams};

pub struct DockMagnifier {
    pub icon_centers: Vec<f64>,
    pub max_scale: f64,
    pub influence_radius: f64,
    cursor: Spring,
    scales: Vec<Spring>,
    pub cursor_present: bool,
}

impl DockMagnifier {
    pub fn new(icon_centers: Vec<f64>, max_scale: f64, influence_radius: f64) -> Self {
        let n = icon_centers.len();
        Self {
            icon_centers,
            max_scale,
            influence_radius,
            cursor: Spring::new(0.0),
            scales: (0..n).map(|_| Spring::new(1.0)).collect(),
            cursor_present: false,
        }
    }

    pub fn on_cursor_move(&mut self, x: f64) {
        if !self.cursor_present {
            self.cursor.x = x;
            self.cursor.v = 0.0;
            self.cursor_present = true;
        }
        self.cursor
            .set_target_with(x, SpringParams::new(28.0, 1.0));
    }

    pub fn on_cursor_leave(&mut self) {
        self.cursor_present = false;
        for s in &mut self.scales {
            s.set_target_with(1.0, SpringParams::new(22.0, 0.95));
        }
    }

    pub fn update(&mut self, dt: f64) {
        self.cursor.step(dt);
        if self.cursor_present {
            for (i, s) in self.scales.iter_mut().enumerate() {
                let dist = self.cursor.x - self.icon_centers[i];
                let falloff = (-(dist / self.influence_radius).powi(2)).exp();
                let target = 1.0 + (self.max_scale - 1.0) * falloff;
                s.set_target_with(target, SpringParams::new(20.0, 1.0));
            }
        }
        for s in &mut self.scales {
            s.step(dt);
        }
    }

    pub fn scales(&self) -> Vec<f64> {
        self.scales.iter().map(|s| s.x).collect()
    }

    pub fn smoothed_cursor(&self) -> f64 {
        self.cursor.x
    }
}

pub struct TabIndicator {
    pub pos: Spring,
    pub tab_width: f64,
}

impl TabIndicator {
    pub fn new(tab_width: f64) -> Self {
        Self {
            pos: Spring::new(0.0),
            tab_width,
        }
    }

    pub fn select(&mut self, index: usize) {
        self.pos
            .set_target(index as f64 * self.tab_width, self.tab_width * 3.0);
    }

    pub fn update(&mut self, dt: f64) {
        self.pos.step(dt);
    }
}
