"use client";

import {
  CheckCircle2Icon,
  FolderArchiveIcon,
  HeadphonesIcon,
  KeyboardIcon,
  LockIcon,
  SlidersHorizontalIcon,
  SparklesIcon,
} from "lucide-react";
import { AnimatePresence, motion } from "motion/react";
import { type AnimationEvent, useCallback, useEffect, useRef, useState } from "react";
import type { SiteContent, WorkflowTabId } from "@/lib/content";

const AUTO_PLAY_MS = 5200;

interface WorkflowShowcaseProps {
  content: SiteContent["workflows"];
}

export function WorkflowShowcase({ content }: WorkflowShowcaseProps) {
  const sectionRef = useRef<HTMLElement | null>(null);
  const [activeId, setActiveId] = useState<WorkflowTabId>("menubar");
  const [cycleKey, setCycleKey] = useState(0);
  const [isHovered, setIsHovered] = useState(false);
  const [isInView, setIsInView] = useState(false);
  const [isVisible, setIsVisible] = useState(true);

  const activeIndex = Math.max(
    0,
    content.tabs.findIndex((t) => t.id === activeId),
  );
  const activeTab = content.tabs[activeIndex] ?? content.tabs[0];
  const nextTab = content.tabs[(activeIndex + 1) % content.tabs.length] ?? content.tabs[0];
  const isPaused = !isInView || !isVisible || isHovered;

  useEffect(() => {
    const node = sectionRef.current;
    if (!node || typeof IntersectionObserver === "undefined") {
      setIsInView(true);
      return;
    }
    const observer = new IntersectionObserver(
      (entries) => {
        if (entries[0]) setIsInView(entries[0].isIntersecting);
      },
      { threshold: 0.2 },
    );
    observer.observe(node);
    return () => observer.disconnect();
  }, []);

  useEffect(() => {
    const update = () => setIsVisible(!document.hidden);
    update();
    document.addEventListener("visibilitychange", update);
    return () => document.removeEventListener("visibilitychange", update);
  }, []);

  const handleSelectTab = (id: WorkflowTabId) => {
    setActiveId(id);
    setCycleKey((k) => k + 1);
  };

  const handleAdvance = useCallback(
    (e: AnimationEvent<HTMLSpanElement>) => {
      if (e.animationName !== "showcase-tab-sweep") return;
      setActiveId(nextTab.id);
    },
    [nextTab.id],
  );

  return (
    <section
      ref={sectionRef}
      id="workflow"
      className="mx-auto max-w-[1160px] border-t border-white/[0.06] px-5 py-20 sm:px-8 sm:py-24"
    >
      <div className="mb-8 flex flex-col items-center gap-4 text-center">
        <h2 className="text-[30px] font-semibold tracking-[-0.03em] text-[#F5F6F8] sm:text-[40px]">
          {content.title}
        </h2>
        <p className="max-w-[600px] text-[15px] leading-[1.6] text-[#9CA3AF]">
          {content.subtitle}
        </p>

        <div className="mt-2 flex flex-wrap items-center justify-center gap-1.5" role="tablist">
          {content.tabs.map((tab) => {
            const active = tab.id === activeTab.id;
            return (
              <button
                key={tab.id}
                type="button"
                role="tab"
                aria-selected={active}
                onClick={() => handleSelectTab(tab.id)}
                className={`relative inline-flex cursor-pointer items-center justify-center overflow-hidden rounded-full px-4 py-1.5 text-[13px] font-medium transition-colors select-none ${
                  active
                    ? "border border-amber-500/45 bg-white/[0.1] text-white shadow-[0_0_20px_rgba(245,158,11,0.12)]"
                    : "border border-white/[0.06] bg-white/[0.04] text-[#9CA3AF] hover:bg-white/[0.08] hover:text-white"
                }`}
              >
                <span className="relative z-10 whitespace-nowrap">{tab.label}</span>
                {active && (
                  <span
                    key={`${tab.id}-${cycleKey}`}
                    aria-hidden="true"
                    onAnimationEnd={handleAdvance}
                    style={{
                      animationName: "showcase-tab-sweep",
                      animationDuration: `${AUTO_PLAY_MS}ms`,
                      animationTimingFunction: "linear",
                      animationFillMode: "forwards",
                      animationPlayState: isPaused ? "paused" : "running",
                    }}
                    className="pointer-events-none absolute inset-x-0 bottom-0 h-[2.5px] bg-[#F59E0B]"
                  />
                )}
              </button>
            );
          })}
        </div>
      </div>

      <div
        className="rounded-[24px] border border-white/[0.08] bg-[#111319] p-5 sm:p-8"
        onMouseEnter={() => setIsHovered(true)}
        onMouseLeave={() => setIsHovered(false)}
      >
        <AnimatePresence mode="wait">
          <motion.div
            key={activeTab.id}
            initial={{ opacity: 0, y: 6 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: -6 }}
            transition={{ duration: 0.2 }}
            className="grid grid-cols-1 items-center gap-8 lg:grid-cols-[1fr_1.15fr]"
          >
            <div>
              <span className="inline-flex items-center gap-1.5 rounded-full border border-amber-500/30 bg-amber-500/10 px-2.5 py-0.5 font-mono text-[11px] font-medium text-amber-300">
                {activeTab.label}
              </span>
              <h3 className="mt-4 text-[24px] font-semibold tracking-[-0.025em] text-white sm:text-[28px]">
                {activeTab.headline}
              </h3>
              <p className="mt-3 text-[15px] leading-[1.65] text-[#9CA3AF]">{activeTab.caption}</p>
              <div className="mt-5 font-mono text-[12px] text-[#6B7280]">{activeTab.specs}</div>
            </div>

            <WorkflowVisual tabId={activeTab.id} />
          </motion.div>
        </AnimatePresence>
      </div>
    </section>
  );
}

