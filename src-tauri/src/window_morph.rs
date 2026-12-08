//! Smooth native window morphing.
//!
//! A frameless window that changes between the normal, mini and fullscreen
//! layouts needs an animated geometry transition. Doing that from the WebView
//! costs two IPC round-trips per frame and produces visible stepping/oscillation
//! on Windows, so the animation runs natively instead: one command starts a
//! 60 fps loop that applies size and position together on the main thread.
//!
//! Only one animation may run at a time. Every call bumps a generation counter;
//! older loops notice the change and stop before their next frame, which also
//! makes rapid mini/fullscreen toggles safe.

use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::Duration;

use serde::Deserialize;
use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewWindow};

/// Target frame cadence of the native animation (60 fps).
const FRAME_INTERVAL_MS: u64 = 16;
/// Longest accepted animation, to keep a malicious/NaN call bounded.
const MAX_DURATION_MS: u64 = 2000;

/// Monotonic animation generation; the newest command wins.
static GENERATION: AtomicU64 = AtomicU64::new(0);

/// Logical (DPI independent) rectangle passed from the shell.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MorphTarget {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// Cancels an animation started by [`morph_window`].
///
/// # Errors
///
/// Never fails; the result keeps the JS side symmetrical with the other
/// commands.
#[tauri::command]
pub fn cancel_window_morph() -> Result<(), String> {
    GENERATION.fetch_add(1, Ordering::SeqCst);
    Ok(())
}

/// Animates the main window to `target` over `duration` milliseconds.
///
/// The command resolves only after the last frame was applied, so callers can
/// await it before changing native state (for example before entering native
/// fullscreen).
///
/// # Errors
///
/// Returns a human-readable message when the main window is missing, its
/// geometry cannot be read, or the target is not a finite positive rectangle.
#[tauri::command]
pub async fn morph_window(
    app: AppHandle,
    target: MorphTarget,
    duration: u64,
) -> Result<(), String> {
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "the main window is not available".to_string())?;
    let scale = window
        .scale_factor()
        .map_err(|error| format!("failed to read the window scale factor: {error}"))?;
    let position = window
        .outer_position()
        .map_err(|error| format!("failed to read the window position: {error}"))?;
    let size = window
        .outer_size()
        .map_err(|error| format!("failed to read the window size: {error}"))?;

    if !target.x.is_finite()
        || !target.y.is_finite()
        || !target.width.is_finite()
        || !target.height.is_finite()
        || target.width < 1.0
        || target.height < 1.0
    {
        return Err("invalid window morph target".to_string());
    }

    let from = [
        f64::from(position.x),
        f64::from(position.y),
        f64::from(size.width),
        f64::from(size.height),
    ];
    let to = [
        target.x * scale,
        target.y * scale,
        (target.width * scale).max(1.0),
        (target.height * scale).max(1.0),
    ];

    let duration = duration.min(MAX_DURATION_MS);
    let frames = ((duration as f64) / (FRAME_INTERVAL_MS as f64))
        .round()
        .max(1.0) as u32;
    let generation = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let app_handle = app.clone();

    tauri::async_runtime::spawn_blocking(move || {
        for frame in 1..=frames {
            if GENERATION.load(Ordering::SeqCst) != generation {
                return Ok(());
            }

            let progress = ease_out_quart(f64::from(frame) / f64::from(frames));
            let bounds = interpolate(from, to, progress);
            let frame_window = window.clone();
            app_handle
                .run_on_main_thread(move || {
                    let width = bounds[2].round().max(1.0) as u32;
                    let height = bounds[3].round().max(1.0) as u32;
                    let x = bounds[0].round() as i32;
                    let y = bounds[1].round() as i32;
                    apply_frame(&frame_window, x, y, width, height);
                })
                .map_err(|error| format!("failed to schedule a window morph frame: {error}"))?;

            if frame < frames {
                thread::sleep(Duration::from_millis(FRAME_INTERVAL_MS));
            }
        }
        Ok(())
    })
    .await
    .map_err(|error| format!("the window morph task failed: {error}"))?
}

