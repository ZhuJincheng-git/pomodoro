//! The pure timer engine.
//!
//! The engine is a deterministic state machine. It never touches the wall clock
//! directly: every operation that needs "now" receives a [`SystemTime`], which
//! makes the whole module unit-testable. Running countdowns are derived from an
//! absolute deadline so that a slow or hidden webview (or a sleeping machine)
//! can never make the clock drift.
//!
//! Ownership: the engine only knows the plan, the current phase and the
//! injectable clock. Persisting history and emitting IPC events is the job of
//! the state layer (`crate::state` / `crate::events`).

pub mod schedule;

use std::time::{Duration, SystemTime};

use serde::{Deserialize, Serialize};

pub use schedule::{Segment, SegmentKind};

use schedule::build_schedule;

/// How long the engine waits before auto-advancing to the next segment.
pub const AUTO_ADVANCE_DELAY_MS: u64 = 2000;

/// [`AUTO_ADVANCE_DELAY_MS`] as a [`Duration`].
pub const AUTO_ADVANCE_DELAY: Duration = Duration::from_millis(AUTO_ADVANCE_DELAY_MS);

/// Focus/break rhythm configuration, in minutes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Rhythm {
    /// Length of one focus block.
    pub focus_min: u32,
    /// Length of a normal break.
    pub short_min: u32,
    /// Length of the break that replaces a normal break every `every` blocks.
    pub long_min: u32,
    /// A long break replaces the short break every `every` focus blocks.
    pub every: u32,
}

impl Rhythm {
    /// The built-in standard rhythm: 25 / 5 / 15, long break every 4 blocks.
    pub const STANDARD: Self = Self {
        focus_min: 25,
        short_min: 5,
        long_min: 15,
        every: 4,
    };
    /// The built-in deep rhythm: 45 / 10 / 20, long break every 3 blocks.
    pub const DEEP: Self = Self {
        focus_min: 45,
        short_min: 10,
        long_min: 20,
        every: 3,
    };
    /// The built-in light rhythm: 15 / 3 / 10, long break every 4 blocks.
    pub const LIGHT: Self = Self {
        focus_min: 15,
        short_min: 3,
        long_min: 10,
        every: 4,
    };
}

impl Default for Rhythm {
    fn default() -> Self {
        Self::STANDARD
    }
}

/// Engine states.
///
/// - `idle`: a segment is loaded but not started.
/// - `running`: the clock is ticking.
/// - `paused`: the clock is frozen.
/// - `segmentComplete`: the current segment just finished; waiting for the user
///   or for the auto-advance timer.
/// - `sessionComplete`: every segment of the plan has been completed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum TimerStatus {
    /// A segment is loaded but not started.
    Idle,
    /// The clock is ticking.
    Running,
    /// The clock is frozen.
    Paused,
    /// The current segment just finished.
    SegmentComplete,
    /// Every segment of the plan has been completed.
    SessionComplete,
}

/// Visual state of one segment in a [`TimerSnapshot`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SegmentState {
    /// Already completed in the current session plan.
    Done,
    /// The segment currently loaded by the engine.
    Active,
    /// Not reached yet.
    Pending,
}

/// A rendered schedule entry, mirroring `SegmentView` in the IPC contract.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SegmentView {
    /// Position in the plan.
    pub index: usize,
    /// Focus or break phase.
    pub kind: SegmentKind,
    /// Planned duration in whole seconds.
    pub duration_sec: u32,
    /// Completion state of this entry.
    pub state: SegmentState,
}

/// Full engine snapshot, returned by every timer command and published on every
/// state transition.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TimerSnapshot {
    /// Current engine state.
    pub status: TimerStatus,
    /// The whole plan.
    pub schedule: Vec<SegmentView>,
    /// Index of the currently loaded segment.
    pub index: usize,
    /// Remaining milliseconds of the current segment.
    pub remaining_ms: u64,
    /// Planned duration of the currently loaded segment, in milliseconds.
    pub duration_ms: u64,
    /// Progress of the current segment, `0.0..=1.0`.
    pub progress: f64,
    /// Completed focus time within the current session plan, in milliseconds.
    pub focused_ms: u64,
    /// Planned session length in minutes.
    pub plan_total_min: u32,
    /// Rhythm used to build the current plan.
    pub effective_rhythm: Rhythm,
}

