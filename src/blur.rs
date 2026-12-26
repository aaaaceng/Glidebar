//! Adaptive glass blur for modest integrated GPUs.
//!
//! Sustained late frames step blur quality down; quality only rises again
//! after sustained headroom, with hysteresis to prevent oscillation.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum BlurLevel {
    Off = 0,
    Low = 1,
    Medium = 2,
    High = 3,
}

impl BlurLevel {
    pub fn radius_factor(self) -> f64 {
        match self {
            BlurLevel::Off => 0.0,
            BlurLevel::Low => 0.35,
            BlurLevel::Medium => 0.65,
            BlurLevel::High => 1.0,
        }
    }
    fn down(self) -> Self {
        match self {
            BlurLevel::High => BlurLevel::Medium,
            BlurLevel::Medium => BlurLevel::Low,
            _ => BlurLevel::Off,
        }
    }
    fn up(self) -> Self {
        match self {
            BlurLevel::Off => BlurLevel::Low,
            BlurLevel::Low => BlurLevel::Medium,
            _ => BlurLevel::High,
        }
    }
}

pub struct AdaptiveBlur {
    pub level: BlurLevel,
    budget_ms: f64,
    ema_ms: f64,
    over_frames: u32,
    under_frames: u32,
    cooldown: u32,
}

impl AdaptiveBlur {
    pub fn new(budget_ms: f64) -> Self {
        Self {
            level: BlurLevel::High,
            budget_ms,
            ema_ms: budget_ms * 0.5,
            over_frames: 0,
            under_frames: 0,
            cooldown: 0,
        }
    }

    pub fn ema_ms(&self) -> f64 {
        self.ema_ms
    }

    pub fn observe_frame(&mut self, frame_ms: f64) -> BlurLevel {
        self.ema_ms = self.ema_ms * 0.85 + frame_ms * 0.15;
        if self.cooldown > 0 {
            self.cooldown -= 1;
            return self.level;
        }
        if self.ema_ms > self.budget_ms {
            self.over_frames += 1;
            self.under_frames = 0;
        } else if self.ema_ms < self.budget_ms * 0.55 {
            self.under_frames += 1;
            self.over_frames = 0;
        } else {
            self.over_frames = 0;
            self.under_frames = 0;
        }
        if self.over_frames >= 8 && self.level != BlurLevel::Off {
            self.level = self.level.down();
            self.over_frames = 0;
            self.cooldown = 30;
        } else if self.under_frames >= 240 && self.level != BlurLevel::High {
            self.level = self.level.up();
            self.under_frames = 0;
            self.cooldown = 30;
        }
        self.level
    }
}
