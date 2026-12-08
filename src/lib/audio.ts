/**
 * Web Audio engine.
 *
 * Everything is synthesised at runtime - there are no audio assets to ship or
 * download, which keeps the installer tiny. Two independent graphs:
 *
 * - a bell-like chime for segment completion;
 * - looping noise generators (white / pink / brown) for ambient plugins.
 *
 * The context is created lazily and suspended when nothing is audible, so the
 * app does not keep an audio device busy while it is idle.
 */
import { clamp } from '@/lib/format';
import type { NoiseKind } from '@/types/contract';

/** The ambient providers plus the silent state. */
type AmbientNoise = NoiseKind | 'off';

export type ChimeKind = 'focusDone' | 'breakDone' | 'sessionDone';

const NOISE_SECONDS = 6;
const SUSPEND_DELAY_MS = 4000;

function whiteNoise(length: number): Float32Array {
  const samples = new Float32Array(length);
  for (let index = 0; index < length; index += 1) {
    samples[index] = Math.random() * 2 - 1;
  }
  return samples;
}

function pinkNoise(length: number): Float32Array {
  const samples = new Float32Array(length);
  let b0 = 0;
  let b1 = 0;
  let b2 = 0;
  let b3 = 0;
  let b4 = 0;
  let b5 = 0;
  let b6 = 0;
  for (let index = 0; index < length; index += 1) {
    const white = Math.random() * 2 - 1;
    b0 = 0.99886 * b0 + white * 0.0555179;
    b1 = 0.99332 * b1 + white * 0.0750759;
    b2 = 0.969 * b2 + white * 0.153852;
    b3 = 0.8665 * b3 + white * 0.3104856;
    b4 = 0.55 * b4 + white * 0.5329522;
    b5 = -0.7616 * b5 - white * 0.016898;
    samples[index] = (b0 + b1 + b2 + b3 + b4 + b5 + b6 + white * 0.5362) * 0.11;
    b6 = white * 0.115926;
  }
  return samples;
}

function brownNoise(length: number): Float32Array {
  const samples = new Float32Array(length);
  let last = 0;
  for (let index = 0; index < length; index += 1) {
    const white = Math.random() * 2 - 1;
    last = (last + 0.02 * white) / 1.02;
    samples[index] = last * 3.5;
  }
  return samples;
}

class AudioEngine {
  private context: AudioContext | null = null;
  private master: GainNode | null = null;
  private ambientBus: GainNode | null = null;
  private ambientSource: AudioBufferSourceNode | null = null;
  private noiseBuffers = new Map<AmbientNoise, AudioBuffer>();
  private suspendTimer: ReturnType<typeof setTimeout> | null = null;

  private desiredKind: AmbientNoise = 'off';
  private desiredVolume = 0.4;
  /** Noise kind currently playing (differs from desiredKind before unlock). */
  private activeKind: AmbientNoise = 'off';
  private unlocked = false;

  /** Must be called from a user gesture before anything can be heard. */
  unlock(): void {
    this.unlocked = true;
    const context = this.ensureContext();
    if (!context) {
      return;
    }
    if (context.state === 'suspended') {
      void context.resume();
    }
    if (this.desiredKind !== 'off' && !this.ambientSource) {
      this.startAmbient(this.desiredKind);
    }
  }

  /** Suspend the graph so an idle app does not hold the audio device open. */
  private scheduleSuspend(): void {
    if (this.suspendTimer) {
      clearTimeout(this.suspendTimer);
    }
    this.suspendTimer = setTimeout(() => {
      this.suspendTimer = null;
      if (this.ambientSource || !this.context || this.context.state !== 'running') {
        return;
      }
      void this.context.suspend();
    }, SUSPEND_DELAY_MS);
  }

  private cancelSuspend(): void {
    if (this.suspendTimer) {
      clearTimeout(this.suspendTimer);
      this.suspendTimer = null;
    }
  }

  private ensureContext(): AudioContext | null {
    if (this.context) {
      if (this.context.state === 'suspended') {
        void this.context.resume();
      }
      this.cancelSuspend();
      return this.context;
    }
    try {
      const Ctor =
        window.AudioContext ??
        (window as unknown as { webkitAudioContext?: typeof AudioContext }).webkitAudioContext;
      if (!Ctor) {
        return null;
      }
      const context = new Ctor();
      const master = context.createGain();
      master.gain.value = 1;
      master.connect(context.destination);
      this.context = context;
      this.master = master;
      return context;
    } catch (error) {
      console.warn('[audio] AudioContext unavailable', error);
      return null;
    }
  }

