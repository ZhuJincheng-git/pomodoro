//! Native completion notifications.
//!
//! Notifications are only a courtesy: a failing notification system must never
//! affect the timer, so every error is logged and otherwise ignored.

use tauri::AppHandle;
use tauri_plugin_notification::NotificationExt;

use crate::engine::{SegmentCompletion, SegmentKind, TimerSnapshot};
use crate::settings::{AppSettings, LanguageId, ReminderMode};

/// Shows the OS notification for a completed segment in `system` reminder mode.
pub fn segment_completed(
    app: &AppHandle,
    settings: &AppSettings,
    completion: &SegmentCompletion,
    snapshot: &TimerSnapshot,
) {
    if settings.reminder_mode != ReminderMode::System {
        return;
    }
    let Some((title, body)) = message(settings.language, completion, snapshot) else {
        return;
    };
    if let Err(error) = app.notification().builder().title(title).body(body).show() {
        log::warn!("failed to show the completion notification: {error}");
    }
}

fn message(
    language: LanguageId,
    completion: &SegmentCompletion,
    snapshot: &TimerSnapshot,
) -> Option<(String, String)> {
    let zh = language == LanguageId::Zh;

    if completion.session_complete {
        let segments = snapshot.schedule.len();
        let focused_min = snapshot.focused_ms / 60_000;
        return Some(if zh {
            (
                "本次专注完成 🎉".to_string(),
                format!("你完成了全部 {segments} 个时段，共专注 {focused_min} 分钟。"),
            )
        } else {
            (
                "Session complete 🎉".to_string(),
                format!("You finished all {segments} segments — {focused_min} min focused."),
            )
        });
    }

    let next_kind = completion.next_kind?;
    let next_minutes = next_segment_minutes(snapshot);

    if completion.kind.is_focus() {
        let next_is_long = next_kind == SegmentKind::LongBreak;
        Some(if zh {
            let break_name = if next_is_long {
                "长休息"
            } else {
                "短休息"
            };
            (
                "专注完成".to_string(),
                format!("干得好！接下来是 {next_minutes} 分钟的{break_name}，起来活动一下吧。"),
            )
        } else {
            let break_name = if next_is_long {
                "long break"
            } else {
                "short break"
            };
            (
                "Focus complete".to_string(),
                format!(
                    "Nice work! A {next_minutes} min {break_name} is next — step away for a moment."
                ),
            )
        })
    } else {
        Some(if zh {
            (
                "休息结束".to_string(),
                format!("下一段专注 {next_minutes} 分钟，准备好了吗？"),
            )
        } else {
            (
                "Break over".to_string(),
                format!("Next focus block: {next_minutes} min. Ready?"),
            )
        })
    }
}

/// Duration of the segment that follows the completed one, in whole minutes.
fn next_segment_minutes(snapshot: &TimerSnapshot) -> u32 {
    snapshot
        .schedule
        .get(snapshot.index + 1)
        .map_or(0, |segment| segment.duration_sec.div_ceil(60))
}
