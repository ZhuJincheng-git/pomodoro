/**
 * Tomato mesh engine, ported from the standalone `tomato.html` reference.
 *
 * The reference builds a faceted, slightly irregular tomato, shades every face
 * with a seven-step ramp and projects it with a small spring system. This module
 * contains only the deterministic geometry; `TomatoFace` owns the canvas and
 * pointer interaction.
 */

export const TOMATO_TAU = Math.PI * 2;

export const TOMATO_PALETTE = {
  paper: '#F2EDE3',
  skin: '#E24B2C',
  skinLight: '#F26B3A',
  skinDark: '#A32A18',
  leaf: '#4C7A34',
  leafLight: '#6B9B45',
  cavity: '#F5C04A',
} as const;

export type TomatoVec3 = [number, number, number];

export interface TomatoConfig {
  /** Latitude rows. */
  B: number;
  /** Longitude segments per row. */
  S: number;
  /** Longest-edge split count. */
  split: number;
  seed: number;
  lobe: number;
  squash: number;
  dimple: number;
  sag: number;
}

export interface TomatoFace {
  tri: TomatoVec3 | readonly [number, number, number];
  depth: number;
  shade: number;
}

export interface TomatoMesh {
  /** Original unit-sphere vertices after `shapeify`. */
  vertices: TomatoVec3[];
  /** Vertices after the fixed X/Y rotation used for depth sorting. */
  world: TomatoVec3[];
  /** Faces sorted back-to-front. */
  faces: TomatoFace[];
  n: number;
  /** Projected screen-space vertices. */
  px: Float64Array;
  py: Float64Array;
  /** Per-vertex drag displacement and velocity. */
  dx: Float64Array;
  dy: Float64Array;
  vx: Float64Array;
  vy: Float64Array;
}

export interface TomatoProjection {
  bodyR: number;
  scale: number;
  zoom: number;
  rot: number;
  shX: number;
  shY: number;
  sqX: number;
  sqY: number;
  ox: number;
  oy: number;
}

export function clampTomato(value: number, min: number, max: number): number {
  return value < min ? min : value > max ? max : value;
}

