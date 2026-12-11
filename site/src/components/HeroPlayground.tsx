"use client";

import {
  FlameIcon,
  HeadphonesIcon,
  KeyboardIcon,
  PlayIcon,
  SparklesIcon,
  Volume2Icon,
  VolumeXIcon,
  WavesIcon,
} from "lucide-react";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import type { BundledPackId, SiteContent } from "@/lib/content";
import { panningForCode, soundEngine } from "@/lib/soundEngine";

interface KeyDef {
  code: string;
  label: string;
  span: number; // grid span out of 64 (1u = 4)
  accent?: boolean;
  homing?: boolean;
}

const KEYBOARD_ROWS: KeyDef[][] = [
  [
    { code: "Escape", label: "ESC", span: 4, accent: true },
    { code: "Digit1", label: "1", span: 4 },
    { code: "Digit2", label: "2", span: 4 },
    { code: "Digit3", label: "3", span: 4 },
    { code: "Digit4", label: "4", span: 4 },
    { code: "Digit5", label: "5", span: 4 },
    { code: "Digit6", label: "6", span: 4 },
    { code: "Digit7", label: "7", span: 4 },
    { code: "Digit8", label: "8", span: 4 },
    { code: "Digit9", label: "9", span: 4 },
    { code: "Digit0", label: "0", span: 4 },
    { code: "Minus", label: "-", span: 4 },
    { code: "Equal", label: "=", span: 4 },
    { code: "Backspace", label: "⌫", span: 8, accent: true },
    { code: "Delete", label: "DEL", span: 4, accent: true },
  ],
  [
    { code: "Tab", label: "TAB", span: 6, accent: true },
    { code: "KeyQ", label: "Q", span: 4 },
    { code: "KeyW", label: "W", span: 4 },
    { code: "KeyE", label: "E", span: 4 },
    { code: "KeyR", label: "R", span: 4 },
    { code: "KeyT", label: "T", span: 4 },
    { code: "KeyY", label: "Y", span: 4 },
    { code: "KeyU", label: "U", span: 4 },
    { code: "KeyI", label: "I", span: 4 },
    { code: "KeyO", label: "O", span: 4 },
    { code: "KeyP", label: "P", span: 4 },
    { code: "BracketLeft", label: "[", span: 4 },
    { code: "BracketRight", label: "]", span: 4 },
    { code: "Backslash", label: "\\", span: 6 },
    { code: "PageUp", label: "PG↑", span: 4, accent: true },
  ],
  [
    { code: "CapsLock", label: "CAPS", span: 7, accent: true },
    { code: "KeyA", label: "A", span: 4 },
    { code: "KeyS", label: "S", span: 4 },
    { code: "KeyD", label: "D", span: 4 },
    { code: "KeyF", label: "F", span: 4, homing: true },
    { code: "KeyG", label: "G", span: 4 },
    { code: "KeyH", label: "H", span: 4 },
    { code: "KeyJ", label: "J", span: 4, homing: true },
    { code: "KeyK", label: "K", span: 4 },
    { code: "KeyL", label: "L", span: 4 },
    { code: "Semicolon", label: ";", span: 4 },
    { code: "Quote", label: "'", span: 4 },
    { code: "Enter", label: "RETURN", span: 9, accent: true },
    { code: "PageDown", label: "PG↓", span: 4, accent: true },
  ],
  [
    { code: "ShiftLeft", label: "SHIFT", span: 9, accent: true },
    { code: "KeyZ", label: "Z", span: 4 },
    { code: "KeyX", label: "X", span: 4 },
    { code: "KeyC", label: "C", span: 4 },
    { code: "KeyV", label: "V", span: 4 },
    { code: "KeyB", label: "B", span: 4 },
    { code: "KeyN", label: "N", span: 4 },
    { code: "KeyM", label: "M", span: 4 },
    { code: "Comma", label: ",", span: 4 },
    { code: "Period", label: ".", span: 4 },
    { code: "Slash", label: "/", span: 4 },
    { code: "ShiftRight", label: "SHIFT", span: 7, accent: true },
    { code: "ArrowUp", label: "↑", span: 4, accent: true },
    { code: "End", label: "END", span: 4, accent: true },
  ],
  [
    { code: "ControlLeft", label: "⌃", span: 5, accent: true },
    { code: "AltLeft", label: "⌥", span: 5, accent: true },
    { code: "MetaLeft", label: "⌘", span: 5, accent: true },
    { code: "Space", label: "", span: 25, homing: true },
    { code: "MetaRight", label: "⌘", span: 4, accent: true },
    { code: "AltRight", label: "⌥", span: 4, accent: true },
    { code: "Home", label: "HOME", span: 4, accent: true },
    { code: "ArrowLeft", label: "←", span: 4, accent: true },
    { code: "ArrowDown", label: "↓", span: 4, accent: true },
    { code: "ArrowRight", label: "→", span: 4, accent: true },
  ],
];

