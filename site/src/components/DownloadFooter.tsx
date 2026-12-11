"use client";

import { ArrowUpRightIcon, CheckIcon, CopyIcon, DownloadIcon, TerminalIcon } from "lucide-react";
import Link from "next/link";
import { useState } from "react";
import { RELEASES_URL, REPO_URL, type Locale, type SiteContent } from "@/lib/content";

interface DownloadFooterProps {
  locale: Locale;
  download: SiteContent["download"];
  footer: SiteContent["footer"];
}

export function DownloadFooter({ locale, download, footer }: DownloadFooterProps) {
  const [copied, setCopied] = useState(false);
  const switchHref = locale === "zh-CN" ? "/" : "/zh";

  const copyBuildCmd = async () => {
    try {
      await navigator.clipboard.writeText(download.sourceCommand);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1600);
    } catch {
      // Ignore clipboard failures.
    }
  };

  return (
    <>
      <section
        id="download"
        className="mx-auto max-w-[1160px] border-t border-white/[0.06] px-5 py-20 sm:px-8 sm:py-24"
      >
        <div className="relative overflow-hidden rounded-[26px] border border-white/[0.1] bg-[#111319] px-6 py-14 text-center sm:px-12">
          <div
            aria-hidden="true"
            className="pointer-events-none absolute -top-24 left-1/2 h-[280px] w-[540px] -translate-x-1/2 rounded-full bg-[radial-gradient(ellipse_at_center,rgba(245,158,11,0.18)_0%,transparent_70%)] blur-2xl"
          />

          <div className="relative mx-auto max-w-[540px]">
            <div className="inline-flex items-center gap-2 rounded-full border border-white/[0.1] bg-white/[0.05] px-3 py-1 font-mono text-[11.5px] text-[#D1D5DB]">
              {/* eslint-disable-next-line @next/next/no-img-element */}
              <img src="/icon.svg" alt="" width={16} height={16} className="size-4 rounded-[3px]" />
              <span>{download.eyebrow}</span>
            </div>

            <h2 className="mt-5 text-[32px] font-semibold tracking-[-0.03em] text-white sm:text-[42px]">
              {download.title}
            </h2>
            <p className="mt-3 text-[15.5px] leading-[1.6] text-[#9CA3AF]">{download.subtitle}</p>

            <div className="mt-7 flex flex-wrap items-center justify-center gap-3">
              <a
                href={RELEASES_URL}
                target="_blank"
                rel="noreferrer"
                className="inline-flex h-11 items-center gap-2 rounded-full bg-[#F5F6F8] px-6 text-[14px] font-semibold text-[#08090C] shadow-[0_0_24px_rgba(245,158,11,0.25)] transition-all hover:bg-white"
              >
                <DownloadIcon className="size-4" />
                <span>{download.buttonLabel}</span>
              </a>
              <a
                href={REPO_URL}
                target="_blank"
                rel="noreferrer"
                className="inline-flex h-11 items-center gap-1.5 rounded-full border border-white/[0.12] bg-white/[0.04] px-5 text-[14px] font-medium text-[#E5E7EB] transition-colors hover:bg-white/[0.09]"
              >
                <span>GitHub</span>
                <ArrowUpRightIcon className="size-4" />
              </a>
            </div>

            <div className="mt-4 font-mono text-[11.5px] text-[#6B7280]">{download.specs}</div>

            <div className="mt-7 inline-flex items-center gap-2 rounded-xl border border-white/[0.08] bg-[#090B0F] px-3.5 py-2 font-mono text-[12px] text-[#D1D5DB]">
              <TerminalIcon className="size-3.5 text-amber-400" />
              <span className="text-[#6B7280]">{download.sourceLabel}:</span>
              <code className="text-[#F5F6F8]">{download.sourceCommand}</code>
              <button
                type="button"
                onClick={copyBuildCmd}
                aria-label="Copy build command"
                className="ml-1 inline-flex cursor-pointer items-center text-[#9CA3AF] hover:text-amber-300"
              >
                {copied ? <CheckIcon className="size-3.5 text-emerald-400" /> : <CopyIcon className="size-3.5" />}
              </button>
            </div>
          </div>
        </div>
      </section>

      <footer className="border-t border-white/[0.06] py-8">
        <div className="mx-auto flex max-w-[1160px] flex-col items-center justify-between gap-4 px-5 text-[12.5px] text-[#6B7280] sm:flex-row sm:px-8">
          <div className="flex flex-wrap items-center gap-4">
            <span className="font-semibold text-[#D1D5DB]">Tact</span>
            <span>{footer.credits}</span>
          </div>
          <div className="flex items-center gap-5">
            <span>{footer.license}</span>
            <a
              href={REPO_URL}
              target="_blank"
              rel="noreferrer"
              className="transition-colors hover:text-white"
            >
              {footer.github}
            </a>
            <Link href={switchHref} className="transition-colors hover:text-white">
              {footer.langSwitch}
            </Link>
          </div>
        </div>
      </footer>
    </>
  );
}
