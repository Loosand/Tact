"use client";

import {
  forwardRef,
  useCallback,
  useEffect,
  useImperativeHandle,
  useRef,
  useState,
} from "react";
import type { BundledPackId, Locale } from "@/lib/content";
import { soundEngine } from "@/lib/soundEngine";

export const WASM_PANEL_WIDTH = 332;
export const WASM_PANEL_HEIGHT = 514;
const MAX_DPR = 2;

export interface TactWebState {
  enabled: boolean;
  pack_id: BundledPackId;
  volume: number;
  spatial_panning: boolean;
  release_volume: number;
  show_heatmap: boolean;
  keystroke_count: number;
  wpm: number;
  last_code: string;
  last_pan: number;
  dark_mode: boolean;
}

export interface TactWasmHandle {
  keyDown(code: string, isRepeat: boolean): void;
  keyUp(code: string): void;
  resetPressed(): void;
  isReady(): boolean;
}

type WebAudioEvent =
  | {
      kind: "key";
      code: string;
      action: "down" | "up";
      pack_id: BundledPackId;
      gain: number;
      pan: number;
      is_repeat: boolean;
    }
  | {
      kind: "cadence";
      pack_id: BundledPackId;
      volume: number;
      spatial_panning: boolean;
    };

interface TactWasmInstance {
  render_if_dirty(): boolean;
  rgba_ptr(): number;
  rgba_len(): number;
  pixel_width(): number;
  pixel_height(): number;
  next_wake_ms(): number;
  pointer_move(x: number, y: number): void;
  pointer_leave(): void;
  pointer_down(x: number, y: number): void;
  pointer_up(x: number, y: number): void;
  wheel(dx: number, dy: number): void;
  physical_key_down(code: string, is_repeat: boolean): void;
  physical_key_up(code: string): void;
  reset_pressed(): void;
  set_locale(locale: string): void;
  set_system_dark(dark: boolean): void;
  cursor_css(): string;
  take_audio_events_json(): string;
  take_open_url(): string | undefined;
  state_json(): string;
  free(): void;
}

interface TactWasmInitOutput {
  memory: WebAssembly.Memory;
}

interface TactWasmModule {
  default(
    module_or_path?: { module_or_path: string | Response | Promise<Response> },
  ): Promise<TactWasmInitOutput>;
  register_font(role: string, bytes: Uint8Array): void;
  TactWasm: new (
    width: number,
    height: number,
    scale: number,
    dark: boolean,
    locale: string,
  ) => TactWasmInstance;
}

interface LoadedTactWasm {
  mod: TactWasmModule;
  memory: WebAssembly.Memory;
}

const FONT_ASSETS: Array<[role: string, url: string]> = [
  ["ui", "/wasm/fonts/Inter-Regular.ttf"],
  ["ui-bold", "/wasm/fonts/Inter-Bold.ttf"],
  ["cjk", "/wasm/fonts/NotoSansSC-Tact.ttf"],
];

let wasmBootPromise: Promise<LoadedTactWasm> | null = null;

async function loadTactWasm(): Promise<LoadedTactWasm> {
  if (wasmBootPromise) return wasmBootPromise;
  wasmBootPromise = (async () => {
    const dynamicImport = new Function("u", "return import(u)") as (
      url: string,
    ) => Promise<TactWasmModule>;
    const wasmResponsePromise = fetch("/wasm/tact_web_bg.wasm");
    const modPromise = dynamicImport("/wasm/tact_web.js").then(async (mod) => {
      const exports = await mod.default({ module_or_path: wasmResponsePromise });
      return { mod, memory: exports.memory };
    });
    const [{ mod, memory }, fontBuffers] = await Promise.all([
      modPromise,
      Promise.all(
        FONT_ASSETS.map(async ([role, url]) => {
          const res = await fetch(url);
          if (!res.ok) {
            throw new Error(`Failed to fetch font ${url} (${res.status})`);
          }
          return [role, new Uint8Array(await res.arrayBuffer())] as const;
        }),
      ),
    ]);
    for (const [role, bytes] of fontBuffers) {
      mod.register_font(role, bytes);
    }
    return { mod, memory };
  })();
  return wasmBootPromise;
}