/// Interpolates the four physical geometry values.
fn interpolate(from: [f64; 4], to: [f64; 4], progress: f64) -> [f64; 4] {
    let clamp = progress.clamp(0.0, 1.0);
    [
        from[0] + (to[0] - from[0]) * clamp,
        from[1] + (to[1] - from[1]) * clamp,
        from[2] + (to[2] - from[2]) * clamp,
        from[3] + (to[3] - from[3]) * clamp,
    ]
}

/// Ease-out quart: fast start, gentle settle (matches the CSS motion language).
fn ease_out_quart(progress: f64) -> f64 {
    let remaining = 1.0 - progress.clamp(0.0, 1.0);
    1.0 - remaining.powi(4)
}

/// Applies one animation frame.
///
/// On Windows a single `SetWindowPos` moves and resizes the window atomically.
/// Calling tao's `set_size` and `set_position` separately produces two window
/// messages per frame, and the compositor can present the intermediate state —
/// which reads as a left/right shimmer while expanding. Other platforms use the
/// portable Tauri setters (their compositors update atomically).
#[cfg(windows)]
fn apply_frame(window: &WebviewWindow, x: i32, y: i32, width: u32, height: u32) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SWP_NOACTIVATE, SWP_NOOWNERZORDER, SWP_NOZORDER, SetWindowPos,
    };

    match window.hwnd() {
        Ok(hwnd) => {
            // SAFETY: `hwnd` is a valid top-level window handle owned by Tauri and
            // we are on the main thread inside `run_on_main_thread`. The flag set
            // only changes geometry without z-order/activation side effects.
            #[allow(unsafe_code)]
            unsafe {
                SetWindowPos(
                    hwnd.0.cast(),
                    std::ptr::null_mut(),
                    x,
                    y,
                    width as i32,
                    height as i32,
                    SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
                );
            }
        }
        Err(error) => {
            log::warn!("could not read the window handle for a morph frame: {error}");
            let _ = window.set_size(PhysicalSize::new(width, height));
            let _ = window.set_position(PhysicalPosition::new(x, y));
        }
    }
}

#[cfg(not(windows))]
fn apply_frame(window: &WebviewWindow, x: i32, y: i32, width: u32, height: u32) {
    let _ = window.set_size(PhysicalSize::new(width, height));
    let _ = window.set_position(PhysicalPosition::new(x, y));
}

#[cfg(test)]
mod tests {
    use super::{MorphTarget, ease_out_quart, interpolate};

    #[test]
    fn ease_out_quart_hits_both_ends() {
        assert!((ease_out_quart(0.0) - 0.0).abs() < f64::EPSILON);
        assert!((ease_out_quart(1.0) - 1.0).abs() < f64::EPSILON);
        assert!(ease_out_quart(0.5) > 0.5);
    }

    #[test]
    fn interpolation_stays_monotonic() {
        let from = [0.0, 0.0, 100.0, 100.0];
        let to = [200.0, 100.0, 400.0, 300.0];
        let mut last = from;
        for step in 0..=10 {
            let next = interpolate(from, to, f64::from(step) / 10.0);
            assert!(next[0] >= last[0]);
            assert!(next[1] >= last[1]);
            assert!(next[2] >= last[2]);
            assert!(next[3] >= last[3]);
            last = next;
        }
        assert_eq!(last, to);
    }

    #[test]
    fn morph_target_deserialises_camel_case() {
        let target: MorphTarget =
            serde_json::from_str(r#"{"x":1.5,"y":2.5,"width":300.0,"height":120.0}"#)
                .expect("the morph target should deserialize");
        assert_eq!(target.width, 300.0);
        assert_eq!(target.height, 120.0);
    }
}
