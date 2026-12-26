//! Polling scheduled away from the UI thread.
//!
//! Tasks declare their intervals here; due work is handed to worker threads
//! while the UI thread stays focused on drawing and input.

#[derive(Clone, Debug)]
pub struct PollTask {
    pub name: &'static str,
    pub interval_ms: u64,
    last_run_ms: u64,
}

pub struct PollScheduler {
    tasks: Vec<PollTask>,
}

impl PollScheduler {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn register(&mut self, name: &'static str, interval_ms: u64) {
        self.tasks.push(PollTask {
            name,
            interval_ms: interval_ms.max(1),
            last_run_ms: 0,
        });
    }

    pub fn due_tasks(&mut self, now_ms: u64) -> Vec<&'static str> {
        let mut due = Vec::new();
        for t in &mut self.tasks {
            if now_ms.saturating_sub(t.last_run_ms) >= t.interval_ms {
                t.last_run_ms = now_ms;
                due.push(t.name);
            }
        }
        due
    }
}

impl Default for PollScheduler {
    fn default() -> Self {
        Self::new()
    }
}
