/**
 * Celebration effects available to plugins.
 *
 * The list mirrors the canvas-confetti demo library linked from the plugin
 * documentation; `random` is not an effect but "pick one of the effects at
 * runtime". Keep the ids in sync with `src-tauri/src/celebration.rs` and the
 * shipped `examples/plugins/celebration/plugin.json`.
 */
export const CELEBRATION_EFFECTS = [
  { id: 'classic-burst', label: '爆炸式彩带' },
  { id: 'confetti-rain', label: '彩带雨' },
  { id: 'fireworks', label: '烟花爆炸' },
  { id: 'rainbow-celebration', label: '彩虹庆祝' },
  { id: 'gold-coins', label: '金币喷洒' },
  { id: 'matrix-rain', label: '黑客矩阵' },
  { id: 'space-wormhole', label: '宇宙虫洞' },
  { id: 'dragon-breath', label: '龙息火焰' },
  { id: 'quantum-explosion', label: '量子爆炸' },
  { id: 'galaxy-spiral', label: '星系漩涡' },
  { id: 'candy-shower', label: '糖果雨' },
  { id: 'lightning-storm', label: '雷电风暴' },
  { id: 'aurora-dance', label: '极光舞蹈' },
  { id: 'pixel-explosion', label: '像素爆炸' },
] as const;

/** Plugin value that asks the host to choose an effect at random. */
export const CELEBRATION_RANDOM = 'random' as const;

export type CelebrationPreset =
  typeof CELEBRATION_RANDOM | (typeof CELEBRATION_EFFECTS)[number]['id'];

/** Every value a plugin may pass to `orbit.celebration()`. */
export const CELEBRATION_PRESETS: readonly string[] = [
  CELEBRATION_RANDOM,
  ...CELEBRATION_EFFECTS.map((effect) => effect.id),
];

/** Runtime validation for the worker → host RPC and the Rust command. */
export function isCelebrationPreset(value: unknown): value is CelebrationPreset {
  return typeof value === 'string' && CELEBRATION_PRESETS.includes(value);
}

/** Resolve `random` into one concrete effect id. */
export function resolveCelebrationPreset(preset: CelebrationPreset): string {
  if (preset !== CELEBRATION_RANDOM) {
    return preset;
  }
  const index = Math.floor(Math.random() * CELEBRATION_EFFECTS.length);
  return CELEBRATION_EFFECTS[index]?.id ?? 'classic-burst';
}
