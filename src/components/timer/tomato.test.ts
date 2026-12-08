import { describe, expect, it } from 'vitest';

import {
  TOMATO_RAMP,
  buildTomatoMesh,
  mulberry32,
  projectTomatoMesh,
  rampIndex,
  randomTomatoConfig,
} from '@/components/timer/tomato';

function deterministicConfig(): ReturnType<typeof randomTomatoConfig> {
  return randomTomatoConfig(mulberry32(42));
}

describe('tomato mesh', () => {
  it('generates a configuration inside the reference ranges', () => {
    for (let seed = 1; seed <= 20; seed += 1) {
      const config = randomTomatoConfig(mulberry32(seed));
      expect(config.B).toBeGreaterThanOrEqual(5);
      expect(config.B).toBeLessThanOrEqual(8);
      expect(config.S).toBeGreaterThanOrEqual(3);
      expect(config.S).toBeLessThanOrEqual(16);
      expect(config.split).toBeGreaterThanOrEqual(0);
      expect(config.lobe).toBeGreaterThanOrEqual(0.044);
      expect(config.lobe).toBeLessThan(0.078);
      expect(config.squash).toBeGreaterThanOrEqual(0.874);
      expect(config.squash).toBeLessThan(0.926);
      expect(config.dimple).toBeGreaterThanOrEqual(0.236);
      expect(config.dimple).toBeLessThan(0.292);
      expect(config.sag).toBeGreaterThanOrEqual(1.018);
      expect(config.sag).toBeLessThan(1.048);
    }
  });

  it('builds a deterministic mesh with sorted, finite faces', () => {
    const config = deterministicConfig();
    const first = buildTomatoMesh(config);
    const second = buildTomatoMesh(config);

    expect(first.n).toBe(first.vertices.length);
    expect(first.n).toBeGreaterThan(50);
    expect(first.faces.length).toBeGreaterThan(50);
    expect(first.faces.map((face) => face.tri)).toEqual(second.faces.map((face) => face.tri));
    expect(first.faces.every((face) => Number.isFinite(face.depth))).toBe(true);
    expect(first.vertices.every((point) => point.every(Number.isFinite))).toBe(true);

    for (let i = 1; i < first.faces.length; i += 1) {
      expect(first.faces[i - 1]!.depth).toBeLessThanOrEqual(first.faces[i]!.depth);
    }
    expect(new Set(first.faces.map((face) => face.shade))).toEqual(new Set([0, 1, 2, 3, 4, 5, 6]));
  });

  it('has a seven-step shading ramp with bounded indices', () => {
    expect(TOMATO_RAMP).toHaveLength(7);
    expect(rampIndex(-10)).toBe(0);
    expect(rampIndex(10)).toBe(6);
    const indices = Array.from({ length: 41 }, (_, index) => rampIndex(-1 + index / 20));
    expect(indices.every((value) => value >= 0 && value <= 6)).toBe(true);
  });

  it('projects vertices around the stage centre', () => {
    const mesh = buildTomatoMesh(deterministicConfig());
    projectTomatoMesh(mesh, {
      bodyR: 120,
      scale: 1,
      zoom: 1,
      rot: 0,
      shX: 0,
      shY: 0,
      sqX: 1,
      sqY: 1,
      ox: 200,
      oy: 180,
    });

    const xs = Array.from(mesh.px);
    const ys = Array.from(mesh.py);
    expect(xs.every(Number.isFinite)).toBe(true);
    expect(ys.every(Number.isFinite)).toBe(true);
    expect(Math.min(...xs)).toBeLessThan(200);
    expect(Math.max(...xs)).toBeGreaterThan(200);
    expect(Math.min(...ys)).toBeLessThan(180);
    expect(Math.max(...ys)).toBeGreaterThan(180);
  });
});