/// Details of a segment that reached zero.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SegmentCompletion {
    /// Kind of the segment that finished.
    pub kind: SegmentKind,
    /// Planned duration of the finished segment, in milliseconds.
    pub duration_ms: u64,
    /// When the finished segment was started (falls back to `ended_at` for a
    /// manually loaded segment that never ran).
    pub started_at: SystemTime,
    /// When the segment reached zero.
    pub ended_at: SystemTime,
    /// Kind of the next segment, if the plan continues.
    pub next_kind: Option<SegmentKind>,
    /// `true` when the finished segment was the last one of the plan.
    pub session_complete: bool,
}

/// Result of [`TimerEngine::tick`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EngineTick {
    /// Set when a segment reached zero during this tick.
    pub completion: Option<SegmentCompletion>,
    /// `true` when the engine state changed during this tick.
    pub transitioned: bool,
    /// `true` when the engine auto-started the next segment during this tick.
    pub auto_started: bool,
}

/// The pure timer state machine.
#[derive(Debug, Clone)]
pub struct TimerEngine {
    total_min: u32,
    rhythm: Rhythm,
    segments: Vec<Segment>,
    index: usize,
    status: TimerStatus,
    /// Frozen remaining time; the live value is derived from `deadline` while
    /// the engine is running.
    remaining_ms: u64,
    deadline: Option<SystemTime>,
    auto_advance_at: Option<SystemTime>,
    focused_ms: u64,
    auto_start_breaks: bool,
    auto_start_focus: bool,
    segment_started_at: Option<SystemTime>,
}

impl TimerEngine {
    /// Creates an idle engine for a fresh plan.
    pub fn new(
        total_min: u32,
        rhythm: Rhythm,
        auto_start_breaks: bool,
        auto_start_focus: bool,
    ) -> Self {
        let segments = build_schedule(
            total_min,
            rhythm.focus_min,
            rhythm.short_min,
            rhythm.long_min,
            rhythm.every,
        );
        let remaining_ms = segments.first().map_or(0, |segment| segment.duration_ms());
        Self {
            total_min,
            rhythm,
            segments,
            index: 0,
            status: TimerStatus::Idle,
            remaining_ms,
            deadline: None,
            auto_advance_at: None,
            focused_ms: 0,
            auto_start_breaks,
            auto_start_focus,
            segment_started_at: None,
        }
    }

    /// Replaces the plan and resets the whole session progression.
    pub fn rebuild(&mut self, total_min: u32, rhythm: Rhythm) {
        self.total_min = total_min;
        self.rhythm = rhythm;
        self.segments = build_schedule(
            total_min,
            rhythm.focus_min,
            rhythm.short_min,
            rhythm.long_min,
            rhythm.every,
        );
        self.index = 0;
        self.focused_ms = 0;
        self.status = TimerStatus::Idle;
        self.deadline = None;
        self.auto_advance_at = None;
        self.segment_started_at = None;
        self.remaining_ms = 0;
        if !self.segments.is_empty() {
            self.load_segment(0);
        }
    }

    /// Applies the live auto-start switches.
    ///
    /// When a segment has just completed and the switches now allow advancing,
    /// the two second countdown starts from `now`; turning auto-start off
    /// cancels a pending auto-advance.
    pub fn set_auto_start(
        &mut self,
        auto_start_breaks: bool,
        auto_start_focus: bool,
        now: SystemTime,
    ) {
        self.auto_start_breaks = auto_start_breaks;
        self.auto_start_focus = auto_start_focus;

        if self.status == TimerStatus::SegmentComplete {
            let allowed = self
                .segments
                .get(self.index + 1)
                .is_some_and(|next| self.auto_start_allowed(next.kind));
            if allowed {
                self.auto_advance_at.get_or_insert(now + AUTO_ADVANCE_DELAY);
            } else {
                self.auto_advance_at = None;
            }
        }
    }

    /// Planned session length in minutes.
    pub const fn total_min(&self) -> u32 {
        self.total_min
    }

    /// Rhythm used to build the current plan.
    pub const fn rhythm(&self) -> Rhythm {
        self.rhythm
    }

