"use client";

import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  TactWasmPanel,
  type TactWasmHandle,
  type TactWebState,
} from "@/components/TactWasmPanel";
import type { BundledPackId, Locale, SiteContent } from "@/lib/content";
import { panningForCode, soundEngine } from "@/lib/soundEngine";

interface KeyDef {
  code: string;
  label: string;
  span: number; // 1u = 4 grid units; every row sums to 64
  role?: "alpha" | "mod" | "accent";
  isSpace?: boolean;
  homing?: boolean;
}

const KEYBOARD_ROWS: KeyDef[][] = [
  [
    { code: "Escape", label: "ESC", span: 4, role: "accent" },
    { code: "Digit1", label: "1", span: 4, role: "alpha" },
    { code: "Digit2", label: "2", span: 4, role: "alpha" },
    { code: "Digit3", label: "3", span: 4, role: "alpha" },
    { code: "Digit4", label: "4", span: 4, role: "alpha" },
    { code: "Digit5", label: "5", span: 4, role: "alpha" },
    { code: "Digit6", label: "6", span: 4, role: "alpha" },
    { code: "Digit7", label: "7", span: 4, role: "alpha" },
    { code: "Digit8", label: "8", span: 4, role: "alpha" },
    { code: "Digit9", label: "9", span: 4, role: "alpha" },
    { code: "Digit0", label: "0", span: 4, role: "alpha" },
    { code: "Minus", label: "-", span: 4, role: "alpha" },
    { code: "Equal", label: "=", span: 4, role: "alpha" },
    { code: "Backspace", label: "⌫", span: 8, role: "mod" },
    { code: "Delete", label: "Del", span: 4, role: "mod" },
  ],
  [
    { code: "Tab", label: "Tab", span: 6, role: "mod" },
    { code: "KeyQ", label: "Q", span: 4, role: "alpha" },
    { code: "KeyW", label: "W", span: 4, role: "alpha" },
    { code: "KeyE", label: "E", span: 4, role: "alpha" },
    { code: "KeyR", label: "R", span: 4, role: "alpha" },
    { code: "KeyT", label: "T", span: 4, role: "alpha" },
    { code: "KeyY", label: "Y", span: 4, role: "alpha" },
    { code: "KeyU", label: "U", span: 4, role: "alpha" },
    { code: "KeyI", label: "I", span: 4, role: "alpha" },
    { code: "KeyO", label: "O", span: 4, role: "alpha" },
    { code: "KeyP", label: "P", span: 4, role: "alpha" },
    { code: "BracketLeft", label: "[", span: 4, role: "alpha" },
    { code: "BracketRight", label: "]", span: 4, role: "alpha" },
    { code: "Backslash", label: "\\", span: 6, role: "mod" },
    { code: "PageUp", label: "PgUp", span: 4, role: "mod" },
  ],
  [
    { code: "CapsLock", label: "Caps", span: 7, role: "mod" },
    { code: "KeyA", label: "A", span: 4, role: "alpha" },
    { code: "KeyS", label: "S", span: 4, role: "alpha" },
    { code: "KeyD", label: "D", span: 4, role: "alpha" },
    { code: "KeyF", label: "F", span: 4, role: "alpha", homing: true },
    { code: "KeyG", label: "G", span: 4, role: "alpha" },
    { code: "KeyH", label: "H", span: 4, role: "alpha" },
    { code: "KeyJ", label: "J", span: 4, role: "alpha", homing: true },
    { code: "KeyK", label: "K", span: 4, role: "alpha" },
    { code: "KeyL", label: "L", span: 4, role: "alpha" },
    { code: "Semicolon", label: ";", span: 4, role: "alpha" },
    { code: "Quote", label: "'", span: 4, role: "alpha" },
    { code: "Enter", label: "↵", span: 9, role: "accent" },
    { code: "PageDown", label: "PgDn", span: 4, role: "mod" },
  ],
  [
    { code: "ShiftLeft", label: "Shift", span: 9, role: "mod" },
    { code: "KeyZ", label: "Z", span: 4, role: "alpha" },
    { code: "KeyX", label: "X", span: 4, role: "alpha" },
    { code: "KeyC", label: "C", span: 4, role: "alpha" },
    { code: "KeyV", label: "V", span: 4, role: "alpha" },
    { code: "KeyB", label: "B", span: 4, role: "alpha" },
    { code: "KeyN", label: "N", span: 4, role: "alpha" },
    { code: "KeyM", label: "M", span: 4, role: "alpha" },
    { code: "Comma", label: ",", span: 4, role: "alpha" },
    { code: "Period", label: ".", span: 4, role: "alpha" },
    { code: "Slash", label: "/", span: 4, role: "alpha" },
    { code: "ShiftRight", label: "Shift", span: 7, role: "mod" },
    { code: "ArrowUp", label: "↑", span: 4, role: "mod" },
    { code: "End", label: "End", span: 4, role: "mod" },
  ],
  [
    { code: "ControlLeft", label: "⌃", span: 5, role: "mod" },
    { code: "AltLeft", label: "⌥", span: 5, role: "mod" },
    { code: "MetaLeft", label: "⌘", span: 5, role: "mod" },
    { code: "Space", label: "", span: 25, role: "alpha", isSpace: true },
    { code: "MetaRight", label: "⌘", span: 4, role: "mod" },
    { code: "Fn", label: "Fn", span: 4, role: "mod" },
    { code: "ControlRight", label: "⌃", span: 4, role: "mod" },
    { code: "ArrowLeft", label: "←", span: 4, role: "mod" },
    { code: "ArrowDown", label: "↓", span: 4, role: "mod" },
    { code: "ArrowRight", label: "→", span: 4, role: "mod" },
  ],
];