const DEMO_SEQUENCE: { code: string; delayAfterMs: number; holdMs: number }[] = [
  { code: "ShiftLeft", delayAfterMs: 35, holdMs: 140 },
  { code: "KeyT", delayAfterMs: 95, holdMs: 45 },
  { code: "KeyA", delayAfterMs: 80, holdMs: 45 },
  { code: "KeyC", delayAfterMs: 85, holdMs: 42 },
  { code: "KeyT", delayAfterMs: 90, holdMs: 44 },
  { code: "Space", delayAfterMs: 105, holdMs: 48 },
  { code: "KeyF", delayAfterMs: 85, holdMs: 42 },
  { code: "KeyE", delayAfterMs: 75, holdMs: 42 },
  { code: "KeyE", delayAfterMs: 80, holdMs: 40 },
  { code: "KeyL", delayAfterMs: 78, holdMs: 42 },
  { code: "KeyS", delayAfterMs: 95, holdMs: 42 },
  { code: "Space", delayAfterMs: 110, holdMs: 48 },
  { code: "KeyL", delayAfterMs: 80, holdMs: 42 },
  { code: "KeyI", delayAfterMs: 75, holdMs: 40 },
  { code: "KeyG", delayAfterMs: 82, holdMs: 42 },
  { code: "KeyH", delayAfterMs: 76, holdMs: 40 },
  { code: "KeyT", delayAfterMs: 105, holdMs: 44 },
  { code: "Period", delayAfterMs: 115, holdMs: 45 },
  { code: "Enter", delayAfterMs: 0, holdMs: 55 },
];

interface HeroPlaygroundProps {
  content: SiteContent["playground"];
}