  /** A bell-ish note: a sine fundamental plus a quieter octave partial. */
  private bell(frequency: number, startAt: number, duration: number, level: number): void {
    const context = this.context;
    const master = this.master;
    if (!context || !master) {
      return;
    }

    const fundamental = context.createOscillator();
    fundamental.type = 'sine';
    fundamental.frequency.value = frequency;

    const partial = context.createOscillator();
    partial.type = 'sine';
    partial.frequency.value = frequency * 2.01;

    const envelope = context.createGain();
    envelope.gain.setValueAtTime(0.0001, startAt);
    envelope.gain.exponentialRampToValueAtTime(level, startAt + 0.012);
    envelope.gain.exponentialRampToValueAtTime(0.0001, startAt + duration);

    const partialGain = context.createGain();
    partialGain.gain.value = 0.28;

    fundamental.connect(envelope);
    partial.connect(partialGain);
    partialGain.connect(envelope);
    envelope.connect(master);

    fundamental.start(startAt);
    fundamental.stop(startAt + duration + 0.05);
    partial.start(startAt);
    partial.stop(startAt + duration + 0.05);
  }

  playChime(kind: ChimeKind): void {
    const context = this.ensureContext();
    if (!context) {
      return;
    }
    this.unlocked = true;
    const now = context.currentTime + 0.02;

    const patterns: Record<ChimeKind, Array<[number, number, number]>> = {
      // [frequency, offset, duration]
      focusDone: [
        [659.25, 0, 1.4],
        [987.77, 0.16, 1.5],
        [1318.51, 0.32, 1.2],
      ],
      breakDone: [
        [783.99, 0, 1.1],
        [587.33, 0.16, 1.3],
      ],
      sessionDone: [
        [523.25, 0, 1.6],
        [659.25, 0.14, 1.6],
        [783.99, 0.28, 1.6],
        [1046.5, 0.42, 1.8],
      ],
    };

    for (const [frequency, offset, duration] of patterns[kind]) {
      this.bell(frequency, now + offset, duration, 0.16);
    }
    this.scheduleSuspend();
  }

  private noiseBuffer(kind: Exclude<AmbientNoise, 'off'>): AudioBuffer | null {
    const cached = this.noiseBuffers.get(kind);
    if (cached) {
      return cached;
    }
    const context = this.context;
    if (!context) {
      return null;
    }
    const length = Math.floor(context.sampleRate * NOISE_SECONDS);
    const buffer = context.createBuffer(1, length, context.sampleRate);
    const samples = buffer.getChannelData(0);
    if (kind === 'white') {
      samples.set(whiteNoise(length));
    } else if (kind === 'pink') {
      samples.set(pinkNoise(length));
    } else {
      samples.set(brownNoise(length));
    }
    this.noiseBuffers.set(kind, buffer);
    return buffer;
  }

  setAmbient(kind: AmbientNoise, volume: number): void {
    this.desiredKind = kind;
    this.desiredVolume = clamp(volume, 0, 1);

    if (!this.unlocked) {
      return;
    }

    if (kind === 'off') {
      this.stopAmbient();
      return;
    }

    const context = this.ensureContext();
    if (!context) {
      return;
    }
    // Switching the noise kind requires a fresh buffer source; only volume
    // changes can reuse the running source.
    if (!this.ambientSource || this.activeKind !== kind) {
      this.startAmbient(kind);
      return;
    }
    this.applyVolume();
  }

  private applyVolume(): void {
    const context = this.context;
    const bus = this.ambientBus;
    if (!context || !bus) {
      return;
    }
    const target = Math.pow(this.desiredVolume, 2) * 0.55;
    bus.gain.setTargetAtTime(target, context.currentTime, 0.12);
  }

  private startAmbient(kind: AmbientNoise): void {
    if (kind === 'off') {
      return;
    }
    const context = this.ensureContext();
    const master = this.master;
    if (!context || !master) {
      return;
    }

    const buffer = this.noiseBuffer(kind);
    if (!buffer) {
      return;
    }

    this.stopAmbientSource();

    const bus = context.createGain();
    bus.gain.value = 0;
    bus.connect(master);

    const source = context.createBufferSource();
    source.buffer = buffer;
    source.loop = true;
    source.connect(bus);
    source.start();

    this.ambientBus = bus;
    this.ambientSource = source;
    this.activeKind = kind;
    this.applyVolume();
  }

  private stopAmbientSource(): void {
    if (this.ambientSource) {
      try {
        this.ambientSource.stop();
      } catch {
        // Already stopped.
      }
      this.ambientSource.disconnect();
      this.ambientSource = null;
    }
    if (this.ambientBus) {
      this.ambientBus.disconnect();
      this.ambientBus = null;
    }
  }

  private stopAmbient(): void {
    this.stopAmbientSource();
    this.activeKind = 'off';
    this.scheduleSuspend();
  }

  /** Stop everything (used when the window is about to be hidden). */
  stopAll(): void {
    this.desiredKind = 'off';
    this.stopAmbient();
  }
}

export const audio = new AudioEngine();

/** Map a completed segment to the chime that should play. */
export function chimeForCompletion(
  completedKind: 'focus' | 'shortBreak' | 'longBreak',
  sessionComplete: boolean,
): ChimeKind {
  if (sessionComplete) {
    return 'sessionDone';
  }
  return completedKind === 'focus' ? 'focusDone' : 'breakDone';
}