interface KeyStyle {
  top: string;
  skirt: string;
  text: string;
  dishHighlight: string;
}

interface KeycapSet {
  alpha: KeyStyle;
  mod: KeyStyle;
  accent: KeyStyle;
  heatRgb: string;
}

const KEYCAP_SETS: Record<BundledPackId, KeycapSet> = {
  "eg-oreo": {
    alpha: {
      top: "#ECEAE4",
      skirt: "#C7C3B9",
      text: "#1B1C20",
      dishHighlight: "rgba(255,255,255,0.65)",
    },
    mod: {
      top: "#2A2D34",
      skirt: "#1A1C21",
      text: "#CFD3DC",
      dishHighlight: "rgba(255,255,255,0.10)",
    },
    accent: {
      top: "#D85525",
      skirt: "#9C3A16",
      text: "#FFF9F6",
      dishHighlight: "rgba(255,255,255,0.28)",
    },
    heatRgb: "216, 85, 37",
  },
  "eg-crystal-purple": {
    alpha: {
      top: "#E6E5EB",
      skirt: "#C2C0CC",
      text: "#201F28",
      dishHighlight: "rgba(255,255,255,0.62)",
    },
    mod: {
      top: "#312E3C",
      skirt: "#1E1C26",
      text: "#D2CEE0",
      dishHighlight: "rgba(255,255,255,0.10)",
    },
    accent: {
      top: "#7A5FA4",
      skirt: "#533E73",
      text: "#FAF8FF",
      dishHighlight: "rgba(255,255,255,0.24)",
    },
    heatRgb: "122, 95, 164",
  },
  "topre-purple-hybrid-pbt": {
    alpha: {
      top: "#D9D5CA",
      skirt: "#B4AFA2",
      text: "#24231F",
      dishHighlight: "rgba(255,255,255,0.50)",
    },
    mod: {
      top: "#868278",
      skirt: "#605D55",
      text: "#F5F3EE",
      dishHighlight: "rgba(255,255,255,0.18)",
    },
    accent: {
      top: "#3E434F",
      skirt: "#272A33",
      text: "#F2F4F8",
      dishHighlight: "rgba(255,255,255,0.14)",
    },
    heatRgb: "168, 128, 72",
  },
  "cherrymx-brown-pbt": {
    alpha: {
      top: "#373940",
      skirt: "#23252A",
      text: "#E5E7EB",
      dishHighlight: "rgba(255,255,255,0.11)",
    },
    mod: {
      top: "#23252A",
      skirt: "#15161A",
      text: "#9CA3AF",
      dishHighlight: "rgba(255,255,255,0.08)",
    },
    accent: {
      top: "#B85D3B",
      skirt: "#823F25",
      text: "#FFF8F5",
      dishHighlight: "rgba(255,255,255,0.24)",
    },
    heatRgb: "184, 93, 59",
  },
  "cherrymx-blue-pbt": {
    alpha: {
      top: "#DFE4EA",
      skirt: "#B8C0CB",
      text: "#1B232E",
      dishHighlight: "rgba(255,255,255,0.60)",
    },
    mod: {
      top: "#283344",
      skirt: "#19212D",
      text: "#CFD7E3",
      dishHighlight: "rgba(255,255,255,0.11)",
    },
    accent: {
      top: "#3A6B9F",
      skirt: "#25496F",
      text: "#F4F8FC",
      dishHighlight: "rgba(255,255,255,0.25)",
    },
    heatRgb: "58, 107, 159",
  },
};

