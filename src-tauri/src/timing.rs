//! Precise, pausable, cancellable time for the engine.
//!
//! The engine schedules everything against deadlines on a virtual clock (real time minus
//! time spent paused), so a click every 50 ms stays a click every 50 ms over thousands of
//! iterations instead of drifting by each sleep's overshoot, and pausing shifts the whole
//! schedule rather than collapsing it.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Raises the Windows timer resolution to 1 ms while alive.
pub struct HighResTimer;

impl HighResTimer {
    pub fn new() -> Self {
        #[cfg(windows)]
        unsafe {
            windows::Win32::Media::timeBeginPeriod(1);
        }
        HighResTimer
    }
}

impl Drop for HighResTimer {
    fn drop(&mut self) {
        #[cfg(windows)]
        unsafe {
            windows::Win32::Media::timeEndPeriod(1);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cancelled;

#[derive(Default)]
pub struct Controls {
    pub cancel: AtomicBool,
    pub paused: AtomicBool,
}

pub struct Clock {
    start: Instant,
    paused_total: Duration,
    controls: Arc<Controls>,
}

/// How long to sleep before handing over to a spin for the last stretch.
const SPIN_WINDOW: Duration = Duration::from_micros(1500);
/// Longest uninterrupted sleep, which bounds how quickly stop and pause take effect.
const MAX_SLICE: Duration = Duration::from_millis(10);

impl Clock {
    pub fn new(controls: Arc<Controls>) -> Self {
        Clock { start: Instant::now(), paused_total: Duration::ZERO, controls }
    }

    /// Virtual time since the clock started, excluding pauses.
    pub fn now(&self) -> Duration {
        self.start.elapsed().saturating_sub(self.paused_total)
    }

    pub fn paused_total(&self) -> Duration {
        self.paused_total
    }

    pub fn controls(&self) -> Arc<Controls> {
        self.controls.clone()
    }

    pub fn check(&mut self) -> Result<(), Cancelled> {
        if self.controls.cancel.load(Ordering::Relaxed) {
            return Err(Cancelled);
        }
        if self.controls.paused.load(Ordering::Relaxed) {
            let began = Instant::now();
            while self.controls.paused.load(Ordering::Relaxed) {
                if self.controls.cancel.load(Ordering::Relaxed) {
                    self.paused_total += began.elapsed();
                    return Err(Cancelled);
                }
                std::thread::sleep(MAX_SLICE);
            }
            self.paused_total += began.elapsed();
        }
        Ok(())
    }

    /// Sleep until virtual time `deadline`, waking early only to be cancelled.
    pub fn sleep_until(&mut self, deadline: Duration) -> Result<(), Cancelled> {
        loop {
            self.check()?;
            let now = self.now();
            if now >= deadline {
                return Ok(());
            }
            let remaining = deadline - now;
            if remaining > SPIN_WINDOW {
                std::thread::sleep((remaining - SPIN_WINDOW).min(MAX_SLICE));
            } else {
                std::thread::yield_now();
            }
        }
    }

    pub fn sleep(&mut self, d: Duration) -> Result<(), Cancelled> {
        let deadline = self.now() + d;
        self.sleep_until(deadline)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deadlines_do_not_drift() {
        let _hr = HighResTimer::new();
        let mut clock = Clock::new(Arc::new(Controls::default()));
        let begin = Instant::now();
        for i in 1..=40u32 {
            clock.sleep_until(Duration::from_millis(5) * i).unwrap();
        }
        let took = begin.elapsed();
        assert!(took >= Duration::from_millis(200), "{took:?}");
        assert!(took < Duration::from_millis(230), "drifted: {took:?}");
    }

    #[test]
    fn cancel_wakes_a_long_sleep_quickly() {
        let controls = Arc::new(Controls::default());
        let c = controls.clone();
        let t = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(30));
            c.cancel.store(true, Ordering::Relaxed);
        });
        let mut clock = Clock::new(controls);
        let begin = Instant::now();
        assert_eq!(clock.sleep(Duration::from_secs(10)), Err(Cancelled));
        assert!(begin.elapsed() < Duration::from_millis(100));
        t.join().unwrap();
    }

    #[test]
    fn pause_shifts_the_schedule() {
        let controls = Arc::new(Controls::default());
        controls.paused.store(true, Ordering::Relaxed);
        let c = controls.clone();
        let t = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(60));
            c.paused.store(false, Ordering::Relaxed);
        });
        let mut clock = Clock::new(controls);
        clock.sleep(Duration::from_millis(20)).unwrap();
        // Virtual time only counts the 20 ms of running, not the 60 ms of pause.
        assert!(clock.now() < Duration::from_millis(40), "{:?}", clock.now());
        t.join().unwrap();
    }
}
