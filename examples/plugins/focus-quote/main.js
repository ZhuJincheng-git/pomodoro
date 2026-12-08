/**
 * Focus quote — example JavaScript plugin.
 *
 * Runs inside a sandboxed Web Worker with only the `orbit` API available:
 * events, toasts and isolated key/value storage. No DOM, no network, no direct
 * access to the Tauri IPC layer.
 */

let completed = 0;

function settings() {
  return orbit.getSettings() || {};
}

async function loadCounter() {
  const stored = await orbit.storage.get('completed');
  completed = Number.parseInt(stored || '0', 10) || 0;
}

orbit.on('app.started', () => {
  loadCounter();
});

orbit.on('focus.completed', async () => {
  completed += 1;
  await orbit.storage.set('completed', String(completed));
  const values = settings();
  const quote =
    typeof values.quote === 'string' && values.quote.trim() ? values.quote : 'Focus is a habit.';
  const tone = values.tone === 'info' || values.tone === 'error' ? values.tone : 'success';
  await orbit.toast(`${quote} · ${completed}`, tone);
});

loadCounter();