const DEMO_SEQUENCE: { code: string; delayAfterMs: number; holdMs?: number }[] = [
  { code: "ShiftLeft", delayAfterMs: 45, holdMs: 140 },
  { code: "KeyT", delayAfterMs: 85 },
  { code: "KeyA", delayAfterMs: 75 },
  { code: "KeyC", delayAfterMs: 85 },
  { code: "KeyT", delayAfterMs: 100 },
  { code: "Space", delayAfterMs: 120 },
  { code: "KeyF", delayAfterMs: 80 },
  { code: "KeyE", delayAfterMs: 75 },
  { code: "KeyE", delayAfterMs: 70 },
  { code: "KeyL", delayAfterMs: 80 },
  { code: "KeyS", delayAfterMs: 95 },
  { code: "Space", delayAfterMs: 115 },
  { code: "KeyL", delayAfterMs: 75 },
  { code: "KeyI", delayAfterMs: 70 },
  { code: "KeyG", delayAfterMs: 80 },
  { code: "KeyH", delayAfterMs: 70 },
  { code: "KeyT", delayAfterMs: 85 },
  { code: "Period", delayAfterMs: 140 },
  { code: "Enter", delayAfterMs: 280 },
];

interface HeroPlaygroundProps {
  locale: Locale;
  content: SiteContent["playground"];
}