interface TactWasmPanelProps {
  locale: Locale;
  onStateChange: (state: TactWebState) => void;
}

export const TactWasmPanel = forwardRef<TactWasmHandle, TactWasmPanelProps>(
  function TactWasmPanel({ locale, onStateChange }, ref) {
    const canvasRef = useRef<HTMLCanvasElement>(null);
    const ctxRef = useRef<CanvasRenderingContext2D | null>(null);
    const appRef = useRef<TactWasmInstance | null>(null);
    const memoryRef = useRef<WebAssembly.Memory | null>(null);
    const rafRef = useRef<number>(0);
    const timerRef = useRef<number>(0);
    const lastStateJsonRef = useRef<string>("");
    const lastPackRef = useRef<string>("");

    const [status, setStatus] = useState<"loading" | "ready" | "error">("loading");
    const [errorMsg, setErrorMsg] = useState<string>("");
    const [panelDark, setPanelDark] = useState<boolean>(true);

    const isZh = locale === "zh-CN";

    const flushSideEffects = useCallback(
      (app: TactWasmInstance) => {
        if (canvasRef.current) {
          canvasRef.current.style.cursor = app.cursor_css();
        }

        const openUrl = app.take_open_url();
        if (openUrl && typeof window !== "undefined") {
          window.open(openUrl, "_blank", "noopener,noreferrer");
        }

        const audioJson = app.take_audio_events_json();
        if (audioJson && audioJson !== "[]") {
          try {
            const events = JSON.parse(audioJson) as WebAudioEvent[];
            for (const ev of events) {
              if (ev.kind === "cadence") {
                void soundEngine.playCadence(ev.pack_id, ev.volume, ev.spatial_panning);
              } else {
                void soundEngine.playKey(ev.code, ev.action, {
                  packId: ev.pack_id,
                  volume: ev.gain,
                  releaseVolume: 1.0,
                  spatialPanning: true,
                  isRepeat: ev.is_repeat,
                  gainOverride: ev.gain,
                  panOverride: ev.pan,
                });
              }
            }
          } catch {
            // Ignore malformed JSON edge case.
          }
        }

        const nextJson = app.state_json();
        if (nextJson && nextJson !== lastStateJsonRef.current) {
          lastStateJsonRef.current = nextJson;
          try {
            const parsed = JSON.parse(nextJson) as TactWebState;
            setPanelDark(parsed.dark_mode);
            if (parsed.pack_id && parsed.pack_id !== lastPackRef.current) {
              lastPackRef.current = parsed.pack_id;
              void soundEngine.preload(parsed.pack_id);
            }
            onStateChange(parsed);
          } catch {
            // Ignore malformed JSON edge case.
          }
        }
      },
      [onStateChange],
    );

    const paintFrame = useCallback(
      (app: TactWasmInstance, force = false) => {
        const canvas = canvasRef.current;
        const memory = memoryRef.current;
        if (!canvas || !memory) return;

        const changed = app.render_if_dirty();
        if (!changed && !force) {
          flushSideEffects(app);
          return;
        }

        const pw = app.pixel_width();
        const ph = app.pixel_height();
        const ptr = app.rgba_ptr();
        const len = app.rgba_len();

        if (pw > 0 && ph > 0 && ptr !== 0 && len === pw * ph * 4) {
          if (canvas.width !== pw || canvas.height !== ph) {
            canvas.width = pw;
            canvas.height = ph;
            ctxRef.current = canvas.getContext("2d", { alpha: false });
          }
          const ctx =
            ctxRef.current ?? (ctxRef.current = canvas.getContext("2d", { alpha: false }));
          if (ctx) {
            const view = new Uint8ClampedArray(memory.buffer as ArrayBuffer, ptr, len);
            ctx.putImageData(new ImageData(view, pw, ph), 0, 0);
          }
        }
        flushSideEffects(app);
      },
      [flushSideEffects],
    );

    const cancelScheduled = useCallback(() => {
      if (rafRef.current) {
        window.cancelAnimationFrame(rafRef.current);
        rafRef.current = 0;
      }
      if (timerRef.current) {
        window.clearTimeout(timerRef.current);
        timerRef.current = 0;
      }
    }, []);

    const stepAndSchedule = useCallback(() => {
      rafRef.current = 0;
      if (timerRef.current) {
        window.clearTimeout(timerRef.current);
        timerRef.current = 0;
      }
      const app = appRef.current;
      if (!app) return;

      paintFrame(app);
      const wakeMs = app.next_wake_ms();
      if (wakeMs === 0) {
        rafRef.current = window.requestAnimationFrame(stepAndSchedule);
      } else if (wakeMs > 0) {
        timerRef.current = window.setTimeout(() => {
          timerRef.current = 0;
          if (!rafRef.current) {
            rafRef.current = window.requestAnimationFrame(stepAndSchedule);
          }
        }, Math.min(wakeMs, 1000));
      }
    }, [paintFrame]);

    const scheduleFrame = useCallback(() => {
      const app = appRef.current;
      if (!app) return;
      flushSideEffects(app);
      if (!rafRef.current) {
        if (timerRef.current) {
          window.clearTimeout(timerRef.current);
          timerRef.current = 0;
        }
        rafRef.current = window.requestAnimationFrame(stepAndSchedule);
      }
    }, [flushSideEffects, stepAndSchedule]);

    useImperativeHandle(
      ref,
      () => ({
        keyDown(code: string, isRepeat: boolean) {
          const app = appRef.current;
          if (!app) return;
          app.physical_key_down(code, isRepeat);
          scheduleFrame();
        },
        keyUp(code: string) {
          const app = appRef.current;
          if (!app) return;
          app.physical_key_up(code);
          scheduleFrame();
        },
        resetPressed() {
          const app = appRef.current;
          if (!app) return;
          app.reset_pressed();
          scheduleFrame();
        },
        isReady() {
          return appRef.current !== null;
        },
      }),
      [scheduleFrame],
    );

    useEffect(() => {
      let cancelled = false;
      let instance: TactWasmInstance | null = null;

      (async () => {
        try {
          const { mod, memory } = await loadTactWasm();
          if (cancelled) return;
          const dpr = Math.min(Math.max(window.devicePixelRatio || 1, 1), MAX_DPR);
          memoryRef.current = memory;
          instance = new mod.TactWasm(WASM_PANEL_WIDTH, WASM_PANEL_HEIGHT, dpr, true, locale);
          if (cancelled) {
            instance.free();
            return;
          }
          appRef.current = instance;
          setStatus("ready");
          paintFrame(instance, true);
          const wakeMs = instance.next_wake_ms();
          if (wakeMs === 0) {
            rafRef.current = window.requestAnimationFrame(stepAndSchedule);
          }
        } catch (err) {
          if (cancelled) return;
          setStatus("error");
          setErrorMsg(err instanceof Error ? err.message : String(err));
        }
      })();

      return () => {
        cancelled = true;
        cancelScheduled();
        if (appRef.current) {
          appRef.current.free();
          appRef.current = null;
        } else if (instance) {
          instance.free();
        }
      };
      // Initialize WASM canvas once; locale changes sync dynamically below.
      // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [cancelScheduled, paintFrame, stepAndSchedule]);

    useEffect(() => {
      const app = appRef.current;
      if (!app) return;
      app.set_locale(locale);
      scheduleFrame();
    }, [locale, scheduleFrame]);

    useEffect(() => {
      const canvas = canvasRef.current;
      if (!canvas) return;
      const onWheel = (e: WheelEvent) => {
        const app = appRef.current;
        if (!app) return;
        e.preventDefault();
        app.wheel(e.deltaX, e.deltaY);
        scheduleFrame();
      };
      canvas.addEventListener("wheel", onWheel, { passive: false });
      return () => canvas.removeEventListener("wheel", onWheel);
    }, [scheduleFrame]);

    const toLogicalCoords = (clientX: number, clientY: number): [number, number] => {
      const rect = canvasRef.current?.getBoundingClientRect();
      if (!rect || rect.width <= 0 || rect.height <= 0) return [0, 0];
      return [
        ((clientX - rect.left) / rect.width) * WASM_PANEL_WIDTH,
        ((clientY - rect.top) / rect.height) * WASM_PANEL_HEIGHT,
      ];
    };

    return (
      <div className="flex flex-col items-center">
        <div
          className={`relative overflow-hidden rounded-[14px] border transition-colors ${
            panelDark
              ? "border-white/[0.11] bg-[#141518]"
              : "border-black/[0.12] bg-[#F5F5F7]"
          } shadow-[0_24px_60px_-20px_rgba(0,0,0,0.85)]`}
          style={{ width: WASM_PANEL_WIDTH, height: WASM_PANEL_HEIGHT }}
        >
          <canvas
            ref={canvasRef}
            width={WASM_PANEL_WIDTH}
            height={WASM_PANEL_HEIGHT}
            style={{ width: WASM_PANEL_WIDTH, height: WASM_PANEL_HEIGHT, touchAction: "none" }}
            className="block select-none"
            onPointerMove={(e) => {
              const app = appRef.current;
              if (!app) return;
              const [x, y] = toLogicalCoords(e.clientX, e.clientY);
              app.pointer_move(x, y);
              scheduleFrame();
            }}
            onPointerLeave={() => {
              const app = appRef.current;
              if (!app) return;
              app.pointer_leave();
              scheduleFrame();
            }}
            onPointerDown={(e) => {
              if (e.button !== 0) return;
              const app = appRef.current;
              if (!app) return;
              e.currentTarget.setPointerCapture(e.pointerId);
              const [x, y] = toLogicalCoords(e.clientX, e.clientY);
              app.pointer_down(x, y);
              scheduleFrame();
            }}
            onPointerUp={(e) => {
              const app = appRef.current;
              if (!app) return;
              if (e.currentTarget.hasPointerCapture(e.pointerId)) {
                e.currentTarget.releasePointerCapture(e.pointerId);
              }
              const [x, y] = toLogicalCoords(e.clientX, e.clientY);
              app.pointer_up(x, y);
              scheduleFrame();
            }}
          />

          {status === "loading" && (
            <div className="absolute inset-0 flex flex-col items-center justify-center gap-2 bg-[#111317] text-[12px] text-[#9CA3AF]">
              <span className="font-mono text-[11px] uppercase tracking-[0.08em] text-[#F59E0B]">
                WebAssembly
              </span>
              <span>{isZh ? "正在加载真实 Tact 面板..." : "Loading compiled Tact UI..."}</span>
            </div>
          )}

          {status === "error" && (
            <div className="absolute inset-0 flex flex-col items-center justify-center gap-2 bg-[#111317] px-6 text-center text-[12px] text-[#F87171]">
              <span>{isZh ? "WASM 面板初始化失败" : "Failed to initialize Tact WASM"}</span>
              <span className="font-mono text-[11px] text-[#9CA3AF]">{errorMsg}</span>
            </div>
          )}
        </div>

        <div className="mt-2.5 flex items-center gap-1.5 text-[11px] text-[#6B7280]">
          <span className="h-1.5 w-1.5 rounded-full bg-[#34D399]" />
          <span className="font-mono">
            {isZh
              ? "Rust · cpui 实机界面实时编译运行"
              : "Live Rust + cpui binary compiled to WebAssembly"}
          </span>
        </div>
      </div>
    );
  },
);