function WorkflowVisual({ tabId }: { tabId: WorkflowTabId }) {
  if (tabId === "menubar") {
    return (
      <div className="rounded-2xl border border-white/[0.08] bg-[#090B0F] p-5">
        <div className="mb-4 flex items-center justify-between rounded-lg border border-white/[0.07] bg-white/[0.03] px-3 py-1.5 text-[11.5px] text-[#D1D5DB]">
          <span className="font-mono text-[#9CA3AF]">NSApplicationActivationPolicyAccessory</span>
          <span className="inline-flex items-center gap-1.5 rounded bg-amber-500/20 px-2 py-0.5 text-amber-300">
            <KeyboardIcon className="size-3.5" /> Tact
          </span>
        </div>
        <div className="mx-auto max-w-[300px] rounded-xl border border-white/[0.1] bg-[#151821] p-3.5 shadow-2xl">
          <div className="mb-3 flex items-center justify-between">
            <div className="flex items-center gap-2 text-[13px] font-semibold text-white">
              <KeyboardIcon className="size-4 text-amber-400" />
              <span>Tact</span>
              <span className="rounded-full bg-emerald-500/15 px-2 py-0.5 text-[10px] text-emerald-300">
                Active
              </span>
            </div>
            <div className="flex gap-1 rounded-full bg-white/[0.06] p-0.5 text-[10.5px]">
              <span className="rounded-full bg-amber-500 px-2 py-0.5 font-medium text-[#08090C]">
                Sounds
              </span>
              <span className="px-2 py-0.5 text-[#9CA3AF]">Library</span>
              <span className="px-2 py-0.5 text-[#9CA3AF]">Settings</span>
            </div>
          </div>
          <div className="space-y-1.5 text-[12px]">
            {["Everglide Oreo", "Topre Purple Hybrid PBT", "Cherry MX Blue PBT"].map((n, i) => (
              <div
                key={n}
                className={`flex items-center justify-between rounded-lg border px-2.5 py-2 ${
                  i === 0
                    ? "border-amber-500/60 bg-amber-500/10 text-white"
                    : "border-white/[0.06] bg-white/[0.02] text-[#9CA3AF]"
                }`}
              >
                <span>{n}</span>
                {i === 0 && <CheckCircle2Icon className="size-3.5 text-amber-400" />}
              </div>
            ))}
          </div>
        </div>
      </div>
    );
  }

  if (tabId === "mechvibes") {
    return (
      <div className="rounded-2xl border border-white/[0.08] bg-[#090B0F] p-5">
        <div className="mb-3 rounded-xl border border-dashed border-amber-500/45 bg-amber-500/5 p-4 text-center">
          <FolderArchiveIcon className="mx-auto mb-2 size-6 text-amber-400" />
          <div className="font-mono text-[12px] text-amber-200">
            rainy75-pro-kailh-cocoa.zip
          </div>
          <div className="mt-1 text-[11px] text-[#9CA3AF]">V2 Single · Deflate · 161 KB</div>
        </div>
        <div className="space-y-2 rounded-xl border border-white/[0.08] bg-[#151821] p-3 text-[12px]">
          <div className="flex items-center justify-between text-[#9CA3AF]">
            <span className="font-mono text-[11px]">~/Downloads</span>
            <span className="rounded bg-amber-500 px-2 py-0.5 text-[11px] font-medium text-[#08090C]">
              Import
            </span>
          </div>
          <div className="font-mono text-[11px] text-emerald-300">
            ✓ Imported → ~/Library/Application Support/Tact/sounds/
          </div>
        </div>
      </div>
    );
  }

  if (tabId === "acoustics") {
    return (
      <div className="rounded-2xl border border-white/[0.08] bg-[#090B0F] p-5">
        <div className="space-y-3 rounded-xl border border-white/[0.08] bg-[#151821] p-4">
          <div className="flex items-center justify-between text-[12.5px]">
            <span className="flex items-center gap-2 text-[#D1D5DB]">
              <HeadphonesIcon className="size-4 text-amber-400" /> Stereo Width
            </span>
            <span className="font-mono text-[12px] text-amber-300">85%</span>
          </div>
          <div className="h-1.5 rounded-full bg-white/[0.08]">
            <div className="h-full w-[85%] rounded-full bg-amber-500" />
          </div>
          <div className="flex items-center justify-between pt-1 text-[12.5px]">
            <span className="flex items-center gap-2 text-[#D1D5DB]">
              <SlidersHorizontalIcon className="size-4 text-amber-400" /> Key-Up Release
            </span>
            <span className="font-mono text-[12px] text-amber-300">75%</span>
          </div>
          <div className="h-1.5 rounded-full bg-white/[0.08]">
            <div className="h-full w-[75%] rounded-full bg-amber-500" />
          </div>
          <div className="flex items-center justify-between border-t border-white/[0.06] pt-2.5 text-[12px] text-[#9CA3AF]">
            <span>Fast Burst Softening (&lt; 65 ms)</span>
            <span className="rounded-full bg-emerald-500/15 px-2 py-0.5 font-mono text-[10.5px] text-emerald-300">
              0.80x – 1.0x
            </span>
          </div>
        </div>
      </div>
    );
  }

  return (
    <div className="rounded-2xl border border-white/[0.08] bg-[#090B0F] p-5">
      <div className="space-y-2.5 rounded-xl border border-white/[0.08] bg-[#151821] p-4 font-mono text-[12px]">
        <div className="flex items-center justify-between rounded-lg border border-amber-500/35 bg-amber-500/10 px-3 py-2 text-amber-200">
          <span className="flex items-center gap-2">
            <LockIcon className="size-3.5" /> Secure Event Input
          </span>
          <span>Paused</span>
        </div>
        <div className="flex items-center justify-between rounded-lg border border-white/[0.07] bg-white/[0.03] px-3 py-2 text-[#D1D5DB]">
          <span className="flex items-center gap-2">
            <HeadphonesIcon className="size-3.5 text-emerald-400" /> AirPods Pro → MacBook
          </span>
          <span className="text-emerald-300">Stream Reset</span>
        </div>
        <div className="flex items-center justify-between rounded-lg border border-white/[0.07] bg-white/[0.03] px-3 py-2 text-[#D1D5DB]">
          <span className="flex items-center gap-2">
            <SparklesIcon className="size-3.5 text-amber-400" /> 30s Idle Timer
          </span>
          <span className="text-[#9CA3AF]">0.0% CPU</span>
        </div>
      </div>
    </div>
  );
}