export function HeroPlayground({ locale, content }: HeroPlaygroundProps) {
  const wasmRef = useRef<TactWasmHandle>(null);

  const [wasmState, setWasmState] = useState<TactWebState>({
    enabled: true,
    pack_id: "eg-oreo",
    volume: 0.75,
    spatial_panning: true,
    release_volume: 0.75,
    show_heatmap: true,
    keystroke_count: 0,
    wpm: 0,
    last_code: "Space",
    last_pan: 0,
    dark_mode: true,
  });

  const [activeKeys, setActiveKeys] = useState<Set<string>>(new Set());
  const [heatmap, setHeatmap] = useState<Record<string, number>>({});
  const [fallbackCount, setFallbackCount] = useState(0);
  const [fallbackLastCode, setFallbackLastCode] = useState("Space");
  const [fallbackPan, setFallbackPan] = useState(0);
  const [isDemoPlaying, setIsDemoPlaying] = useState(false);

  const demoTimers = useRef<number[]>([]);
  const prevCountRef = useRef<number>(0);

  const handleWasmStateChange = useCallback((next: TactWebState) => {
    if (prevCountRef.current > 0 && next.keystroke_count === 0) {
      setHeatmap({});
    }
    prevCountRef.current = next.keystroke_count;
    setWasmState(next);
  }, []);

  const packId = KEYCAP_SETS[wasmState.pack_id] ? wasmState.pack_id : "eg-oreo";
  const keycapSet = KEYCAP_SETS[packId];
  const activePack = useMemo(
    () => content.packs.find((p) => p.id === packId) ?? content.packs[0],
    [content.packs, packId],
  );

  useEffect(() => {
    void soundEngine.preload(packId);
  }, [packId]);

  const recordKeyPress = useCallback(
    (code: string, isRepeat = false) => {
      setActiveKeys((prev) => {
        const next = new Set(prev);
        next.add(code);
        return next;
      });
      if (!isRepeat) {
        setHeatmap((prev) => ({ ...prev, [code]: (prev[code] ?? 0) + 1 }));
      }

      if (wasmRef.current?.isReady()) {
        wasmRef.current.keyDown(code, isRepeat);
        return;
      }

      const pan = wasmState.spatial_panning ? panningForCode(code) : 0;
      setFallbackLastCode(code);
      setFallbackPan(pan);
      if (!isRepeat) {
        setFallbackCount((c) => c + 1);
      }
      if (wasmState.enabled) {
        void soundEngine.playKey(code, "down", {
          packId,
          volume: wasmState.volume,
          releaseVolume: wasmState.release_volume,
          spatialPanning: wasmState.spatial_panning,
          isRepeat,
        });
      }
    },
    [packId, wasmState.enabled, wasmState.release_volume, wasmState.spatial_panning, wasmState.volume],
  );

  const recordKeyRelease = useCallback(
    (code: string) => {
      setActiveKeys((prev) => {
        if (!prev.has(code)) return prev;
        const next = new Set(prev);
        next.delete(code);
        return next;
      });

      if (wasmRef.current?.isReady()) {
        wasmRef.current.keyUp(code);
        return;
      }

      if (wasmState.enabled && wasmState.release_volume > 0.01) {
        void soundEngine.playKey(code, "up", {
          packId,
          volume: wasmState.volume,
          releaseVolume: wasmState.release_volume,
          spatialPanning: wasmState.spatial_panning,
        });
      }
    },
    [packId, wasmState.enabled, wasmState.release_volume, wasmState.spatial_panning, wasmState.volume],
  );

  // Global keyboard listener when page focused (skips inputs/textareas & browser modifiers)
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.metaKey || e.ctrlKey || e.altKey) return;
      const target = e.target as HTMLElement | null;
      if (
        target &&
        (target.tagName === "INPUT" ||
          target.tagName === "TEXTAREA" ||
          target.isContentEditable)
      ) {
        return;
      }
      if (e.code === "Space") {
        const activeEl = document.activeElement as HTMLElement | null;
        if (!activeEl || activeEl === document.body) {
          e.preventDefault();
        }
      }
      recordKeyPress(e.code, e.repeat);
    };

    const onKeyUp = (e: KeyboardEvent) => {
      recordKeyRelease(e.code);
    };

    const onBlur = () => {
      setActiveKeys(new Set());
      wasmRef.current?.resetPressed();
    };

    window.addEventListener("keydown", onKeyDown);
    window.addEventListener("keyup", onKeyUp);
    window.addEventListener("blur", onBlur);
    return () => {
      window.removeEventListener("keydown", onKeyDown);
      window.removeEventListener("keyup", onKeyUp);
      window.removeEventListener("blur", onBlur);
    };
  }, [recordKeyPress, recordKeyRelease]);

  const stopDemo = useCallback(() => {
    for (const id of demoTimers.current) {
      window.clearTimeout(id);
    }
    demoTimers.current = [];
    setIsDemoPlaying(false);
    setActiveKeys(new Set());
    wasmRef.current?.resetPressed();
  }, []);

  const startDemo = useCallback(() => {
    if (isDemoPlaying) {
      stopDemo();
      return;
    }
    setIsDemoPlaying(true);
    let elapsed = 80;

    for (const step of DEMO_SEQUENCE) {
      const downTimer = window.setTimeout(() => {
        recordKeyPress(step.code, false);
      }, elapsed);
      const upTimer = window.setTimeout(() => {
        recordKeyRelease(step.code);
      }, elapsed + (step.holdMs ?? 68));
      demoTimers.current.push(downTimer, upTimer);
      elapsed += step.delayAfterMs;
    }

    const doneTimer = window.setTimeout(() => {
      setIsDemoPlaying(false);
    }, elapsed + 160);
    demoTimers.current.push(doneTimer);
  }, [isDemoPlaying, recordKeyPress, recordKeyRelease, stopDemo]);

  useEffect(() => {
    return () => {
      for (const id of demoTimers.current) {
        window.clearTimeout(id);
      }
    };
  }, []);

  const maxHeat = useMemo(() => {
    const vals = Object.values(heatmap);
    return vals.length ? Math.max(...vals, 1) : 1;
  }, [heatmap]);

  const displayedCount = wasmState.keystroke_count || fallbackCount;
  const displayedCode = wasmState.keystroke_count > 0 ? wasmState.last_code : fallbackLastCode;
  const displayedPan = wasmState.keystroke_count > 0 ? wasmState.last_pan : fallbackPan;

  return (
    <div id="playground" className="mx-auto max-w-[1120px]">
      {/* Quiet top status bar: keyboard hint + simulated macOS menu bar item */}
      <div className="mb-3 flex flex-wrap items-center justify-between gap-2 px-1">
        <span className="text-[12px] text-[#6B7280]">{content.typeHint}</span>

        <div className="inline-flex items-center gap-2 rounded-full border border-white/[0.08] bg-[#111317] px-3 py-1">
          <svg
            aria-hidden="true"
            viewBox="0 0 18 14"
            className="h-3.5 w-4 text-[#D1D5DB]"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.4"
            strokeLinecap="round"
          >
            <rect x="1.25" y="1.5" width="15.5" height="11" rx="2.5" />
            <line x1="4.5" y1="5" x2="6" y2="5" />
            <line x1="8.2" y1="5" x2="9.8" y2="5" />
            <line x1="12" y1="5" x2="13.5" y2="5" />
            <line x1="5.5" y1="9" x2="12.5" y2="9" />
          </svg>
          <span className="text-[12px] font-medium text-[#F5F6F8]">Tact</span>
          <span className="text-[11px] text-[#6B7280]">
            {wasmState.enabled ? content.menuOpenPanel : content.menuMuted}
          </span>
        </div>
      </div>

      {/* Main Split Desk Stage: Sculpted Matte 65% Keyboard + Live Compiled Rust/cpui Popover */}
      <div className="grid grid-cols-1 gap-5 lg:grid-cols-[1fr_332px] lg:items-start">
        {/* Left: Matte Industrial 65% Hardware Desk Stage */}
        <div className="flex min-h-[514px] flex-col justify-between rounded-[20px] border border-white/[0.08] bg-[#0E1014] p-4 shadow-[inset_0_1px_0_rgba(255,255,255,0.06)] sm:p-5">
          {/* Card header: active pack name · feel + monochrome Demo button */}
          <div className="mb-4 flex items-center justify-between gap-3">
            <div className="flex min-w-0 items-baseline gap-2">
              <span className="truncate text-[13px] font-medium text-[#E5E7EB]">
                {activePack.name}
              </span>
              <span className="text-[#4B5563]">·</span>
              <span className="truncate text-[12px] text-[#6B7280]">{activePack.feel}</span>
            </div>

            <button
              type="button"
              onClick={startDemo}
              className="inline-flex shrink-0 items-center gap-1.5 rounded-full border border-white/[0.1] bg-white/[0.04] px-3 py-1 text-[12px] font-medium text-[#E5E7EB] transition-colors hover:bg-white/[0.08]"
            >
              {isDemoPlaying ? (
                <svg
                  aria-hidden="true"
                  viewBox="0 0 12 12"
                  className="h-2.5 w-2.5 text-[#D1D5DB]"
                  fill="currentColor"
                >
                  <rect x="2.5" y="2.5" width="7" height="7" rx="1" />
                </svg>
              ) : (
                <svg
                  aria-hidden="true"
                  viewBox="0 0 12 12"
                  className="h-2.5 w-2.5 text-[#D1D5DB]"
                  fill="currentColor"
                >
                  <path d="M3 2.2v7.6L9.5 6 3 2.2z" />
                </svg>
              )}
              <span>{isDemoPlaying ? content.demoPlaying : content.demoButton}</span>
            </button>
          </div>

          {/* CNC Aluminum Case */}
          <div
            className="rounded-[16px] border border-white/[0.1] p-[9px] sm:p-[11px]"
            style={{
              background: "linear-gradient(180deg, #2A2D34 0%, #1B1D22 100%)",
              boxShadow:
                "0 22px 44px -18px rgba(0,0,0,0.9), inset 0 1px 0 rgba(255,255,255,0.14)",
            }}
          >
            {/* Recessed Switch Plate */}
            <div className="rounded-[10px] bg-[#0A0B0E] p-[5px] shadow-[inset_0_2px_6px_rgba(0,0,0,0.95)] sm:p-[6px]">
              <div className="flex flex-col gap-[4px]">
                {KEYBOARD_ROWS.map((row, rowIdx) => (
                  <div
                    key={rowIdx}
                    className="grid gap-[4px]"
                    style={{ gridTemplateColumns: "repeat(64, minmax(0, 1fr))" }}
                  >
                    {row.map((keyDef) => {
                      const isPressed = activeKeys.has(keyDef.code);
                      const heatCount = heatmap[keyDef.code] ?? 0;
                      const heatRatio = wasmState.show_heatmap
                        ? Math.min(1, heatCount / Math.max(2, maxHeat))
                        : 0;

                      const role = keyDef.role ?? "alpha";
                      const keyStyle = keycapSet[role];

                      return (
                        <button
                          key={keyDef.code}
                          type="button"
                          onPointerDown={(e) => {
                            e.preventDefault();
                            recordKeyPress(keyDef.code, false);
                          }}
                          onPointerUp={() => recordKeyRelease(keyDef.code)}
                          onPointerLeave={() => {
                            if (activeKeys.has(keyDef.code)) {
                              recordKeyRelease(keyDef.code);
                            }
                          }}
                          aria-label={keyDef.code}
                          style={{
                            gridColumn: `span ${keyDef.span} / span ${keyDef.span}`,
                            backgroundColor: keyStyle.skirt,
                            padding: isPressed
                              ? "1.5px 2px 1.5px 2px"
                              : "1.5px 2px 3.5px 2px",
                            transform: isPressed ? "translateY(2px)" : "translateY(0px)",
                            boxShadow: isPressed
                              ? "0 0 0 rgba(0,0,0,0.55)"
                              : "0 2px 0 rgba(0,0,0,0.55)",
                          }}
                          className="relative h-[38px] select-none rounded-[6px] transition-[transform,padding,box-shadow] duration-75 focus:outline-none sm:h-[42px]"
                        >
                          {/* Sculpted Matte PBT Top Dish */}
                          <span
                            className="relative flex h-full w-full flex-col items-start justify-between overflow-hidden rounded-[4.5px] px-[5px] py-[3.5px] sm:px-[6px] sm:py-[4px]"
                            style={{
                              backgroundColor: keyStyle.top,
                              color: keyStyle.text,
                              boxShadow: `inset 0 1px 0 ${keyStyle.dishHighlight}, inset 0 -1px 2px rgba(0,0,0,0.12)`,
                              filter: isPressed ? "brightness(0.92)" : "none",
                            }}
                          >
                            {/* Flat Matte Heatmap Overlay */}
                            {heatRatio > 0 && (
                              <span
                                aria-hidden="true"
                                className="pointer-events-none absolute inset-0"
                                style={{
                                  backgroundColor: `rgba(${keycapSet.heatRgb}, ${
                                    0.08 + heatRatio * 0.24
                                  })`,
                                }}
                              />
                            )}

                            {/* Top-left Legend */}
                            {!keyDef.isSpace && (
                              <span
                                className={`relative z-10 leading-none font-medium tracking-[-0.01em] ${
                                  keyDef.label.length > 2
                                    ? "text-[8px] sm:text-[9px]"
                                    : "text-[9.5px] sm:text-[10.5px]"
                                }`}
                              >
                                {keyDef.label}
                              </span>
                            )}

                            {/* Subtle Homing Scoop Bar on F and J */}
                            {keyDef.homing && (
                              <span
                                aria-hidden="true"
                                className="relative z-10 mx-auto h-[1.5px] w-2.5 rounded-full opacity-45"
                                style={{ backgroundColor: keyStyle.text }}
                              />
                            )}
                          </span>
                        </button>
                      );
                    })}
                  </div>
                ))}
              </div>
            </div>
          </div>

          {/* Quiet Monochrome Telemetry Strip */}
          <div className="mt-4 flex flex-wrap items-center justify-between gap-3 text-[12px]">
            <div className="flex items-center gap-4 font-num">
              <div className="flex items-center gap-1.5">
                <span className="text-[#6B7280]">{content.keysLabel}</span>
                <span className="font-mono font-medium text-[#E5E7EB]">
                  {displayedCount}
                </span>
              </div>
              <div className="flex items-center gap-1.5">
                <span className="text-[#6B7280]">{content.wpmLabel}</span>
                <span className="font-mono font-medium text-[#E5E7EB]">{wasmState.wpm}</span>
              </div>
              <div className="hidden items-center gap-1.5 sm:flex">
                <span className="text-[#6B7280]">Key</span>
                <span className="rounded bg-white/[0.05] px-1.5 py-0.5 font-mono text-[11px] font-medium text-[#D1D5DB]">
                  {displayedCode}
                </span>
              </div>
            </div>

            {/* Minimal Stereo Panning Indicator (-0.25 .. +0.25) */}
            <div className="flex items-center gap-2 text-[11px] text-[#6B7280]">
              <span className="font-mono">L</span>
              <div className="relative h-1.5 w-24 overflow-hidden rounded-full bg-white/[0.08]">
                <div className="absolute inset-y-0 left-1/2 w-[1px] bg-white/15" />
                <div
                  className="absolute top-0 h-1.5 w-2.5 -translate-x-1/2 rounded-full bg-[#E5E7EB] transition-[left] duration-100"
                  style={{
                    left: `${50 + (wasmState.spatial_panning ? displayedPan * 140 : 0)}%`,
                  }}
                />
              </div>
              <span className="font-mono">R</span>
            </div>
          </div>
        </div>

        {/* Right: Real Compiled Tact cpui App Running in WebAssembly */}
        <TactWasmPanel
          ref={wasmRef}
          locale={locale}
          onStateChange={handleWasmStateChange}
        />
      </div>
    </div>
  );
}
