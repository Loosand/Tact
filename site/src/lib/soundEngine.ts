"use client";

import type { BundledPackId } from "./content";

interface MechvibesV2Config {
  audio_file?: string;
  definitions?: Record<string, { timing?: [number, number][] }>;
}

interface DecodedPack {
  buffer: AudioBuffer | null;
  definitions: Record<string, [number, number][]>;
  fallbackKeys: string[];
}

export interface PlayKeyOptions {
  packId: BundledPackId;
  volume: number;
  releaseVolume: number;
  spatialPanning: boolean;
  isRepeat?: boolean;
  gainOverride?: number;
  panOverride?: number;
  pitchJitterOverride?: number;
}

const LEFT_RIGHT_PAN: Record<string, number> = {
  Escape: -0.25,
  Digit1: -0.22,
  Digit2: -0.19,
  Digit3: -0.15,
  Digit4: -0.11,
  Digit5: -0.07,
  Digit6: -0.02,
  Digit7: 0.03,
  Digit8: 0.08,
  Digit9: 0.13,
  Digit0: 0.17,
  Minus: 0.21,
  Equal: 0.23,
  Backspace: 0.25,
  Delete: 0.25,
  Tab: -0.24,
  KeyQ: -0.21,
  KeyW: -0.17,
  KeyE: -0.13,
  KeyR: -0.09,
  KeyT: -0.04,
  KeyY: 0.02,
  KeyU: 0.07,
  KeyI: 0.12,
  KeyO: 0.16,
  KeyP: 0.20,
  BracketLeft: 0.22,
  BracketRight: 0.24,
  Backslash: 0.25,
  PageUp: 0.25,
  CapsLock: -0.24,
  KeyA: -0.20,
  KeyS: -0.16,
  KeyD: -0.12,
  KeyF: -0.07,
  KeyG: -0.03,
  KeyH: 0.02,
  KeyJ: 0.07,
  KeyK: 0.12,
  KeyL: 0.16,
  Semicolon: 0.20,
  Quote: 0.22,
  Enter: 0.24,
  PageDown: 0.25,
  ShiftLeft: -0.24,
  KeyZ: -0.19,
  KeyX: -0.15,
  KeyC: -0.10,
  KeyV: -0.05,
  KeyB: 0.0,
  KeyN: 0.05,
  KeyM: 0.10,
  Comma: 0.15,
  Period: 0.19,
  Slash: 0.22,
  ShiftRight: 0.24,
  ArrowUp: 0.24,
  End: 0.25,
  ControlLeft: -0.25,
  AltLeft: -0.20,
  MetaLeft: -0.15,
  Space: 0.0,
  MetaRight: 0.14,
  AltRight: 0.18,
  Home: 0.22,
  ArrowLeft: 0.23,
  ArrowDown: 0.24,
  ArrowRight: 0.25,
};

export function panningForCode(code: string): number {
  return LEFT_RIGHT_PAN[code] ?? 0.0;
}

class TactWebSoundEngine {
  private ctx: AudioContext | null = null;
  private cache = new Map<BundledPackId, DecodedPack>();
  private loading = new Map<BundledPackId, Promise<DecodedPack | null>>();
  private lastDownAt = 0;

  private ensureContext(): AudioContext | null {
    if (typeof window === "undefined") return null;
    if (!this.ctx) {
      const Ctor =
        window.AudioContext ||
        (window as unknown as { webkitAudioContext?: typeof AudioContext }).webkitAudioContext;
      if (!Ctor) return null;
      this.ctx = new Ctor();
    }
    if (this.ctx.state === "suspended") {
      void this.ctx.resume();
    }
    return this.ctx;
  }

  async preload(packId: BundledPackId): Promise<DecodedPack | null> {
    const existing = this.cache.get(packId);
    if (existing) return existing;

    const inflight = this.loading.get(packId);
    if (inflight) return inflight;

    const task = (async (): Promise<DecodedPack | null> => {
      try {
        const res = await fetch(`/packs/${packId}/config.json`);
        if (!res.ok) return null;
        const json = (await res.json()) as MechvibesV2Config;
        const defs: Record<string, [number, number][]> = {};
        if (json.definitions) {
          for (const [k, v] of Object.entries(json.definitions)) {
            if (Array.isArray(v.timing) && v.timing.length > 0) {
              defs[k] = v.timing;
            }
          }
        }
        const audioFile = json.audio_file || "sound.ogg";
        let decodedBuffer: AudioBuffer | null = null;
        const ctx = this.ensureContext();
        if (ctx) {
          const audioRes = await fetch(`/packs/${packId}/${audioFile}`);
          if (audioRes.ok) {
            const arr = await audioRes.arrayBuffer();
            try {
              decodedBuffer = await ctx.decodeAudioData(arr);
            } catch {
              decodedBuffer = null;
            }
          }
        }
        const pack: DecodedPack = {
          buffer: decodedBuffer,
          definitions: defs,
          fallbackKeys: Object.keys(defs),
        };
        this.cache.set(packId, pack);
        return pack;
      } catch {
        return null;
      } finally {
        this.loading.delete(packId);
      }
    })();

    this.loading.set(packId, task);
    return task;
  }

