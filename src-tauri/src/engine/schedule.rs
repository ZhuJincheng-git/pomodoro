//! Construction of a focus session schedule.
//!
//! A plan always fills the requested total duration exactly. The builder is a
//! direct port of the algorithm documented in `docs/ARCHITECTURE.md` §4:
//!
//! ```text
//! left = totalMin, n = 0
//! while left > 0:
//!     n += 1
//!     long = (n % every == 0)
//!     breakLen = long ? longMin : shortMin
//!     focusLen = min(focusMin, left)
//!     if left > focusLen and left - focusLen < breakLen:
//!         focusLen = left          # fold the remainder into the focus block
//!     append(focus, focusLen); left -= focusLen
//!     if left <= 0: break
//!     append(long ? longBreak : shortBreak, min(breakLen, left)); left -= min(breakLen, left)
//! ```
//!
//! Folding the remainder prevents stub breaks at the end of a plan: a leftover
//! shorter than the configured break is absorbed by the preceding focus block.

use serde::{Deserialize, Serialize};

/// One phase of a session plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SegmentKind {
    /// A focused work block.
    Focus,
    /// A short break between focus blocks.
    ShortBreak,
    /// A long break that replaces the short break every `every` focus blocks.
    LongBreak,
}

impl SegmentKind {
    /// The wire representation used by the IPC contract and the CSV export.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Focus => "focus",
            Self::ShortBreak => "shortBreak",
            Self::LongBreak => "longBreak",
        }
    }

    /// `true` for focus blocks, `false` for both break flavours.
    pub const fn is_focus(self) -> bool {
        matches!(self, Self::Focus)
    }
}

impl<'de> Deserialize<'de> for SegmentKind {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Ok(match raw.as_str() {
            "focus" => Self::Focus,
            "shortBreak" => Self::ShortBreak,
            "longBreak" => Self::LongBreak,
            other => {
                // History files written by a newer version must never brick the
                // app; an unknown phase degrades to a plain focus record.
                log::warn!("unknown segment kind {other:?}; falling back to focus");
                Self::Focus
            }
        })
    }
}

/// A planned segment: its kind and its configured duration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Segment {
    /// Focus or break phase.
    pub kind: SegmentKind,
    /// Planned duration in whole seconds.
    pub duration_sec: u32,
}

impl Segment {
    /// Planned duration in milliseconds.
    pub const fn duration_ms(self) -> u64 {
        self.duration_sec as u64 * 1000
    }
}

/// Builds the schedule for a plan, filling `total_min` minutes exactly.
///
/// The rhythm values are in minutes and are converted to whole seconds in the
/// produced [`Segment`]s. They are defensively floored to `1` so that a
/// pathological configuration can never produce an empty or non-terminating
/// plan; callers normally pass values that were already sanitised by the
/// settings layer.
pub fn build_schedule(
    total_min: u32,
    focus_min: u32,
    short_min: u32,
    long_min: u32,
    every: u32,
) -> Vec<Segment> {
    let focus_min = focus_min.max(1);
    let short_min = short_min.max(1);
    let long_min = long_min.max(1);
    let every = every.max(1);

    let mut segments = Vec::new();
    let mut left = total_min;
    let mut block = 0_u32;

    while left > 0 {
        block += 1;
        let is_long = block.is_multiple_of(every);
        let break_len = if is_long { long_min } else { short_min };

        let mut focus_len = focus_min.min(left);
        if left > focus_len && left - focus_len < break_len {
            // Fold the remainder into the focus block instead of emitting a stub
            // break at the end of the plan.
            focus_len = left;
        }

        segments.push(Segment {
            kind: SegmentKind::Focus,
            duration_sec: focus_len * 60,
        });
        left -= focus_len;
        if left == 0 {
            break;
        }

        let break_len = break_len.min(left);
        segments.push(Segment {
            kind: if is_long {
                SegmentKind::LongBreak
            } else {
                SegmentKind::ShortBreak
            },
            duration_sec: break_len * 60,
        });
        left -= break_len;
    }

    segments
}

#[cfg(test)]
mod tests {
    use super::{Segment, SegmentKind, build_schedule};

    /// `(kind, duration_sec)` pairs for readable assertions.
    fn plan(segments: &[Segment]) -> Vec<(SegmentKind, u32)> {
        segments.iter().map(|s| (s.kind, s.duration_sec)).collect()
    }

    fn total_sec(segments: &[Segment]) -> u32 {
        segments.iter().map(|s| s.duration_sec).sum()
    }

    #[test]
    fn standard_rhythm_fills_the_plan() {
        // The reference algorithm may end a plan on a full break (60 = 25+5+25+5).
        assert_eq!(
            plan(&build_schedule(60, 25, 5, 15, 4)),
            vec![
                (SegmentKind::Focus, 1500),
                (SegmentKind::ShortBreak, 300),
                (SegmentKind::Focus, 1500),
                (SegmentKind::ShortBreak, 300),
            ]
        );
    }

    #[test]
    fn deep_rhythm_folds_the_tail_into_a_focus_block() {
        assert_eq!(
            plan(&build_schedule(60, 45, 10, 20, 3)),
            vec![
                (SegmentKind::Focus, 2700),
                (SegmentKind::ShortBreak, 600),
                (SegmentKind::Focus, 300),
            ]
        );
    }

