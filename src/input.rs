//! Input that animation can never lock.
//!
//! Mouse-move events coalesce to the latest position so the UI thread is
//! not flooded, while clicks are always queued and processed in order.

use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum InputEvent {
    MouseMove { x: f64, y: f64 },
    Click { x: f64, y: f64 },
    HoverEnter,
    HoverLeave,
    Wheel { delta: f64 },
}

#[derive(Default)]
pub struct InputQueue {
    queue: VecDeque<InputEvent>,
    pub clicks_received: u64,
    pub moves_coalesced: u64,
}

impl InputQueue {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, ev: InputEvent) {
        match ev {
            InputEvent::MouseMove { .. } => {
                if let Some(InputEvent::MouseMove { .. }) = self.queue.back() {
                    *self.queue.back_mut().unwrap() = ev;
                    self.moves_coalesced += 1;
                    return;
                }
            }
            InputEvent::Click { .. } => self.clicks_received += 1,
            _ => {}
        }
        self.queue.push_back(ev);
    }

    pub fn drain(&mut self) -> Vec<InputEvent> {
        self.queue.drain(..).collect()
    }

    pub fn len(&self) -> usize {
        self.queue.len()
    }

    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }
}