    /// Current engine state.
    pub const fn status(&self) -> TimerStatus {
        self.status
    }

    /// Index of the currently loaded segment.
    pub const fn index(&self) -> usize {
        self.index
    }

    /// Completed focus time of the current session plan, in milliseconds.
    pub const fn focused_ms(&self) -> u64 {
        self.focused_ms
    }

    /// `true` while the engine is waiting for its auto-advance countdown.
    pub fn auto_advancing(&self) -> bool {
        self.status == TimerStatus::SegmentComplete && self.auto_advance_at.is_some()
    }

    /// `true` while the tick thread should keep publishing tick payloads.
    pub fn is_counting(&self) -> bool {
        self.status == TimerStatus::Running || self.auto_advancing()
    }

    /// Renders the engine state for the frontend.
    pub fn snapshot(&self, now: SystemTime) -> TimerSnapshot {
        let duration_ms = self.current_duration_ms();
        let remaining_ms = self.remaining_at(now).min(duration_ms);
        let progress = if duration_ms == 0 {
            0.0
        } else {
            (1.0 - remaining_ms as f64 / duration_ms as f64).clamp(0.0, 1.0)
        };
        let schedule = self
            .segments
            .iter()
            .enumerate()
            .map(|(index, segment)| SegmentView {
                index,
                kind: segment.kind,
                duration_sec: segment.duration_sec,
                state: self.segment_state(index),
            })
            .collect();

        TimerSnapshot {
            status: self.status,
            schedule,
            index: self.index.min(self.segments.len().saturating_sub(1)),
            remaining_ms,
            duration_ms,
            progress,
            focused_ms: self.focused_ms,
            plan_total_min: self.total_min,
            effective_rhythm: self.rhythm,
        }
    }

    /// Starts or resumes the clock (and acts as "continue" after a segment).
    pub fn start(&mut self, now: SystemTime) {
        match self.status {
            TimerStatus::Running => {}
            TimerStatus::Idle | TimerStatus::Paused => self.begin_running(now),
            TimerStatus::SegmentComplete => {
                self.auto_advance_at = None;
                if self.index + 1 < self.segments.len() {
                    self.load_segment(self.index + 1);
                    self.begin_running(now);
                } else {
                    self.start_new_session(now);
                }
            }
            TimerStatus::SessionComplete => self.start_new_session(now),
        }
    }

    /// Pauses a running clock so that the remaining time freezes.
    pub fn pause(&mut self, now: SystemTime) {
        if self.status == TimerStatus::Running {
            let duration_ms = self.current_duration_ms();
            self.remaining_ms = self.remaining_at(now).min(duration_ms);
            self.deadline = None;
            self.status = TimerStatus::Paused;
        }
    }

    /// Pauses the clock when running, starts or continues it otherwise.
    pub fn toggle(&mut self, now: SystemTime) {
        if self.status == TimerStatus::Running {
            self.pause(now);
        } else {
            self.start(now);
        }
    }

    /// Reloads the currently loaded segment without losing the session counter.
    pub fn reset(&mut self) {
        self.auto_advance_at = None;
        self.deadline = None;
        if self.segments.is_empty() {
            self.remaining_ms = 0;
            self.status = TimerStatus::Idle;
            return;
        }
        let index = self.index.min(self.segments.len() - 1);
        self.load_segment(index);
        self.status = TimerStatus::Idle;
    }

    /// Loads the next segment as idle; starts a new session after the last one.
    pub fn next(&mut self) {
        self.auto_advance_at = None;
        self.deadline = None;
        if self.status == TimerStatus::SessionComplete {
            self.new_session_idle();
            return;
        }
        if self.index + 1 < self.segments.len() {
            self.load_segment(self.index + 1);
            self.status = TimerStatus::Idle;
        }
    }

    /// Loads the previous segment as idle.
    pub fn prev(&mut self) {
        self.auto_advance_at = None;
        self.deadline = None;
        if self.status == TimerStatus::SessionComplete {
            if !self.segments.is_empty() {
                self.load_segment(self.segments.len() - 1);
                self.status = TimerStatus::Idle;
            }
            return;
        }
        if self.index > 0 {
            self.load_segment(self.index - 1);
            self.status = TimerStatus::Idle;
        }
    }

