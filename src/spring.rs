//! One analytic spring system for the island, dock, tabs, and scrolling.
//!
//! Motion is integrated from elapsed time, so the same moment produces the
//! same position at 30, 60, or 144 Hz. Retargeting preserves velocity,
//! which keeps direction changes fluid instead of restarting the motion.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpringParams {
    pub omega: f64,
    pub zeta: f64,
}

impl SpringParams {
    pub fn new(omega: f64, zeta: f64) -> Self {
        Self {
            omega: omega.max(0.1),
            zeta: zeta.clamp(0.05, 2.0),
        }
    }

    pub fn for_distance(distance: f64, scale: f64) -> Self {
        let t = if scale > 0.0 {
            (distance.abs() / scale).clamp(0.0, 1.0)
        } else {
            1.0
        };
        Self {
            omega: 30.0 + (16.0 - 30.0) * t,
            zeta: 0.95 + (0.86 - 0.95) * t,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Spring {
    pub x: f64,
    pub v: f64,
    pub target: f64,
    pub params: SpringParams,
}

impl Spring {
    pub fn new(x: f64) -> Self {
        Self {
            x,
            v: 0.0,
            target: x,
            params: SpringParams::for_distance(0.0, 1.0),
        }
    }

    pub fn set_target(&mut self, target: f64, scale: f64) {
        self.params = SpringParams::for_distance(target - self.x, scale);
        self.target = target;
    }

    pub fn set_target_with(&mut self, target: f64, params: SpringParams) {
        self.params = params;
        self.target = target;
    }

    pub fn is_settled(&self, eps_x: f64, eps_v: f64) -> bool {
        (self.x - self.target).abs() < eps_x && self.v.abs() < eps_v
    }

    pub fn step(&mut self, dt: f64) {
        if dt <= 0.0 || !dt.is_finite() {
            return;
        }
        let (w, z) = (self.params.omega, self.params.zeta);
        let y = self.x - self.target;
        let v = self.v;
        let (y2, v2) = if z < 1.0 {
            let wd = w * (1.0 - z * z).sqrt();
            let a = y;
            let b = (v + z * w * y) / wd;
            let e = (-z * w * dt).exp();
            let (s, c) = (wd * dt).sin_cos();
            (
                e * (a * c + b * s),
                e * ((b * wd - z * w * a) * c + (-a * wd - z * w * b) * s),
            )
        } else if (z - 1.0).abs() < 1e-9 {
            let a = y;
            let b = v + w * y;
            let e = (-w * dt).exp();
            (e * (a + b * dt), e * (b - w * (a + b * dt)))
        } else {
            let disc = w * (z * z - 1.0).sqrt();
            let r1 = -z * w + disc;
            let r2 = -z * w - disc;
            let a = (v - r2 * y) / (r1 - r2);
            let b = y - a;
            let e1 = (r1 * dt).exp();
            let e2 = (r2 * dt).exp();
            (a * e1 + b * e2, a * r1 * e1 + b * r2 * e2)
        };
        self.x = self.target + y2;
        self.v = v2;
        if self.is_settled(1e-4, 1e-3) {
            self.x = self.target;
            self.v = 0.0;
        }
    }
}
