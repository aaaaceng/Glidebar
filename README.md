<p align="center">
  <img src="assets/banner.svg" alt="Glidebar — Motion that never drops a click" width="100%">
</p>

<p align="center">
  <strong>A frame-rate-independent motion engine for a Dynamic Island-style bar and dock.</strong><br>
  Analytic springs, distance-aware morphing, adaptive glass blur, and input that animation can never swallow.
</p>

<p align="center">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-1.70%2B-orange">
  <img alt="Dependencies" src="https://img.shields.io/badge/dependencies-0-brightgreen">
  <img alt="Tests" src="https://img.shields.io/badge/QA%20tests-12%20passing-brightgreen">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-blue">
</p>

---

## Why Glidebar?

Desktop bars and docks live or die by feel. A fixed 15 ms timer can make
magnification step instead of glide. One spring setting can make a small
highlight feel right and a full panel morph feel harsh. Worst of all, a click
that arrives mid-animation should never disappear.

Glidebar is the system layer built to avoid those failures. It is written
from scratch in Rust, with **zero external dependencies**, and every guarantee
below is covered by an automated QA test.

## Highlights

- **One analytic spring system** for the island, dock, tabs, and scrolling.
  Motion is integrated from elapsed time, so the same moment produces the
  same position at 30, 60, or 144 Hz.
- **Velocity-preserving retargeting.** Change direction mid-flight and the
  motion continues from its current velocity instead of restarting.
- **Distance-aware parameters.** Small movements stay crisp; large morphs
  automatically become softer. No single damping value forced onto everything.
- **Content fade locked to shape.** Opacity is derived from morph progress
  and latched monotonic, so content cannot drift out of sync or "breathe"
  with spring overshoot.
- **Input that is never locked.** Mouse-move events coalesce to the latest
  position, while clicks are always queued and processed in order — including
  clicks that arrive in the middle of an animation.
- **Adaptive glass blur.** Sustained late frames step blur quality down for
  modest integrated GPUs; quality rises again only after sustained headroom,
  with hysteresis to prevent oscillation.
- **No allocation in the hot path.** Drawing surfaces are preallocated at
  maximum size and warmed before animation begins.
- **Polling off the UI thread.** Background tasks declare intervals and due
  work is handed to workers, keeping the UI thread for drawing and input.
- **Measurable smoothness.** Frame statistics report mean, p95, and max frame
  time, so "smooth" is a number, not a feeling.

## Measured behaviour

From the built-in demo (`cargo run --release`):

| Scenario | Result |
| --- | --- |
| Island opens, then a click reverses it mid-animation | Settles at the same target at 30, 60, and 144 Hz |
| Cursor glides across 8 dock icons at 60 Hz | Largest per-frame scale step ≈ 0.072 |
| Same glide at 144 Hz | Largest per-frame scale step ≈ 0.031 |
| Fixed-timer magnification baseline | 0.125 per step, refresh-rate dependent |
| Sustained 24 ms frames against a 16.7 ms budget | Blur steps High → Medium → Low → Off automatically |

## Quick start

```sh
cargo test --release   # 12 QA tests
cargo run --release    # simulation demo with printed measurements
```

## Architecture

| Module | Responsibility |
| --- | --- |
| `spring` | Analytic damped-spring integration, distance-aware parameters |
| `island` | Morphing geometry, shape-synced content fade, input handling |
| `dock` | Continuous icon magnification, spring-driven tab indicator |
| `input` | Click-safe queue with mouse-move coalescing |
| `blur` | Adaptive glass-blur quality with hysteresis |
| `surface` | Preallocated, pre-warmed drawing surfaces |
| `scheduler` | Interval polling handed to worker threads |
| `clock` | Shared frame clock and frame-time statistics |

## Project status

Glidebar's **core engine is complete and tested** (12/12 QA tests passing).
The Windows shell — transparent always-on-top window, Direct2D rendering,
tray integration, and live system data — is the next integration step, and
final motion tuning will be validated on real Windows hardware. The
`DwmFlush` vsync clock for the Windows target is already prepared in
`src/clock.rs`.

This is an original implementation, not a fork of any existing island or
dock application.

## Roadmap

1. Windows shell: transparent window, Direct2D, tray, system integrations.
2. On-device validation: island morph, dock magnification, mid-animation
   clicks, and p95 frame time on integrated graphics.
3. Motion tuning from real hardware feel, then a packaged release.

## License

MIT — see [LICENSE](LICENSE).
