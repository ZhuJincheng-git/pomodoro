/** Celebration bridge: Rust owns the transparent overlay window. */
import { ipc } from '@/api/ipc';

/** Show an effect in the click-through overlay without changing the main window. */
export async function previewCelebration(preset: string): Promise<void> {
  await ipc.showCelebration(preset);
}

/** Show the real celebration in the same transparent overlay. */
export async function playCelebration(preset: string): Promise<void> {
  await ipc.showCelebration(preset);
}
