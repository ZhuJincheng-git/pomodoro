/**
 * Retry helper for the initial Rust handshake.
 *
 * Tauri creates webview windows before the application `setup` hook runs. On a
 * slow login (cold disk, WebView2 startup, shell/COM contention) the page can
 * call `bootstrap` before the managed state exists, which would otherwise show
 * the fatal boot screen. A few short retries turn that race back into a normal
 * startup while still surfacing a real, persistent failure.
 */

/** Delays between attempts; the total wait is about 2.1 seconds. */
export const BOOTSTRAP_RETRY_DELAYS = [120, 180, 250, 350, 500, 700] as const;

export interface BootstrapRetryOptions {
  /** Delay before each retry (defaults to `BOOTSTRAP_RETRY_DELAYS`). */
  delays?: readonly number[];
  /** Skip the remaining attempts after the component unmounts. */
  isCancelled?: () => boolean;
  /** Called after a failed attempt, before waiting for the next one. */
  onRetry?: (error: unknown, attempt: number) => void;
  /** Test seam for the timer. */
  wait?: (milliseconds: number) => Promise<void>;
}

function defaultWait(milliseconds: number): Promise<void> {
  return new Promise((resolve) => {
    setTimeout(resolve, milliseconds);
  });
}

/**
 * Calls `load` until it succeeds, a cancellation is observed, or every delay is
 * exhausted. Returns `null` when cancelled; rethrows the last error otherwise.
 */
export async function bootstrapWithRetry<T>(
  load: () => Promise<T>,
  options: BootstrapRetryOptions = {},
): Promise<T | null> {
  const delays = options.delays ?? BOOTSTRAP_RETRY_DELAYS;
  const wait = options.wait ?? defaultWait;
  let lastError: unknown;

  for (let attempt = 0; attempt <= delays.length; attempt += 1) {
    if (options.isCancelled?.()) {
      return null;
    }
    try {
      return await load();
    } catch (error) {
      lastError = error;
      if (attempt >= delays.length || options.isCancelled?.()) {
        break;
      }
      options.onRetry?.(error, attempt + 1);
      await wait(delays[attempt] ?? 0);
    }
  }

  if (options.isCancelled?.()) {
    return null;
  }
  throw lastError;
}