    #[test]
    fn light_rhythm_fills_the_plan() {
        assert_eq!(
            plan(&build_schedule(60, 15, 3, 10, 4)),
            vec![
                (SegmentKind::Focus, 900),
                (SegmentKind::ShortBreak, 180),
                (SegmentKind::Focus, 900),
                (SegmentKind::ShortBreak, 180),
                (SegmentKind::Focus, 900),
                (SegmentKind::ShortBreak, 180),
                (SegmentKind::Focus, 360),
            ]
        );
    }

    #[test]
    fn custom_rhythm_emits_long_breaks_and_folds_the_tail() {
        // 50 min with a 10/2/5 rhythm: the last focus block absorbs the final
        // minute so no 1 minute stub break is generated.
        assert_eq!(
            plan(&build_schedule(50, 10, 2, 5, 3)),
            vec![
                (SegmentKind::Focus, 600),
                (SegmentKind::ShortBreak, 120),
                (SegmentKind::Focus, 600),
                (SegmentKind::ShortBreak, 120),
                (SegmentKind::Focus, 600),
                (SegmentKind::LongBreak, 300),
                (SegmentKind::Focus, 660),
            ]
        );
    }

    #[test]
    fn long_break_replaces_every_nth_break() {
        let segments = build_schedule(360, 25, 5, 15, 4);
        // Long breaks follow focus blocks 4 and 8.
        let mut focus_block = 0;
        for segment in &segments {
            if segment.kind.is_focus() {
                focus_block += 1;
            } else if focus_block == 4 || focus_block == 8 {
                assert_eq!(segment.kind, SegmentKind::LongBreak);
                assert_eq!(segment.duration_sec, 900);
            } else {
                assert_eq!(segment.kind, SegmentKind::ShortBreak);
                assert_eq!(segment.duration_sec, 300);
            }
        }
        assert_eq!(total_sec(&segments), 360 * 60);
    }

    #[test]
    fn long_break_every_single_block() {
        assert_eq!(
            plan(&build_schedule(30, 10, 2, 5, 1)),
            vec![
                (SegmentKind::Focus, 600),
                (SegmentKind::LongBreak, 300),
                (SegmentKind::Focus, 600),
                (SegmentKind::LongBreak, 300),
            ]
        );
    }

    #[test]
    fn remainder_is_folded_into_the_final_focus_block() {
        // 28 minutes with a 25 minute focus: a 3 minute break would be a stub,
        // so the whole remainder becomes one 28 minute focus block.
        assert_eq!(
            plan(&build_schedule(28, 25, 5, 15, 4)),
            vec![(SegmentKind::Focus, 1680)]
        );
        // 50 minutes with a 45 minute focus and a 10 minute break: same folding.
        assert_eq!(
            plan(&build_schedule(50, 45, 10, 20, 3)),
            vec![(SegmentKind::Focus, 3000)]
        );
    }

    #[test]
    fn plan_shorter_than_the_focus_block_is_one_segment() {
        assert_eq!(
            plan(&build_schedule(5, 25, 5, 15, 4)),
            vec![(SegmentKind::Focus, 300)]
        );
        assert_eq!(
            plan(&build_schedule(1, 25, 5, 15, 4)),
            vec![(SegmentKind::Focus, 60)]
        );
    }

    #[test]
    fn empty_total_produces_an_empty_plan() {
        assert!(build_schedule(0, 25, 5, 15, 4).is_empty());
    }

    #[test]
    fn every_supported_total_is_filled_exactly() {
        let rhythms = [
            (25_u32, 5_u32, 15_u32, 4_u32),
            (45, 10, 20, 3),
            (15, 3, 10, 4),
            (10, 2, 5, 3),
        ];
        for total in [
            5_u32, 7, 13, 28, 30, 45, 60, 61, 90, 120, 150, 240, 360, 480,
        ] {
            for (focus, short, long, every) in rhythms {
                let segments = build_schedule(total, focus, short, long, every);
                assert!(!segments.is_empty(), "total {total} produced no segments");
                assert_eq!(
                    total_sec(&segments),
                    total * 60,
                    "total {total} was not filled"
                );
                assert!(segments.iter().all(|s| s.duration_sec > 0));
                // Every phase boundary alternates focus -> break -> focus.
                for (index, segment) in segments.iter().enumerate() {
                    assert_eq!(segment.kind.is_focus(), index % 2 == 0);
                }
            }
        }
    }

    #[test]
    fn defensive_minimums_are_applied() {
        // Zero-valued rhythm fields would otherwise loop forever; they are
        // floored to one minute and the plan is filled with single minute blocks.
        let segments = build_schedule(5, 0, 0, 0, 0);
        assert_eq!(
            plan(&segments),
            vec![
                (SegmentKind::Focus, 60),
                (SegmentKind::LongBreak, 60),
                (SegmentKind::Focus, 60),
                (SegmentKind::LongBreak, 60),
                (SegmentKind::Focus, 60),
            ]
        );
    }
}