/** Small deterministic PRNG used to rebuild the same tomato from a seed. */
export function mulberry32(seed: number): () => number {
  let a = seed;
  return () => {
    a |= 0;
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

function mixHex(from: string, to: string, t: number): string {
  const a: [number, number, number] = [
    parseInt(from.slice(1, 3), 16),
    parseInt(from.slice(3, 5), 16),
    parseInt(from.slice(5, 7), 16),
  ];
  const b: [number, number, number] = [
    parseInt(to.slice(1, 3), 16),
    parseInt(to.slice(3, 5), 16),
    parseInt(to.slice(5, 7), 16),
  ];
  return `rgb(${Math.round(a[0] + (b[0] - a[0]) * t)},${Math.round(
    a[1] + (b[1] - a[1]) * t,
  )},${Math.round(a[2] + (b[2] - a[2]) * t)})`;
}

export const TOMATO_RAMP: readonly string[] = (() => {
  const steps = 7;
  const colors: string[] = [];
  for (let k = 0; k < steps; k += 1) {
    const t = k / (steps - 1);
    colors.push(
      t < 0.5
        ? mixHex(TOMATO_PALETTE.skinDark, TOMATO_PALETTE.skin, t * 2)
        : mixHex(TOMATO_PALETTE.skin, TOMATO_PALETTE.skinLight, (t - 0.5) * 2),
    );
  }
  return colors;
})();

export function rampIndex(lambda: number): number {
  const t = clampTomato(0.5 + lambda * 0.62, 0, 1);
  return clampTomato(Math.floor(t * 7), 0, 6);
}

/** Random topology and body parameters in exactly the reference ranges. */
export function randomTomatoConfig(random: () => number = Math.random): TomatoConfig {
  const n = 58 + Math.floor(random() * 84);
  const b = 5 + Math.floor(random() * 4);
  const s = clampTomato(Math.floor(n / (2 * b)), 3, 16);
  const base = 2 * b * s;
  return {
    B: b,
    S: s,
    split: Math.max(0, Math.ceil((n - base) / 2)),
    seed: Math.floor(random() * 1e9),
    lobe: 0.044 + random() * 0.034,
    squash: 0.874 + random() * 0.052,
    dimple: 0.236 + random() * 0.056,
    sag: 1.018 + random() * 0.03,
  };
}

function shapeify(point: TomatoVec3, config: TomatoConfig): void {
  let [x, y, z] = point;
  const theta = Math.atan2(z, x);
  const lobe = 1 + config.lobe * Math.cos(2 * theta);
  x *= lobe;
  z *= lobe;
  y *= config.squash;
  if (y < 0) {
    y *= config.sag;
  }
  const weight = clampTomato(y * 1.55, 0, 1);
  y -= config.dimple * Math.exp(-4.1 * (x * x + z * z)) * weight;
  point[0] = x;
  point[1] = y;
  point[2] = z;
}

function splitLongest(vertices: TomatoVec3[], triangles: TomatoVec3[], times: number): void {
  for (let k = 0; k < times; k += 1) {
    const edgeFaces = new Map<number, number[]>();
    for (let t = 0; t < triangles.length; t += 1) {
      const tri = triangles[t]!;
      for (let e = 0; e < 3; e += 1) {
        const a = tri[e]!;
        const b = tri[(e + 1) % 3]!;
        const key = a < b ? a * 100000 + b : b * 100000 + a;
        const list = edgeFaces.get(key);
        if (list) {
          list.push(t);
        } else {
          edgeFaces.set(key, [t]);
        }
      }
    }

    let bestKey = -1;
    let bestA = -1;
    let bestB = -1;
    let bestDistance = -1;
    for (const key of edgeFaces.keys()) {
      const a = Math.floor(key / 100000);
      const b = key % 100000;
      const da = vertices[a]!;
      const db = vertices[b]!;
      const distance = (da[0] - db[0]) ** 2 + (da[1] - db[1]) ** 2 + (da[2] - db[2]) ** 2;
      if (distance > bestDistance) {
        bestDistance = distance;
        bestKey = key;
        bestA = a;
        bestB = b;
      }
    }
    if (bestKey < 0) {
      break;
    }

    const a = vertices[bestA]!;
    const b = vertices[bestB]!;
    const mx = (a[0] + b[0]) / 2;
    const my = (a[1] + b[1]) / 2;
    const mz = (a[2] + b[2]) / 2;
    const length = Math.hypot(mx, my, mz) || 1;
    const radius = (Math.hypot(a[0], a[1], a[2]) + Math.hypot(b[0], b[1], b[2])) / 2;
    const middle = vertices.length;
    vertices.push([(mx / length) * radius, (my / length) * radius, (mz / length) * radius]);

    const affected = edgeFaces.get(bestKey) ?? [];
    const dead = new Set(affected);
    const next: TomatoVec3[] = [];
    for (let t = 0; t < triangles.length; t += 1) {
      if (!dead.has(t)) {
        next.push(triangles[t]!);
      }
    }
    for (const t of affected) {
      const tri = triangles[t]!;
      const opposite = tri[0] + tri[1] + tri[2] - bestA - bestB;
      next.push([bestA, middle, opposite]);
      next.push([middle, bestB, opposite]);
    }
    triangles.length = 0;
    triangles.push(...next);
  }
}

const LIGHT: TomatoVec3 = (() => {
  const value: [number, number, number] = [-0.585, 0.585, 0.562];
  const length = Math.hypot(value[0], value[1], value[2]);
  return [value[0] / length, value[1] / length, value[2] / length];
})();

const ROT_Y = -0.34;
const ROT_X = -0.3;

/** Build a deterministic faceted tomato from a config. */
export function buildTomatoMesh(config: TomatoConfig): TomatoMesh {
  const random = mulberry32(config.seed);
  const vertices: TomatoVec3[] = [[0, 1, 0]];
  const rows: number[][] = [];

  for (let i = 1; i <= config.B; i += 1) {
    const phi = (Math.PI * i) / (config.B + 1);
    const row: number[] = [];
    for (let j = 0; j < config.S; j += 1) {
      const theta = (TOMATO_TAU * j) / config.S + (i % 2 ? 0.42 : 0) + (random() - 0.5) * 0.22;
      const sinPhi = Math.sin(phi);
      const cosPhi = Math.cos(phi);
      const radius = 1 + (random() - 0.5) * 0.085;
      row.push(vertices.length);
      vertices.push([
        sinPhi * Math.cos(theta) * radius,
        cosPhi * radius,
        sinPhi * Math.sin(theta) * radius,
      ]);
    }
    rows.push(row);
  }

  const bottom = vertices.length;
  vertices.push([0, -1, 0]);
  const triangles: TomatoVec3[] = [];

  for (let j = 0; j < config.S; j += 1) {
    triangles.push([0, rows[0]![j]!, rows[0]![(j + 1) % config.S]!]);
  }
  for (let i = 0; i < config.B - 1; i += 1) {
    const row0 = rows[i]!;
    const row1 = rows[i + 1]!;
    for (let j = 0; j < config.S; j += 1) {
      const a = row0[j]!;
      const b = row0[(j + 1) % config.S]!;
      const c = row1[j]!;
      const d = row1[(j + 1) % config.S]!;
      triangles.push([a, c, b]);
      triangles.push([b, c, d]);
    }
  }
  for (let j = 0; j < config.S; j += 1) {
    triangles.push([rows[config.B - 1]![j]!, bottom, rows[config.B - 1]![(j + 1) % config.S]!]);
  }

  for (const point of vertices) {
    shapeify(point, config);
  }
  if (config.split) {
    splitLongest(vertices, triangles, config.split);
  }

  const cosY = Math.cos(ROT_Y);
  const sinY = Math.sin(ROT_Y);
  const cosX = Math.cos(ROT_X);
  const sinX = Math.sin(ROT_X);
  const world: TomatoVec3[] = vertices.map((point) => {
    const x1 = point[0] * cosY + point[2] * sinY;
    const z1 = -point[0] * sinY + point[2] * cosY;
    return [x1, point[1] * cosX - z1 * sinX, point[1] * sinX + z1 * cosX];
  });

  const faces: TomatoFace[] = triangles.map((tri) => {
    const a = world[tri[0]]!;
    const b = world[tri[1]]!;
    const c = world[tri[2]]!;
    const ux = b[0] - a[0];
    const uy = b[1] - a[1];
    const uz = b[2] - a[2];
    const vx = c[0] - a[0];
    const vy = c[1] - a[1];
    const vz = c[2] - a[2];
    let nx = uy * vz - uz * vy;
    let ny = uz * vx - ux * vz;
    let nz = ux * vy - uy * vx;
    const gx = (a[0] + b[0] + c[0]) / 3;
    const gy = (a[1] + b[1] + c[1]) / 3;
    const gz = (a[2] + b[2] + c[2]) / 3;
    if (nx * gx + ny * gy + nz * gz < 0) {
      nx = -nx;
      ny = -ny;
      nz = -nz;
    }
    const length = Math.hypot(nx, ny, nz) || 1;
    const lambda = (nx * LIGHT[0] + ny * LIGHT[1] + nz * LIGHT[2]) / length;
    return {
      tri,
      depth: (a[2] + b[2] + c[2]) / 3,
      shade: rampIndex(lambda),
    };
  });
  faces.sort((left, right) => left.depth - right.depth);

  return {
    vertices,
    world,
    faces,
    n: vertices.length,
    px: new Float64Array(vertices.length),
    py: new Float64Array(vertices.length),
    dx: new Float64Array(vertices.length),
    dy: new Float64Array(vertices.length),
    vx: new Float64Array(vertices.length),
    vy: new Float64Array(vertices.length),
  };
}

/** Project all vertices into screen space with the current spring values. */
export function projectTomatoMesh(mesh: TomatoMesh, projection: TomatoProjection): void {
  const radius = projection.bodyR * projection.scale * projection.zoom;
  const cosRot = Math.cos(projection.rot);
  const sinRot = Math.sin(projection.rot);
  const shX = projection.shX * 0.16;
  const shY = projection.shY * 0.16;

  for (let i = 0; i < mesh.n; i += 1) {
    const point = mesh.world[i]!;
    const u0 = point[0] * radius;
    const v0 = -point[1] * radius;
    const u = u0 * projection.sqX + v0 * shX;
    const v = v0 * projection.sqY + u0 * shY;
    mesh.px[i] = projection.ox + u * cosRot - v * sinRot + mesh.dx[i]!;
    mesh.py[i] = projection.oy + u * sinRot + v * cosRot + mesh.dy[i]!;
  }
}

/** Critically-ish damped spring used by the interaction. */
export class TomatoSpring {
  public value: number;
  public target: number;
  public velocity = 0;
  private readonly k: number;
  private readonly damping: number;

  public constructor(value: number, k: number, damping: number) {
    this.value = value;
    this.target = value;
    this.k = k;
    this.damping = damping;
  }

  public step(dt: number): void {
    const acceleration = -this.k * (this.value - this.target) - this.damping * this.velocity;
    this.velocity += acceleration * dt;
    this.value += this.velocity * dt;
  }
}