    /// Loads an arbitrary segment as idle.
    ///
    /// # Errors
    ///
    /// Returns an error when `index` is outside the plan.
    pub fn select(&mut self, index: usize) -> Result<(), String> {
        if index >= self.segments.len() {
            return Err(format!(
                "segment index {index} is out of range (plan has {} segments)",
                self.segments.len()
            ));
        }
        self.auto_advance_at = None;
        self.deadline = None;
        self.load_segment(index);
        self.status = TimerStatus::Idle;
        Ok(())
    }

    /// Advances the engine to `now`, completing segments and auto-advancing as
    /// configured. Returns what happened so the caller can persist history and
    /// publish events.
    pub fn tick(&mut self, now: SystemTime) -> EngineTick {
        let mut tick = EngineTick::default();

        match self.status {
            TimerStatus::Running => {
                if self.remaining_at(now) == 0 {
                    let segment = self.segments.get(self.index).copied().unwrap_or(Segment {
                        kind: SegmentKind::Focus,
                        duration_sec: 0,
                    });
                    // The wall-clock deadline is the instant the segment really
                    // ended, which matters when the tick thread was asleep (the
                    // machine was suspended or the app was frozen).
                    let ended_at = self.deadline.unwrap_or(now);
                    let started_at = self.segment_started_at.unwrap_or(ended_at);
                    if segment.kind.is_focus() {
                        self.focused_ms = self.focused_ms.saturating_add(segment.duration_ms());
                    }
                    self.deadline = None;
                    self.remaining_ms = 0;
                    self.segment_started_at = None;

                    if self.index + 1 >= self.segments.len() {
                        self.status = TimerStatus::SessionComplete;
                        self.auto_advance_at = None;
                        tick.completion = Some(SegmentCompletion {
                            kind: segment.kind,
                            duration_ms: segment.duration_ms(),
                            started_at,
                            ended_at,
                            next_kind: None,
                            session_complete: true,
                        });
                    } else {
                        self.status = TimerStatus::SegmentComplete;
                        let next_kind = self.segments[self.index + 1].kind;
                        self.auto_advance_at = self
                            .auto_start_allowed(next_kind)
                            .then_some(now + AUTO_ADVANCE_DELAY);
                        tick.completion = Some(SegmentCompletion {
                            kind: segment.kind,
                            duration_ms: segment.duration_ms(),
                            started_at,
                            ended_at,
                            next_kind: Some(next_kind),
                            session_complete: false,
                        });
                    }
                    tick.transitioned = true;
                }
            }
            TimerStatus::SegmentComplete => {
                if self.auto_advance_at.is_some_and(|at| now >= at) {
                    self.auto_advance_at = None;
                    if self.index + 1 < self.segments.len() {
                        self.load_segment(self.index + 1);
                        self.begin_running(now);
                        tick.transitioned = true;
                        tick.auto_started = true;
                    }
                }
            }
            TimerStatus::Idle | TimerStatus::Paused | TimerStatus::SessionComplete => {}
        }

        tick
    }

    /// Frozen or deadline-derived remaining time of the current segment.
    fn remaining_at(&self, now: SystemTime) -> u64 {
        match self.deadline {
            Some(deadline) => deadline.duration_since(now).map_or(0, duration_millis),
            None => self.remaining_ms,
        }
    }

    fn current_duration_ms(&self) -> u64 {
        self.segments
            .get(self.index)
            .map_or(0, |segment| segment.duration_ms())
    }

    fn load_segment(&mut self, index: usize) {
        self.index = index;
        self.remaining_ms = self.current_duration_ms();
        self.deadline = None;
        self.auto_advance_at = None;
        self.segment_started_at = None;
    }

    fn begin_running(&mut self, now: SystemTime) {
        if self.segments.is_empty() {
            return;
        }
        self.deadline = Some(now + Duration::from_millis(self.remaining_ms));
        self.status = TimerStatus::Running;
        if self.segment_started_at.is_none() {
            self.segment_started_at = Some(now);
        }
    }

    fn start_new_session(&mut self, now: SystemTime) {
        self.new_session_idle();
        self.begin_running(now);
    }

