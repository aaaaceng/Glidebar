//! Glidebar core demo: measurable smoothness, printed as numbers.
//! Run with `cargo run --release`.

use glidebar::blur::{AdaptiveBlur, BlurLevel};
use glidebar::clock::{FixedClock, FrameClock, FrameStats};
use glidebar::dock::DockMagnifier;
use glidebar::input::{InputEvent, InputQueue};
use glidebar::island::{Island, IslandGeometry};

fn simulate_island(hz: f64) -> (f64, f64) {
    let mut clock = FixedClock::hz(hz);
    let mut island = Island::new(IslandGeometry::default());
    let mut queue = InputQueue::new();
    queue.push(InputEvent::Click { x: 0.0, y: 0.0 });
    let mut t = 0.0;
    let mut clicked_again = false;
    while t < 3.0 {
        let dt = clock.wait_next_frame();
        t += dt;
        if !clicked_again && t >= 0.12 {
            queue.push(InputEvent::Click { x: 0.0, y: 0.0 });
            clicked_again = true;
        }
        island.process_input(&mut queue);
        island.update(dt);
        if clicked_again && !island.is_animating() {
            break;
        }
    }
    (t, island.width.x)
}

fn main() {
    println!("=== Island: open, then click back mid-animation ===");
    for hz in [30.0, 60.0, 144.0] {
        let (settle, width) = simulate_island(hz);
        println!(
            "{hz:>5.0} Hz: settles at {settle:.3}s, final width {width:.1} (target 180)"
        );
    }

    println!("\n=== Dock: cursor gliding across 8 icons ===");
    let centers: Vec<f64> = (0..8).map(|i| i as f64 * 64.0).collect();
    for hz in [60.0, 144.0] {
        let mut clock = FixedClock::hz(hz);
        let mut dock = DockMagnifier::new(centers.clone(), 1.6, 90.0);
        let mut max_jump = 0.0f64;
        let mut prev = vec![1.0; 8];
        for frame in 0..(hz as usize) {
            let dt = clock.wait_next_frame();
            let x = (frame as f64 / hz) * 448.0;
            dock.on_cursor_move(x);
            dock.update(dt);
            for (i, s) in dock.scales().iter().enumerate() {
                max_jump = max_jump.max((s - prev[i]).abs());
                prev[i] = *s;
            }
        }
        println!(
            "{hz:>5.0} Hz: largest per-frame scale step {max_jump:.4} (fixed-timer baseline: 0.125)"
        );
    }

    println!("\n=== Adaptive blur on a modest GPU (24 ms frames) ===");
    let mut blur = AdaptiveBlur::new(16.7);
    for frame in 0..120 {
        let level = blur.observe_frame(24.0);
        if frame % 30 == 0 || level == BlurLevel::Off {
            println!("frame {frame:>3}: level {level:?}, ema {:.1} ms", blur.ema_ms());
            if level == BlurLevel::Off {
                break;
            }
        }
    }

    println!("\n=== Sample frame statistics ===");
    let mut stats = FrameStats::new(600);
    for i in 0..600 {
        stats.record(if i % 10 == 0 { 22.0 } else { 8.0 });
    }
    println!(
        "mean {:.2} ms, p95 {:.2} ms, max {:.2} ms",
        stats.mean_ms(),
        stats.p95_ms(),
        stats.max_ms()
    );
}
