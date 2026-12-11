"use client";

import { CheckIcon, CopyIcon } from "lucide-react";
import { useState } from "react";
import type { SiteContent } from "@/lib/content";

interface PerformanceSectionProps {
  content: SiteContent["performance"];
}

export function PerformanceSection({ content }: PerformanceSectionProps) {
  const [copiedCmd, setCopiedCmd] = useState<string | null>(null);

  const copyCommand = async (cmd: string) => {
    try {
      await navigator.clipboard.writeText(cmd);
      setCopiedCmd(cmd);
      window.setTimeout(() => setCopiedCmd((cur) => (cur === cmd ? null : cur)), 1600);
    } catch {
      // Clipboard unavailable in restricted browser context.
    }
  };

  return (
    <section
      id="architecture"
      className="mx-auto max-w-[1160px] border-t border-white/[0.06] px-5 py-20 sm:px-8 sm:py-24"
    >
      <div className="mb-10 flex flex-col justify-between gap-3 md:flex-row md:items-end">
        <h2 className="text-[30px] font-semibold tracking-[-0.03em] text-[#F5F6F8] sm:text-[40px]">
          {content.title}
        </h2>
        <p className="text-[15px] text-[#9CA3AF]">{content.subtitle}</p>
      </div>

      <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
        {/* Left Bento: Horizontal Benchmarks + Stack Chain */}
        <div className="flex flex-col justify-between rounded-[24px] border border-white/[0.08] bg-[#111319] p-6 sm:p-8">
          <div>
            <div className="mb-4 flex items-center justify-between gap-2">
              <span className="text-[12px] font-semibold tracking-[0.06em] text-[#9CA3AF] uppercase">
                {content.perfCardTitle}
              </span>
              <span className="rounded-full border border-amber-500/30 bg-amber-500/10 px-2.5 py-0.5 font-mono text-[11px] font-semibold text-amber-300">
                {content.perfHeadline}
              </span>
            </div>

            <div className="space-y-4 rounded-2xl border border-white/[0.07] bg-[#090B0F] p-4 sm:p-5">
              {content.bars.map((bar) => (
                <div key={bar.label} className="space-y-1.5">
                  <div className="flex items-center justify-between gap-2 text-[12.5px]">
                    <span className="font-medium text-[#F5F6F8]">{bar.label}</span>
                    <span className="font-num shrink-0 font-mono text-[11.5px] whitespace-nowrap">
                      <span className="font-semibold text-amber-400">{bar.tactValue}</span>
                      <span className="mx-1.5 text-[#4B5563]">vs</span>
                      <span className="text-[#6B7280]">{bar.otherValue}</span>
                    </span>
                  </div>

                  <div className="space-y-1">
                    <div className="h-2 w-full overflow-hidden rounded-full bg-white/[0.06]">
                      <div
                        className="h-full rounded-full bg-gradient-to-r from-amber-500 to-amber-400"
                        style={{ width: `${bar.tactPct}%` }}
                      />
                    </div>
                    <div className="h-2 w-full overflow-hidden rounded-full bg-white/[0.06]">
                      <div
                        className="h-full rounded-full bg-white/[0.2]"
                        style={{ width: `${bar.otherPct}%` }}
                      />
                    </div>
                  </div>
                </div>
              ))}

              <div className="flex flex-wrap items-center justify-end gap-4 border-t border-white/[0.07] pt-3 text-[11px] text-[#9CA3AF]">
                <span className="flex items-center gap-1.5">
                  <span className="size-2 rounded-sm bg-amber-400" />
                  {content.tactLegend}
                </span>
                <span className="flex items-center gap-1.5">
                  <span className="size-2 rounded-sm bg-white/[0.22]" />
                  {content.otherLegend}
                </span>
              </div>
            </div>

            {/* Stack Comparison Strip */}
            <div className="mt-3 space-y-2 rounded-2xl border border-white/[0.07] bg-[#090B0F] p-3.5 text-[10.5px] sm:p-4">
              <div className="flex flex-nowrap items-center gap-1 overflow-x-auto">
                <span className="w-15 shrink-0 font-semibold text-amber-400">
                  {content.stackComparison.tactLabel}
                </span>
                {content.stackComparison.tactChain.map((step, i) => (
                  <span key={step} className="flex shrink-0 items-center gap-1">
                    <span className="rounded bg-amber-500/15 px-1.5 py-0.5 font-mono whitespace-nowrap text-amber-200">
                      {step}
                    </span>
                    {i < content.stackComparison.tactChain.length - 1 && (
                      <span className="text-[#6B7280]">→</span>
                    )}
                  </span>
                ))}
              </div>
              <div className="flex flex-nowrap items-center gap-1 overflow-x-auto">
                <span className="w-15 shrink-0 font-medium text-[#6B7280]">
                  {content.stackComparison.otherLabel}
                </span>
                {content.stackComparison.otherChain.map((step, i) => (
                  <span key={step} className="flex shrink-0 items-center gap-1">
                    <span className="rounded bg-white/[0.06] px-1.5 py-0.5 font-mono whitespace-nowrap text-[#9CA3AF]">
                      {step}
                    </span>
                    {i < content.stackComparison.otherChain.length - 1 && (
                      <span className="text-[#4B5563]">→</span>
                    )}
                  </span>
                ))}
              </div>
            </div>

            {/* cpui Note */}
            <div className="mt-3 rounded-2xl border border-white/[0.07] bg-[#090B0F] p-4">
              <div className="flex items-center gap-2">
                <span className="rounded bg-amber-500/15 px-1.5 py-0.5 font-mono text-[10.5px] font-semibold text-amber-300">
                  {content.cpuiNote.badge}
                </span>
                <span className="text-[12.5px] font-semibold text-[#F5F6F8]">
                  {content.cpuiNote.title}
                </span>
              </div>
              <p className="mt-1.5 text-[12px] leading-[1.6] text-[#9CA3AF]">
                {content.cpuiNote.body}
              </p>
            </div>
          </div>

          <div className="mt-4 font-mono text-[11px] text-[#6B7280]">{content.perfFootnote}</div>
        </div>

        {/* Right Bento: Engineering Highlights + CLI */}
        <div className="flex flex-col justify-between rounded-[24px] border border-white/[0.08] bg-[#111319] p-6 sm:p-8">
          <div>
            <div className="mb-5 text-[12px] font-semibold tracking-[0.06em] text-[#9CA3AF] uppercase">
              {content.archCardTitle}
            </div>
            <div className="divide-y divide-white/[0.07]">
              {content.highlights.map((row) => (
                <div key={row.title} className="py-4 first:pt-0 last:pb-0">
                  <h3 className="text-[15.5px] font-semibold text-[#F5F6F8]">{row.title}</h3>
                  <p className="mt-1 text-[13.5px] leading-[1.6] text-[#9CA3AF]">
                    {row.description}
                  </p>
                </div>
              ))}
            </div>
          </div>

          <div className="mt-6 border-t border-white/[0.07] pt-5">
            <div className="mb-2.5 text-[11.5px] font-semibold tracking-wide text-[#9CA3AF] uppercase">
              {content.cliHeading}
            </div>
            <div className="grid grid-cols-1 gap-2 sm:grid-cols-2">
              {content.cliChips.map((chip) => {
                const isCopied = copiedCmd === chip.command;
                return (
                  <button
                    key={chip.command}
                    type="button"
                    onClick={() => copyCommand(chip.command)}
                    className="group flex cursor-pointer items-center justify-between gap-2 rounded-xl border border-white/[0.08] bg-[#090B0F] px-3 py-2 text-left transition-colors hover:border-amber-500/40"
                  >
                    <div className="min-w-0">
                      <div className="text-[11px] text-[#6B7280]">{chip.label}</div>
                      <div className="truncate font-mono text-[11.5px] text-[#E5E7EB]">
                        {chip.command}
                      </div>
                    </div>
                    {isCopied ? (
                      <CheckIcon className="size-3.5 shrink-0 text-emerald-400" />
                    ) : (
                      <CopyIcon className="size-3.5 shrink-0 text-[#6B7280] transition-colors group-hover:text-amber-300" />
                    )}
                  </button>
                );
              })}
            </div>
          </div>
        </div>
      </div>
    </section>
  );
}