    fn new_session_idle(&mut self) {
        self.auto_advance_at = None;
        self.deadline = None;
        self.segment_started_at = None;
        self.index = 0;
        self.focused_ms = 0;
        self.remaining_ms = 0;
        if !self.segments.is_empty() {
            self.load_segment(0);
        }
        self.status = TimerStatus::Idle;
    }

    fn auto_start_allowed(&self, next_kind: SegmentKind) -> bool {
        if next_kind.is_focus() {
            self.auto_start_focus
        } else {
            self.auto_start_breaks
        }
    }

    fn segment_state(&self, index: usize) -> SegmentState {
        match self.status {
            TimerStatus::Idle | TimerStatus::Running | TimerStatus::Paused => {
                if index < self.index {
                    SegmentState::Done
                } else if index == self.index {
                    SegmentState::Active
                } else {
                    SegmentState::Pending
                }
            }
            TimerStatus::SegmentComplete | TimerStatus::SessionComplete => {
                if index <= self.index {
                    SegmentState::Done
                } else {
                    SegmentState::Pending
                }
            }
        }
    }
}

/// Converts a [`Duration`] to whole milliseconds without overflowing.
pub(crate) fn duration_millis(duration: Duration) -> u64 {
    u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests {
    use super::{
        AUTO_ADVANCE_DELAY, AUTO_ADVANCE_DELAY_MS, Rhythm, SegmentKind, SegmentState, TimerEngine,
        TimerStatus,
    };
    use std::time::{Duration, SystemTime};

    const BASE_SECS: u64 = 1_700_000_000;

    /// A deterministic wall clock based at a fixed epoch, with a millisecond
    /// offset from it.
    fn at(offset_ms: u64) -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_secs(BASE_SECS) + Duration::from_millis(offset_ms)
    }

    fn engine(total_min: u32) -> TimerEngine {
        TimerEngine::new(total_min, Rhythm::STANDARD, true, true)
    }

    fn engine_with_auto(total_min: u32, breaks: bool, focus: bool) -> TimerEngine {
        TimerEngine::new(total_min, Rhythm::STANDARD, breaks, focus)
    }

    #[test]
    fn new_engine_is_idle_with_a_full_first_segment() {
        let timer = engine(60);
        let snapshot = timer.snapshot(at(0));
        assert_eq!(snapshot.status, TimerStatus::Idle);
        assert_eq!(snapshot.index, 0);
        assert_eq!(snapshot.remaining_ms, 25 * 60 * 1000);
        assert_eq!(snapshot.duration_ms, 25 * 60 * 1000);
        assert_eq!(snapshot.progress, 0.0);
        assert_eq!(snapshot.focused_ms, 0);
        assert_eq!(snapshot.plan_total_min, 60);
        assert_eq!(snapshot.effective_rhythm, Rhythm::STANDARD);
        assert_eq!(snapshot.schedule.len(), 4);
        assert_eq!(snapshot.schedule[0].state, SegmentState::Active);
        assert_eq!(snapshot.schedule[1].state, SegmentState::Pending);
        assert!(!timer.auto_advancing());
        assert!(!timer.is_counting());
    }

    #[test]
    fn starting_counts_down_from_an_absolute_deadline() {
        let mut timer = engine(60);
        timer.start(at(0));
        assert_eq!(timer.status(), TimerStatus::Running);
        assert!(timer.is_counting());

        let snapshot = timer.snapshot(at(61_000));
        assert_eq!(snapshot.remaining_ms, 1_500_000 - 61_000);
        assert!((snapshot.progress - 61.0 / 1500.0).abs() < f64::EPSILON);
    }

    #[test]
    fn pausing_freezes_remaining_and_resuming_uses_a_new_deadline() {
        let mut timer = engine(60);
        timer.start(at(0));
        timer.pause(at(100_000));
        assert_eq!(timer.status(), TimerStatus::Paused);
        assert_eq!(timer.snapshot(at(100_000)).remaining_ms, 1_400_000);
        // The wall clock keeps moving while paused: remaining time must not.
        assert_eq!(timer.snapshot(at(500_000)).remaining_ms, 1_400_000);

        timer.start(at(600_000));
        assert_eq!(timer.status(), TimerStatus::Running);
        assert_eq!(timer.snapshot(at(700_000)).remaining_ms, 1_300_000);

        // The deadline is 600_000 + 1_400_000 = 2_000_000 ms.
        assert!(timer.tick(at(1_999_999)).completion.is_none());
        let tick = timer.tick(at(2_000_000));
        assert!(tick.completion.is_some());
    }

    #[test]
    fn completed_focus_segment_reports_details_and_schedules_auto_advance() {
        let mut timer = engine(60);
        timer.start(at(0));
        let tick = timer.tick(at(1_500_000));

        let completion = tick.completion.expect("focus segment should complete");
        assert_eq!(completion.kind, SegmentKind::Focus);
        assert_eq!(completion.duration_ms, 1_500_000);
        assert_eq!(completion.started_at, at(0));
        assert_eq!(completion.ended_at, at(1_500_000));
        assert_eq!(completion.next_kind, Some(SegmentKind::ShortBreak));
        assert!(!completion.session_complete);
        assert!(tick.transitioned);
        assert!(!tick.auto_started);

        let snapshot = timer.snapshot(at(1_500_000));
        assert_eq!(snapshot.status, TimerStatus::SegmentComplete);
        assert_eq!(snapshot.index, 0);
        assert_eq!(snapshot.remaining_ms, 0);
        assert_eq!(snapshot.duration_ms, 1_500_000);
        assert_eq!(snapshot.progress, 1.0);
        assert_eq!(snapshot.focused_ms, 1_500_000);
        assert_eq!(snapshot.schedule[0].state, SegmentState::Done);
        assert_eq!(snapshot.schedule[1].state, SegmentState::Pending);
        assert!(timer.auto_advancing());
        assert!(timer.is_counting());
    }

    #[test]
    fn auto_advance_starts_the_next_segment_exactly_after_the_delay() {
        let mut timer = engine(60);
        timer.start(at(0));
        timer.tick(at(1_500_000));

        let before = timer.tick(at(1_500_000 + AUTO_ADVANCE_DELAY_MS - 1));
        assert!(!before.transitioned);

        let advanced = timer.tick(at(1_500_000 + AUTO_ADVANCE_DELAY_MS));
        assert!(advanced.transitioned);
        assert!(advanced.auto_started);

        let snapshot = timer.snapshot(at(1_500_000 + AUTO_ADVANCE_DELAY_MS));
        assert_eq!(snapshot.status, TimerStatus::Running);
        assert_eq!(snapshot.index, 1);
        assert_eq!(snapshot.schedule[1].kind, SegmentKind::ShortBreak);
        assert_eq!(snapshot.remaining_ms, 5 * 60 * 1000);
        assert_eq!(AUTO_ADVANCE_DELAY_MS, 2000);
        assert_eq!(AUTO_ADVANCE_DELAY, Duration::from_millis(2000));
    }

    #[test]
    fn completion_after_a_sleep_uses_the_deadline_as_end_time() {
        let mut timer = engine(60);
        timer.start(at(0));
        // The tick thread was asleep for a long time; the segment deadline was
        // at 1_500_000 ms, which is when the segment really ended.
        let tick = timer.tick(at(10_000_000));
        let completion = tick.completion.expect("focus segment should complete");
        assert_eq!(completion.started_at, at(0));
        assert_eq!(completion.ended_at, at(1_500_000));

        // The two second countdown starts when the completion is observed.
        timer.tick(at(10_001_999));
        assert_eq!(timer.status(), TimerStatus::SegmentComplete);
        timer.tick(at(10_002_000));
        assert_eq!(timer.status(), TimerStatus::Running);
        assert_eq!(timer.index(), 1);
    }

    #[test]
    fn auto_advance_can_be_disabled_and_continue_waits_for_the_user() {
        let mut timer = engine_with_auto(60, false, false);
        timer.start(at(0));
        let tick = timer.tick(at(1_500_000));
        assert!(tick.completion.is_some());
        assert!(!timer.auto_advancing());
        assert!(!timer.is_counting());

        assert!(!timer.tick(at(1_600_000)).transitioned);
        assert_eq!(timer.status(), TimerStatus::SegmentComplete);

        timer.start(at(1_600_000));
        let snapshot = timer.snapshot(at(1_600_000));
        assert_eq!(snapshot.status, TimerStatus::Running);
        assert_eq!(snapshot.index, 1);
        assert_eq!(snapshot.remaining_ms, 5 * 60 * 1000);
    }

    #[test]
    fn auto_advance_respects_the_flag_of_the_upcoming_segment() {
        // Auto-start breaks but not focus.
        let mut timer = engine_with_auto(60, true, false);
        timer.start(at(0));
        timer.tick(at(1_500_000));
        assert!(timer.auto_advancing());
        timer.tick(at(1_500_000 + AUTO_ADVANCE_DELAY_MS));
        assert_eq!(timer.status(), TimerStatus::Running);
        assert_eq!(timer.index(), 1);

        // Finish the 5 minute break: the next segment is a focus block and the
        // focus auto-start switch is off, so the engine must wait.
        let break_end = 1_500_000 + AUTO_ADVANCE_DELAY_MS + 5 * 60 * 1000;
        let tick = timer.tick(at(break_end));
        assert_eq!(
            tick.completion.expect("break should complete").next_kind,
            Some(SegmentKind::Focus)
        );
        assert!(!timer.auto_advancing());
        assert_eq!(timer.status(), TimerStatus::SegmentComplete);
    }

    #[test]
    fn last_segment_completes_the_session_and_start_begins_a_new_one() {
        // 28 min standard rhythm folds into a single 28 minute focus block.
        let mut timer = engine(28);
        timer.start(at(0));
        let tick = timer.tick(at(28 * 60 * 1000));
        let completion = tick.completion.expect("the only segment should complete");
        assert!(completion.session_complete);
        assert_eq!(completion.next_kind, None);
        assert_eq!(timer.status(), TimerStatus::SessionComplete);
        assert!(!timer.auto_advancing());
        assert!(!timer.is_counting());

        let snapshot = timer.snapshot(at(28 * 60 * 1000));
        assert_eq!(snapshot.focused_ms, 28 * 60 * 1000);
        assert!(
            snapshot
                .schedule
                .iter()
                .all(|s| s.state == SegmentState::Done)
        );

        timer.start(at(2_000_000));
        let restarted = timer.snapshot(at(2_000_000));
        assert_eq!(restarted.status, TimerStatus::Running);
        assert_eq!(restarted.index, 0);
        assert_eq!(restarted.focused_ms, 0);
        assert_eq!(restarted.remaining_ms, 28 * 60 * 1000);
    }

    #[test]
    fn reset_reloads_the_current_segment_without_losing_focus_time() {
        let mut timer = engine_with_auto(60, false, false);
        timer.start(at(0));
        timer.tick(at(1_500_000));
        assert_eq!(timer.focused_ms(), 1_500_000);

        timer.reset();
        let snapshot = timer.snapshot(at(1_500_000));
        assert_eq!(snapshot.status, TimerStatus::Idle);
        assert_eq!(snapshot.index, 0);
        assert_eq!(snapshot.remaining_ms, 1_500_000);
        assert_eq!(snapshot.focused_ms, 1_500_000);

        // Completing the block again accumulates more focus time.
        timer.start(at(2_000_000));
        timer.tick(at(3_500_000));
        assert_eq!(timer.focused_ms(), 3_000_000);
    }

    #[test]
    fn navigation_loads_idle_segments_and_validates_the_index() {
        let mut timer = engine(60);
        timer.select(2).expect("index 2 exists");
        assert_eq!(timer.index(), 2);
        assert_eq!(timer.status(), TimerStatus::Idle);

        timer.prev();
        assert_eq!(timer.index(), 1);
        timer.next();
        assert_eq!(timer.index(), 2);
        timer.next();
        assert_eq!(timer.index(), 3);
        // At the last segment "next" has nowhere to go.
        timer.next();
        assert_eq!(timer.index(), 3);
        assert_eq!(timer.status(), TimerStatus::Idle);

        let snapshot = timer.snapshot(at(0));
        assert_eq!(snapshot.schedule[0].state, SegmentState::Done);
        assert_eq!(snapshot.schedule[1].state, SegmentState::Done);
        assert_eq!(snapshot.schedule[2].state, SegmentState::Done);
        assert_eq!(snapshot.schedule[3].state, SegmentState::Active);

        let error = timer.select(99).expect_err("index 99 does not exist");
        assert!(error.contains("out of range"));
        assert_eq!(timer.index(), 3);
    }

    #[test]
    fn next_after_a_finished_session_starts_over_from_the_beginning() {
        let mut timer = engine(28);
        timer.start(at(0));
        timer.tick(at(28 * 60 * 1000));
        assert_eq!(timer.status(), TimerStatus::SessionComplete);

        timer.next();
        let snapshot = timer.snapshot(at(28 * 60 * 1000));
        assert_eq!(snapshot.status, TimerStatus::Idle);
        assert_eq!(snapshot.index, 0);
        assert_eq!(snapshot.focused_ms, 0);
    }

    #[test]
    fn toggling_pauses_and_resumes() {
        let mut timer = engine(60);
        timer.toggle(at(0));
        assert_eq!(timer.status(), TimerStatus::Running);
        timer.toggle(at(10_000));
        assert_eq!(timer.status(), TimerStatus::Paused);
        timer.toggle(at(20_000));
        assert_eq!(timer.status(), TimerStatus::Running);
        timer.pause(at(20_000));
        assert_eq!(timer.status(), TimerStatus::Paused);
        // Pausing twice is a no-op.
        timer.pause(at(30_000));
        assert_eq!(timer.status(), TimerStatus::Paused);
    }

    #[test]
    fn auto_start_switches_apply_live_after_a_completion() {
        let mut timer = engine_with_auto(60, false, false);
        timer.start(at(0));
        timer.tick(at(1_500_000));
        assert!(!timer.auto_advancing());

        timer.set_auto_start(true, true, at(1_501_000));
        assert!(timer.auto_advancing());
        timer.tick(at(1_501_000 + AUTO_ADVANCE_DELAY_MS));
        assert_eq!(timer.status(), TimerStatus::Running);
        assert_eq!(timer.index(), 1);
    }

    #[test]
    fn disabling_auto_start_cancels_a_pending_advance() {
        let mut timer = engine(60);
        timer.start(at(0));
        timer.tick(at(1_500_000));
        assert!(timer.auto_advancing());

        timer.set_auto_start(false, false, at(1_500_100));
        assert!(!timer.auto_advancing());
        timer.tick(at(1_500_100 + AUTO_ADVANCE_DELAY_MS));
        assert_eq!(timer.status(), TimerStatus::SegmentComplete);
    }

    #[test]
    fn rebuild_resets_the_progression() {
        let mut timer = engine(60);
        timer.start(at(0));
        timer.tick(at(1_500_000));
        timer.rebuild(45, Rhythm::DEEP);

        let snapshot = timer.snapshot(at(2_000_000));
        assert_eq!(snapshot.status, TimerStatus::Idle);
        assert_eq!(snapshot.index, 0);
        assert_eq!(snapshot.plan_total_min, 45);
        assert_eq!(snapshot.focused_ms, 0);
        assert_eq!(snapshot.effective_rhythm, Rhythm::DEEP);
        assert_eq!(snapshot.remaining_ms, 45 * 60 * 1000);
    }

    #[test]
    fn idle_and_paused_ticks_do_nothing() {
        let mut timer = engine(60);
        let tick = timer.tick(at(10_000));
        assert!(!tick.transitioned);
        assert!(tick.completion.is_none());

        timer.start(at(0));
        timer.pause(at(1_000));
        let tick = timer.tick(at(1_000_000));
        assert!(!tick.transitioned);
        assert!(tick.completion.is_none());
    }

    #[test]
    fn clock_that_moves_backwards_never_exceeds_the_segment_duration() {
        let mut timer = engine(60);
        timer.start(at(0));
        // A wall clock jump into the past must not produce a remaining time
        // longer than the segment itself.
        let snapshot = timer.snapshot(at(0).checked_sub(Duration::from_secs(60)).unwrap());
        assert_eq!(snapshot.remaining_ms, 1_500_000);
        assert_eq!(snapshot.progress, 0.0);
    }
}
