//! Glidebar core: a frame-rate-independent motion engine for a Dynamic Island-style bar and dock.
//!
//! The crate is intentionally dependency-free. It provides analytic springs,
//! distance-aware morphing, input that is never locked by animation,
//! adaptive glass blur, preallocated surfaces, worker-thread polling,
//! and frame statistics. The Windows shell is a separate integration step;
//! this core is the tested system layer.

pub mod blur;
pub mod clock;
pub mod dock;
pub mod input;
pub mod island;
pub mod scheduler;
pub mod spring;
pub mod surface;