  async playKey(
    code: string,
    action: "down" | "up",
    opts: PlayKeyOptions,
  ): Promise<void> {
    if (opts.gainOverride === undefined) {
      if (opts.volume <= 0.005) return;
      if (action === "up" && opts.releaseVolume <= 0.01) return;
    } else if (opts.gainOverride <= 0.005) {
      return;
    }

    const ctx = this.ensureContext();
    if (!ctx) return;

    const ampJitter = 1.0 + (Math.random() * 2 - 1) * 0.08;
    let finalGain: number;
    if (opts.gainOverride !== undefined) {
      finalGain = Math.min(1.0, Math.max(0.01, opts.gainOverride * ampJitter));
    } else {
      let actionGain = 1.0;
      const nowMs = performance.now();
      if (action === "down") {
        const dt = nowMs - this.lastDownAt;
        if (this.lastDownAt > 0 && dt < 65) {
          const frac = Math.max(0, dt / 65);
          actionGain = 0.8 + 0.2 * frac;
        }
        this.lastDownAt = nowMs;
      } else {
        actionGain = opts.releaseVolume;
      }
      const repeatFactor = opts.isRepeat ? 0.56 : 1.0;
      finalGain = Math.min(1.0, Math.max(0.01, opts.volume * actionGain * ampJitter * repeatFactor));
    }

    const panVal =
      opts.panOverride !== undefined
        ? opts.panOverride
        : opts.spatialPanning
          ? panningForCode(code) * 0.85
          : 0;

    const pack = await this.preload(opts.packId);
    if (pack?.buffer && pack.fallbackKeys.length > 0) {
      const timings =
        pack.definitions[code] ??
        pack.definitions[pack.fallbackKeys[Math.floor(Math.random() * pack.fallbackKeys.length)]];
      const slice = action === "down" ? timings?.[0] : (timings?.[1] ?? timings?.[0]);
      if (slice && slice[1] > slice[0]) {
        const startSec = Math.max(0, slice[0] / 1000);
        const durSec = Math.min(0.28, Math.max(0.02, (slice[1] - slice[0]) / 1000));
        const source = ctx.createBufferSource();
        source.buffer = pack.buffer;
        source.playbackRate.value =
          opts.pitchJitterOverride ?? 1.0 + (Math.random() * 2 - 1) * 0.02;

        const gainNode = ctx.createGain();
        gainNode.gain.value = finalGain;

        if (typeof ctx.createStereoPanner === "function") {
          const panner = ctx.createStereoPanner();
          panner.pan.value = Math.max(-1, Math.min(1, panVal));
          source.connect(gainNode).connect(panner).connect(ctx.destination);
        } else {
          source.connect(gainNode).connect(ctx.destination);
        }

        source.start(0, startSec, durSec);
        return;
      }
    }

    // Fallback subtle procedural transient when Ogg Vorbis isn't decoded (e.g. restricted headless browser).
    this.playProceduralFallback(ctx, action, finalGain, panVal);
  }

  private playProceduralFallback(
    ctx: AudioContext,
    action: "down" | "up",
    gainValue: number,
    panVal: number,
  ): void {
    const osc = ctx.createOscillator();
    const gain = ctx.createGain();
    const now = ctx.currentTime;
    osc.type = "triangle";
    osc.frequency.setValueAtTime(action === "down" ? 210 : 340, now);
    osc.frequency.exponentialRampToValueAtTime(65, now + 0.032);
    gain.gain.setValueAtTime(gainValue * 0.45, now);
    gain.gain.exponentialRampToValueAtTime(0.001, now + 0.035);

    if (typeof ctx.createStereoPanner === "function") {
      const panner = ctx.createStereoPanner();
      panner.pan.value = panVal;
      osc.connect(gain).connect(panner).connect(ctx.destination);
    } else {
      osc.connect(gain).connect(ctx.destination);
    }
    osc.start(now);
    osc.stop(now + 0.04);
  }

  async playCadence(packId: BundledPackId, volume: number, spatialPanning: boolean): Promise<void> {
    const strokes: [string, number, number][] = [
      ["KeyT", 42, 88],
      ["KeyA", 38, 82],
      ["KeyC", 40, 86],
      ["KeyT", 39, 92],
      ["Space", 46, 118],
      ["Enter", 48, 0],
    ];
    for (const [code, holdMs, gapMs] of strokes) {
      void this.playKey(code, "down", {
        packId,
        volume,
        releaseVolume: 0.75,
        spatialPanning,
      });
      await new Promise((r) => setTimeout(r, holdMs));
      void this.playKey(code, "up", {
        packId,
        volume,
        releaseVolume: 0.75,
        spatialPanning,
      });
      if (gapMs > 0) {
        await new Promise((r) => setTimeout(r, gapMs));
      }
    }
  }
}

export const soundEngine = new TactWebSoundEngine();
