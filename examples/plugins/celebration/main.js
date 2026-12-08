/**
 * Session celebration — example JavaScript plugin.
 *
 * Runs inside the sandboxed Web Worker. When the last segment of a plan is
 * completed it asks the shell for a fullscreen confetti celebration. Changing
 * the effect in the plugin settings previews it in the current window without
 * entering fullscreen or switching views.
 */
function currentEffect() {
  const settings = orbit.getSettings() || {};
  return typeof settings.effect === 'string' && settings.effect ? settings.effect : 'random';
}

// The initial settings snapshot is already available synchronously; remember it
// so the first host settings push does not count as a change (and never plays a
// preview on startup).
let lastEffect = currentEffect();

orbit.on('settings.changed', () => {
  const nextEffect = currentEffect();
  if (nextEffect === lastEffect) {
    return;
  }
  lastEffect = nextEffect;
  orbit.previewCelebration(nextEffect).catch((error) => {
    orbit.log('celebration preview failed', String(error));
  });
});

orbit.on('session.completed', async () => {
  try {
    await orbit.celebration(currentEffect());
  } catch (error) {
    orbit.log('celebration failed', String(error));
  }
});