export function HeroPlayground({ content }: HeroPlaygroundProps) {
  const [enabled, setEnabled] = useState(true);
  const [packId, setPackId] = useState<BundledPackId>("eg-oreo");
  const [volume, setVolume] = useState(0.75);
  const [spatialPanning, setSpatialPanning] = useState(true);
  const [keyUpEnabled, setKeyUpEnabled] = useState(true);
  const [showHeatmap, setShowHeatmap] = useState(true);
  const [popoverOpen, setPopoverOpen] = useState(true);
  const [demoRunning, setDemoRunning] = useState(false);

  const [pressedCodes, setPressedCodes] = useState<Set<string>>(() => new Set());
  const [keyCounts, setKeyCounts] = useState<Record<string, number>>({});
  const [totalKeys, setTotalKeys] = useState(0);
  const [wpm, setWpm] = useState(0);
  const [lastPan, setLastPan] = useState(0);
  const [lastKeyLabel, setLastKeyLabel] = useState<string>("—");

  const recentDownsRef = useRef<number[]>([]);
  const demoCancelRef = useRef<boolean>(false);

  const stateRef = useRef({
    enabled,
    packId,
    volume,
    spatialPanning,
    keyUpEnabled,
  });
  stateRef.current = { enabled, packId, volume, spatialPanning, keyUpEnabled };

  useEffect(() => {
    void soundEngine.preload(packId);
  }, [packId]);

  const maxCount = useMemo(() => {
    let m = 0;
    for (const v of Object.values(keyCounts)) {
      if (v > m) m = v;
    }
    return m;
  }, [keyCounts]);

  const triggerStroke = useCallback(
    (code: string, action: "down" | "up", isRepeat = false) => {
      const normalized = code === "Backquote" ? "Escape" : code === "ControlRight" ? "ControlLeft" : code;

      setPressedCodes((prev) => {
        const next = new Set(prev);
        if (action === "down") next.add(normalized);
        else next.delete(normalized);
        return next;
      });

      if (action === "down") {
        setLastPan(panningForCode(normalized));
        setLastKeyLabel(normalized.replace(/^Key/, "").replace(/^Digit/, ""));
        if (!isRepeat) {
          setTotalKeys((n) => n + 1);
          setKeyCounts((prev) => ({ ...prev, [normalized]: (prev[normalized] ?? 0) + 1 }));
        }
        const now = performance.now();
        recentDownsRef.current.push(now);
        recentDownsRef.current = recentDownsRef.current.filter((t) => now - t <= 10_000);
        setWpm(Math.round((recentDownsRef.current.length * 6) / 5));
      }

      const cur = stateRef.current;
      if (!cur.enabled) return;

      void soundEngine.playKey(normalized, action, {
        packId: cur.packId,
        volume: cur.volume,
        releaseVolume: cur.keyUpEnabled ? 0.75 : 0.0,
        spatialPanning: cur.spatialPanning,
        isRepeat,
      });
    },
    [],
  );

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.metaKey || e.ctrlKey || e.altKey) return;
      const target = e.target as HTMLElement | null;
      if (target && ["INPUT", "TEXTAREA", "SELECT"].includes(target.tagName)) return;
      triggerStroke(e.code, "down", e.repeat);
    };
    const onKeyUp = (e: KeyboardEvent) => {
      if (e.metaKey || e.ctrlKey || e.altKey) return;
      triggerStroke(e.code, "up", false);
    };
    const onBlur = () => {
      setPressedCodes(new Set());
    };
    window.addEventListener("keydown", onKeyDown);
    window.addEventListener("keyup", onKeyUp);
    window.addEventListener("blur", onBlur);
    return () => {
      window.removeEventListener("keydown", onKeyDown);
      window.removeEventListener("keyup", onKeyUp);
      window.removeEventListener("blur", onBlur);
    };
  }, [triggerStroke]);

  useEffect(() => {
    const timer = window.setInterval(() => {
      const now = performance.now();
      const filtered = recentDownsRef.current.filter((t) => now - t <= 10_000);
      if (filtered.length !== recentDownsRef.current.length) {
        recentDownsRef.current = filtered;
        setWpm(Math.round((filtered.length * 6) / 5));
      }
    }, 1000);
    return () => window.clearInterval(timer);
  }, []);

  useEffect(() => {
    return () => {
      demoCancelRef.current = true;
    };
  }, []);

  const runDemoTyping = async () => {
    if (demoRunning) {
      demoCancelRef.current = true;
      setDemoRunning(false);
      return;
    }
    demoCancelRef.current = false;
    setDemoRunning(true);
    for (const step of DEMO_SEQUENCE) {
      if (demoCancelRef.current) break;
      triggerStroke(step.code, "down", false);
      window.setTimeout(() => {
        triggerStroke(step.code, "up", false);
      }, step.holdMs);
      if (step.delayAfterMs > 0) {
        await new Promise((r) => setTimeout(r, step.delayAfterMs));
      }
    }
    setDemoRunning(false);
  };

  const selectPack = (id: BundledPackId) => {
    setPackId(id);
    if (enabled) {
      void soundEngine.playKey("KeyK", "down", {
        packId: id,
        volume,
        releaseVolume: keyUpEnabled ? 0.75 : 0.0,
        spatialPanning,
      });
    }
  };

  const panPct = Math.round(((lastPan / 0.25 + 1) / 2) * 100);

  return (
    <div id="playground" className="relative mx-auto max-w-[1160px]">
      {/* Warm Raycast-style radial hardware spotlight behind the stage */}
      <div
        aria-hidden="true"
        className="pointer-events-none absolute -top-24 left-1/2 h-[380px] w-[760px] -translate-x-1/2 rounded-full bg-[radial-gradient(ellipse_at_center,rgba(245,158,11,0.16)_0%,rgba(217,119,6,0.06)_42%,transparent_72%)] blur-2xl"
      />

      {/* Simulated macOS Desktop Window Frame */}
      <div className="relative overflow-hidden rounded-[22px] border border-white/[0.11] bg-[#0D0F14]/95 shadow-[0_32px_90px_rgba(0,0,0,0.65)] ring-1 ring-inset ring-white/[0.04]">
        {/* Simulated macOS Menu Bar */}
        <div className="flex h-9 items-center justify-between border-b border-white/[0.07] bg-black/50 px-4 text-[12px] text-[#D1D5DB] backdrop-blur-md">
          <div className="flex items-center gap-4">
            <div className="flex items-center gap-1.5">
              <span className="size-2.5 rounded-full bg-[#FF5F57]" />
              <span className="size-2.5 rounded-full bg-[#FEBC2E]" />
              <span className="size-2.5 rounded-full bg-[#28C840]" />
            </div>
            <span className="font-semibold text-white">Tact</span>
            <span className="hidden text-[#9CA3AF] sm:inline">Sounds</span>
            <span className="hidden text-[#9CA3AF] sm:inline">Library</span>
          </div>

          <div className="flex items-center gap-3">
            <button
              type="button"
              onClick={() => setPopoverOpen((v) => !v)}
              title={content.menuOpenPanel}
              className={`inline-flex h-6 cursor-pointer items-center gap-1.5 rounded-md px-2 text-[11.5px] font-medium transition-colors ${
                popoverOpen
                  ? "bg-white/[0.14] text-white"
                  : "text-[#D1D5DB] hover:bg-white/[0.08]"
              }`}
            >
              <KeyboardIcon
                className={`size-3.5 transition-colors ${
                  pressedCodes.size > 0 && enabled
                    ? "text-[#F59E0B]"
                    : enabled
                      ? "text-white"
                      : "text-[#6B7280]"
                }`}
              />
              {!enabled && <span className="text-[10.5px] text-[#9CA3AF]">{content.menuMuted}</span>}
            </button>
            <span className="font-num hidden font-mono text-[11px] text-[#9CA3AF] sm:inline">
              00:12 AM
            </span>
          </div>
        </div>

        {/* Main Playground Body */}
        <div className="grid grid-cols-1 gap-5 p-4 sm:p-6 lg:grid-cols-[1fr_310px] lg:items-stretch">
          {/* Left: Interactive 65% Vector Mechanical Keyboard */}
          <div className="flex flex-col justify-between rounded-[16px] border border-white/[0.08] bg-[#111319] p-4 sm:p-5">
            <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
              <div className="flex items-center gap-2 text-[12px] text-[#9CA3AF]">
                <span
                  className={`size-2 rounded-full ${
                    enabled ? "bg-[#10B981] shadow-[0_0_8px_#10B981]" : "bg-[#6B7280]"
                  }`}
                />
                <span>{content.typeHint}</span>
              </div>

              <button
                type="button"
                onClick={runDemoTyping}
                className="inline-flex h-7 cursor-pointer items-center gap-1.5 rounded-full border border-amber-500/35 bg-amber-500/15 px-3 text-[12px] font-medium text-amber-300 transition-colors hover:bg-amber-500/25"
              >
                <SparklesIcon className="size-3.5" />
                <span>{demoRunning ? content.demoPlaying : content.demoButton}</span>
              </button>
            </div>

            {/* 5-row 65% ANSI Keyboard (64-column exact integer grid) */}
            <div className="rounded-[12px] border border-white/[0.07] bg-[#090B0F] p-2.5 shadow-inner sm:p-3">
              <div className="flex flex-col gap-1.5 select-none">
                {KEYBOARD_ROWS.map((row, rIdx) => (
                  <div
                    key={rIdx}
                    className="grid gap-1 sm:gap-1.5"
                    style={{ gridTemplateColumns: "repeat(64, minmax(0, 1fr))" }}
                  >
                    {row.map((cap) => {
                      const isPressed = pressedCodes.has(cap.code);
                      const count = keyCounts[cap.code] ?? 0;
                      const heat = showHeatmap && maxCount > 0 ? Math.sqrt(count / maxCount) : 0;

                      return (
                        <button
                          key={cap.code}
                          type="button"
                          onPointerDown={(e) => {
                            e.preventDefault();
                            triggerStroke(cap.code, "down", false);
                          }}
                          onPointerUp={() => triggerStroke(cap.code, "up", false)}
                          onPointerLeave={() => {
                            if (pressedCodes.has(cap.code)) {
                              triggerStroke(cap.code, "up", false);
                            }
                          }}
                          style={{
                            gridColumn: `span ${cap.span} / span ${cap.span}`,
                            backgroundColor: isPressed
                              ? "rgba(245, 158, 11, 0.34)"
                              : heat > 0.04
                                ? `rgba(245, 158, 11, ${(heat * 0.16).toFixed(3)})`
                                : cap.accent
                                  ? "#171A21"
                                  : "#1D2029",
                          }}
                          className={`relative flex h-9 cursor-pointer flex-col items-center justify-center rounded-[5px] border font-mono text-[9px] font-medium transition-all duration-75 sm:h-11 sm:text-[10px] ${
                            isPressed
                              ? "translate-y-[2px] border-amber-400/80 text-amber-200 shadow-[0_0_12px_rgba(245,158,11,0.3)]"
                              : "border-white/[0.08] text-[#9CA3AF] shadow-[0_2px_0_0_rgba(0,0,0,0.65)] hover:border-white/[0.18] hover:text-white"
                          }`}
                        >
                          <span className="leading-none">{cap.label}</span>
                          {cap.homing && (
                            <span
                              className={`mt-1 h-[1.5px] rounded-full ${
                                cap.code === "Space" ? "w-10" : "w-3"
                              } ${isPressed ? "bg-amber-300" : "bg-white/25"}`}
                            />
                          )}
                        </button>
                      );
                    })}
                  </div>
                ))}
              </div>
            </div>

            {/* Bottom Live Telemetry Bar */}
            <div className="mt-3.5 flex flex-wrap items-center justify-between gap-3 border-t border-white/[0.06] pt-3 text-[11.5px] text-[#9CA3AF]">
              <div className="font-num flex items-center gap-4 font-mono">
                <span>
                  {content.keysLabel}: <strong className="text-[#F5F6F8]">{totalKeys}</strong>
                </span>
                <span>
                  {content.wpmLabel}: <strong className="text-[#F5F6F8]">{wpm}</strong>
                </span>
                <span className="hidden sm:inline">
                  Key: <strong className="text-amber-400">{lastKeyLabel}</strong>
                </span>
              </div>

              {/* Stereo Pan Visualizer */}
              <div className="flex items-center gap-2 font-mono text-[10.5px]">
                <span className="text-[#6B7280]">L</span>
                <div className="relative h-1.5 w-24 overflow-hidden rounded-full bg-white/[0.08]">
                  <div
                    className="absolute top-0 h-full w-3 -translate-x-1/2 rounded-full bg-[#F59E0B] transition-all duration-100"
                    style={{ left: `${spatialPanning ? panPct : 50}%` }}
                  />
                </div>
                <span className="text-[#6B7280]">R</span>
              </div>
            </div>
          </div>

          {/* Right: Interactive Floating Tact Popover */}
          <div
            className={`flex flex-col justify-between rounded-[16px] border border-white/[0.12] bg-[#14171E] p-4 shadow-[0_20px_50px_rgba(0,0,0,0.45)] transition-opacity duration-200 ${
              popoverOpen ? "opacity-100" : "pointer-events-none opacity-35"
            }`}
          >
            <div>
              {/* Header + Master Toggle */}
              <div className="flex items-center justify-between pb-3">
                <div className="flex items-center gap-2">
                  <KeyboardIcon className="size-4 text-[#F59E0B]" />
                  <span className="text-[14px] font-semibold text-white">Tact</span>
                  <span
                    className={`rounded-full px-2 py-0.5 text-[10.5px] font-medium ${
                      enabled
                        ? "bg-emerald-500/15 text-emerald-300"
                        : "bg-white/[0.08] text-[#9CA3AF]"
                    }`}
                  >
                    {enabled ? "Active" : content.menuMuted}
                  </span>
                </div>

                <button
                  type="button"
                  role="switch"
                  aria-checked={enabled}
                  onClick={() => setEnabled((v) => !v)}
                  className={`relative h-5 w-9 cursor-pointer rounded-full transition-colors ${
                    enabled ? "bg-[#F59E0B]" : "bg-white/[0.15]"
                  }`}
                >
                  <span
                    className={`absolute top-0.5 left-0.5 size-4 rounded-full bg-white transition-transform ${
                      enabled ? "translate-x-4" : "translate-x-0"
                    }`}
                  />
                </button>
              </div>

              {/* Volume Control */}
              <div className="mb-3 flex items-center gap-2.5 rounded-xl border border-white/[0.07] bg-white/[0.03] px-3 py-2">
                <button
                  type="button"
                  onClick={() => setEnabled((v) => !v)}
                  className="cursor-pointer text-[#9CA3AF] hover:text-white"
                  title={content.volumeLabel}
                >
                  {enabled && volume > 0.02 ? (
                    <Volume2Icon className="size-4 text-amber-400" />
                  ) : (
                    <VolumeXIcon className="size-4" />
                  )}
                </button>
                <input
                  type="range"
                  min={0}
                  max={100}
                  value={Math.round(volume * 100)}
                  onChange={(e) => setVolume(Number(e.target.value) / 100)}
                  className="h-1.5 w-full cursor-pointer accent-[#F59E0B]"
                />
                <span className="font-num w-9 text-right font-mono text-[11px] text-[#9CA3AF]">
                  {Math.round(volume * 100)}%
                </span>
              </div>

              {/* Sound Pack Selector */}
              <div className="mb-1.5 text-[11px] font-medium tracking-wide text-[#9CA3AF]">
                {content.packsHeading}
              </div>
              <div className="space-y-1.5">
                {content.packs.map((pack) => {
                  const active = pack.id === packId;
                  return (
                    <div
                      key={pack.id}
                      onClick={() => selectPack(pack.id)}
                      className={`flex cursor-pointer items-center justify-between rounded-xl border px-3 py-2 transition-colors ${
                        active
                          ? "border-amber-500/70 bg-amber-500/10"
                          : "border-white/[0.07] bg-white/[0.02] hover:border-white/[0.14] hover:bg-white/[0.05]"
                      }`}
                    >
                      <div className="min-w-0">
                        <div className="truncate text-[12.5px] font-medium text-[#F5F6F8]">
                          {pack.name}
                        </div>
                        <div className="text-[11px] text-[#9CA3AF]">{pack.feel}</div>
                      </div>
                      <button
                        type="button"
                        onClick={(e) => {
                          e.stopPropagation();
                          setPackId(pack.id);
                          void soundEngine.playCadence(pack.id, Math.max(0.35, volume), spatialPanning);
                        }}
                        aria-label={`Preview ${pack.name}`}
                        className="ml-2 inline-flex size-7 shrink-0 cursor-pointer items-center justify-center rounded-lg text-[#9CA3AF] transition-colors hover:bg-white/[0.1] hover:text-amber-300"
                      >
                        <PlayIcon className="size-3.5 fill-current" />
                      </button>
                    </div>
                  );
                })}
              </div>
            </div>

            {/* Bottom Acoustic & Visual Quick Chips */}
            <div className="mt-3 grid grid-cols-3 gap-1.5 border-t border-white/[0.07] pt-3">
              <button
                type="button"
                onClick={() => setSpatialPanning((v) => !v)}
                className={`inline-flex cursor-pointer items-center justify-center gap-1 rounded-lg border py-1.5 text-[11px] font-medium transition-colors ${
                  spatialPanning
                    ? "border-amber-500/50 bg-amber-500/15 text-amber-300"
                    : "border-white/[0.08] bg-white/[0.02] text-[#9CA3AF]"
                }`}
              >
                <HeadphonesIcon className="size-3" />
                <span>{content.stereoLabel}</span>
              </button>
              <button
                type="button"
                onClick={() => setKeyUpEnabled((v) => !v)}
                className={`inline-flex cursor-pointer items-center justify-center gap-1 rounded-lg border py-1.5 text-[11px] font-medium transition-colors ${
                  keyUpEnabled
                    ? "border-amber-500/50 bg-amber-500/15 text-amber-300"
                    : "border-white/[0.08] bg-white/[0.02] text-[#9CA3AF]"
                }`}
              >
                <WavesIcon className="size-3" />
                <span>{content.keyUpLabel}</span>
              </button>
              <button
                type="button"
                onClick={() => setShowHeatmap((v) => !v)}
                className={`inline-flex cursor-pointer items-center justify-center gap-1 rounded-lg border py-1.5 text-[11px] font-medium transition-colors ${
                  showHeatmap
                    ? "border-amber-500/50 bg-amber-500/15 text-amber-300"
                    : "border-white/[0.08] bg-white/[0.02] text-[#9CA3AF]"
                }`}
              >
                <FlameIcon className="size-3" />
                <span>{content.heatmapLabel}</span>
              </button>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
