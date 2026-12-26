//! QA tests for the Glidebar motion and input guarantees.

use glidebar::blur::{AdaptiveBlur, BlurLevel};
use glidebar::dock::{DockMagnifier, TabIndicator};
use glidebar::input::{InputEvent, InputQueue};
use glidebar::island::{Island, IslandGeometry};
use glidebar::scheduler::PollScheduler;
use glidebar::spring::Spring;
use glidebar::surface::SurfacePool;

fn run_spring(hz: f64, seconds: f64) -> f64 {
    let mut s = Spring::new(0.0);
    s.set_target(240.0, 240.0);
    let dt = 1.0 / hz;
    let steps = (seconds * hz) as usize;
    for _ in 0..steps {
        s.step(dt);
    }
    s.x
}

#[test]
fn spring_is_identical_at_every_frame_rate() {
    let x25 = run_spring(25.0, 0.2);
    let x60 = run_spring(60.0, 0.2);
    let x200 = run_spring(200.0, 0.2);
    assert!((x25 - x60).abs() < 0.01, "{x25} vs {x60}");
    assert!((x60 - x200).abs() < 0.01, "{x60} vs {x200}");
}

#[test]
fn spring_reaches_target_without_excessive_overshoot() {
    let mut s = Spring::new(0.0);
    s.set_target(240.0, 240.0);
    let mut max = 0.0f64;
    for _ in 0..600 {
        s.step(1.0 / 60.0);
        max = max.max(s.x);
    }
    assert!((s.x - 240.0).abs() < 0.01);
    assert!(max < 240.0 * 1.03, "overshoot {max}");
}

#[test]
fn retargeting_preserves_velocity() {
    let mut s = Spring::new(0.0);
    s.set_target(240.0, 240.0);
    for _ in 0..6 {
        s.step(1.0 / 60.0);
    }
    let v_before = s.v;
    assert!(v_before > 100.0, "sedang meluncur: {v_before}");
    s.set_target(0.0, 240.0);
    assert_eq!(s.v, v_before, "velocity must not reset");
}

#[test]
fn spring_parameters_are_distance_aware() {
    let mut small = Spring::new(0.0);
    small.set_target(5.0, 240.0);
    let mut big = Spring::new(0.0);
    big.set_target(240.0, 240.0);
    assert!(small.params.omega > big.params.omega);
    assert!(small.params.zeta > big.params.zeta);
}

#[test]
fn click_during_animation_is_never_lost() {
    let mut island = Island::new(IslandGeometry::default());
    let mut q = InputQueue::new();
    q.push(InputEvent::Click { x: 0.0, y: 0.0 });
    island.process_input(&mut q);
    assert!(island.expanded);
    for _ in 0..7 {
        island.update(1.0 / 60.0);
    }
    assert!(island.is_animating(), "still mid-animation");
    q.push(InputEvent::Click { x: 0.0, y: 0.0 });
    island.process_input(&mut q);
    assert!(!island.expanded, "second click must reverse direction");
    assert_eq!(island.clicks_processed, 2);
    for _ in 0..300 {
        island.update(1.0 / 60.0);
    }
    assert!((island.width.x - 180.0).abs() < 0.1);
}

#[test]
fn content_fade_stays_in_sync_with_shape() {
    let mut island = Island::new(IslandGeometry::default());
    island.set_expanded(true);
    let mut prev_opacity = 0.0;
    for _ in 0..120 {
        island.update(1.0 / 60.0);
        let op = island.content_opacity();
        assert!(op >= prev_opacity - 1e-9, "opacity must not move backwards while opening");
        prev_opacity = op;
    }
    assert!((island.content_opacity() - 1.0).abs() < 0.01);
}

#[test]
fn mouse_moves_coalesce_clicks_do_not() {
    let mut q = InputQueue::new();
    for i in 0..100 {
        q.push(InputEvent::MouseMove {
            x: i as f64,
            y: 0.0,
        });
    }
    q.push(InputEvent::Click { x: 0.0, y: 0.0 });
    q.push(InputEvent::Click { x: 0.0, y: 0.0 });
    assert_eq!(q.len(), 3, "100 moves coalesce to 1, both clicks remain");
    assert_eq!(q.clicks_received, 2);
}

#[test]
fn dock_magnification_is_continuous_not_stepped() {
    let centers: Vec<f64> = (0..8).map(|i| i as f64 * 64.0).collect();
    let mut dock = DockMagnifier::new(centers, 1.6, 90.0);
    let mut prev = vec![1.0; 8];
    let mut prev2 = vec![1.0; 8];
    let mut max_jump = 0.0f64;
    let mut max_jerk = 0.0f64;
    for frame in 0..60 {
        dock.on_cursor_move(frame as f64 / 60.0 * 448.0);
        dock.update(1.0 / 60.0);
        for (i, s) in dock.scales().iter().enumerate() {
            max_jump = max_jump.max((s - prev[i]).abs());
            if frame >= 2 {
                max_jerk = max_jerk.max((s - 2.0 * prev[i] + prev2[i]).abs());
            }
            prev2[i] = prev[i];
            prev[i] = *s;
        }
    }
    assert!(max_jump < 0.125, "harus di bawah langkah timer lama: {max_jump}");
    assert!(max_jerk < 0.02, "jerk terbesar {max_jerk}");
    let scales = dock.scales();
    assert!(scales[7] > scales[0]);
}

#[test]
fn fast_tab_switching_keeps_its_velocity() {
    let mut tab = TabIndicator::new(80.0);
    tab.select(3);
    for _ in 0..4 {
        tab.update(1.0 / 60.0);
    }
    let v = tab.pos.v;
    tab.select(0);
    assert_eq!(tab.pos.v, v);
}

#[test]
fn surface_is_not_reallocated_on_resize() {
    let mut pool = SurfacePool::new(420, 220);
    pool.warm_up();
    for w in [180, 240, 320, 420, 300, 180] {
        assert!(pool.acquire(w, 220).is_some());
    }
    assert_eq!(pool.allocations, 1, "cuma satu alokasi di depan");
    assert!(pool.acquire(999, 220).is_none(), "di luar maksimum ditolak");
}

#[test]
fn adaptive_blur_steps_down_without_oscillating() {
    let mut blur = AdaptiveBlur::new(16.7);
    let mut level = BlurLevel::High;
    for _ in 0..200 {
        level = blur.observe_frame(24.0);
    }
    assert_eq!(level, BlurLevel::Off, "GPU kentang: blur mati otomatis");

    let mut blur2 = AdaptiveBlur::new(16.7);
    let mut changes = 0;
    let mut prev = blur2.level;
    for _ in 0..600 {
        let l = blur2.observe_frame(16.0);
        if l != prev {
            changes += 1;
            prev = l;
        }
    }
    assert_eq!(changes, 0);
}

#[test]
fn polling_tasks_run_on_their_intervals() {
    let mut sched = PollScheduler::new();
    sched.register("taskbar", 500);
    sched.register("clipboard", 100);
    assert_eq!(sched.due_tasks(1000).len(), 2);
    assert_eq!(sched.due_tasks(1050).len(), 0);
    assert_eq!(sched.due_tasks(1100), vec!["clipboard"]);
    assert_eq!(sched.due_tasks(1500).len(), 2);
}
