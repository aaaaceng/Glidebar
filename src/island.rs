//! Island morphing with distance-aware springs.
//!
//! Content opacity is derived from morph progress and latched monotonic,
//! so the fade cannot drift out of sync with the shape. Input is processed
//! in every animation state; clicks are never swallowed by a transition.

use crate::input::{InputEvent, InputQueue};
use crate::spring::Spring;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IslandGeometry {
    pub collapsed_w: f64,
    pub collapsed_h: f64,
    pub expanded_w: f64,
    pub expanded_h: f64,
    pub collapsed_radius: f64,
    pub expanded_radius: f64,
}

impl Default for IslandGeometry {
    fn default() -> Self {
        Self {
            collapsed_w: 180.0,
            collapsed_h: 36.0,
            expanded_w: 420.0,
            expanded_h: 220.0,
            collapsed_radius: 18.0,
            expanded_radius: 28.0,
        }
    }
}

pub struct Island {
    pub geo: IslandGeometry,
    pub expanded: bool,
    pub width: Spring,
    pub height: Spring,
    pub radius: Spring,
    pub clicks_processed: u64,
    opacity: f64,
}

impl Island {
    pub fn new(geo: IslandGeometry) -> Self {
        Self {
            width: Spring::new(geo.collapsed_w),
            height: Spring::new(geo.collapsed_h),
            radius: Spring::new(geo.collapsed_radius),
            geo,
            expanded: false,
            clicks_processed: 0,
            opacity: 0.0,
        }
    }

    pub fn set_expanded(&mut self, expanded: bool) {
        self.expanded = expanded;
        let (w, h, r) = if expanded {
            (
                self.geo.expanded_w,
                self.geo.expanded_h,
                self.geo.expanded_radius,
            )
        } else {
            (
                self.geo.collapsed_w,
                self.geo.collapsed_h,
                self.geo.collapsed_radius,
            )
        };
        self.width
            .set_target(w, (self.geo.expanded_w - self.geo.collapsed_w).abs());
        self.height
            .set_target(h, (self.geo.expanded_h - self.geo.collapsed_h).abs());
        self.radius.set_target(
            r,
            (self.geo.expanded_radius - self.geo.collapsed_radius).abs(),
        );
    }

    pub fn process_input(&mut self, queue: &mut InputQueue) {
        for ev in queue.drain() {
            match ev {
                InputEvent::Click { .. } => {
                    self.clicks_processed += 1;
                    self.set_expanded(!self.expanded);
                }
                InputEvent::HoverEnter => self.set_expanded(true),
                InputEvent::HoverLeave => self.set_expanded(false),
                _ => {}
            }
        }
    }

    pub fn update(&mut self, dt: f64) {
        self.width.step(dt);
        self.height.step(dt);
        self.radius.step(dt);
        let raw = ((self.morph_progress() - 0.45) / 0.55).clamp(0.0, 1.0);
        self.opacity = if self.expanded {
            self.opacity.max(raw)
        } else {
            self.opacity.min(raw)
        };
    }

    pub fn morph_progress(&self) -> f64 {
        let span = self.geo.expanded_w - self.geo.collapsed_w;
        if span.abs() < f64::EPSILON {
            return if self.expanded { 1.0 } else { 0.0 };
        }
        ((self.width.x - self.geo.collapsed_w) / span).clamp(0.0, 1.0)
    }

    pub fn content_opacity(&self) -> f64 {
        self.opacity
    }

    pub fn is_animating(&self) -> bool {
        !self.width.is_settled(0.05, 0.5)
            || !self.height.is_settled(0.05, 0.5)
            || !self.radius.is_settled(0.05, 0.5)
    }
}
