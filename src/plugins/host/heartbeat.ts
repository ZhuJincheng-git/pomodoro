/**
 * Client-side heartbeat scheduling for JavaScript plugins.
 *
 * Rust schedules heartbeats for `executable` plugins; JavaScript plugins live in
 * the WebView, so the host schedules the same contract for them: either a fixed
 * period or a normal distribution around a mean, clipped to `[min, max]`.
 */
import type { PluginEntry } from '@/types/contract';

/** Whether a plugin declares a heartbeat and subscribes to the hook. */
export function shouldHeartbeat(plugin: PluginEntry): boolean {
  const code = plugin.code;
  return (
    code !== null &&
    code.heartbeat !== null &&
    code.hooks.includes('heartbeat') &&
    code.runtime === 'javascript'
  );
}

/**
 * Draw the next heartbeat delay (milliseconds) from the manifest spec.
 *
 * `random` is injectable so tests are deterministic; it is only consulted for
 * the `normal` mode. The result is clamped to the declared min/max bounds and to
 * at least one second so a malformed spec can never busy-loop.
 */
export function nextHeartbeatDelayMs(
  plugin: PluginEntry,
  random: () => number = Math.random,
  intervalOverrideSec?: number,
): number {
  const heartbeat = plugin.code?.heartbeat;
  if (!heartbeat) {
    return 1000;
  }
  if (heartbeat.mode === 'periodic') {
    const interval =
      intervalOverrideSec !== undefined &&
      Number.isFinite(intervalOverrideSec) &&
      intervalOverrideSec >= 1
        ? intervalOverrideSec
        : heartbeat.intervalSec;
    return Math.max(1000, interval * 1000);
  }

  // Box–Muller transform for a standard normal sample.
  const u1 = Math.min(Math.max(random(), Number.EPSILON), 1 - Number.EPSILON);
  const u2 = random();
  const z = Math.sqrt(-2 * Math.log(u1)) * Math.cos(2 * Math.PI * u2);
  const seconds = heartbeat.meanSec + heartbeat.stddevSec * z;
  const clipped = Math.min(heartbeat.maxSec, Math.max(heartbeat.minSec, seconds));
  return Math.max(1000, clipped * 1000);
}
