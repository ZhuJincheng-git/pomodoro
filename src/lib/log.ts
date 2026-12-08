/**
 * Persist important events and failures in the rotating app log.
 *
 * The frontend has no console once the window is hidden, so errors that impact
 * the user (window morph, bootstrap) are mirrored to `<log dir>/Orbit.log` via
 * the log plugin. The returned promises are intentionally swallowed: logging
 * must never become another failure path.
 */
import { error as logError, info as logInfoMessage } from '@tauri-apps/plugin-log';

function describe(error: unknown): string {
  if (error instanceof Error) {
    return `${error.name}: ${error.message}`;
  }
  return String(error);
}

export function logFailure(message: string, error: unknown): void {
  console.error(message, error);
  void logError(`${message}: ${describe(error)}`).catch(() => undefined);
}

export function logEvent(message: string): void {
  void logInfoMessage(message).catch(() => undefined);
}
