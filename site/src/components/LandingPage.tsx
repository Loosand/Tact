import { ArrowUpRightIcon, DownloadIcon } from "lucide-react";
import { DownloadFooter } from "@/components/DownloadFooter";
import { HeroPlayground } from "@/components/HeroPlayground";
import { Navbar } from "@/components/Navbar";
import { PerformanceSection } from "@/components/PerformanceSection";
import { WorkflowShowcase } from "@/components/WorkflowShowcase";
import { REPO_URL, SITE_CONTENT, type Locale } from "@/lib/content";

export function LandingPage({ locale }: { locale: Locale }) {
  const content = SITE_CONTENT[locale];

  return (
    <div className="min-h-dvh overflow-x-clip bg-[#08090C] text-[#F5F6F8]">
      <Navbar locale={locale} content={content.nav} />

      <main>
        {/* 1. Hero + Real Web Audio Interactive Playground */}
        <section className="mx-auto max-w-[1240px] px-5 pt-12 pb-20 sm:px-8 sm:pt-16 sm:pb-24">
          <div className="mx-auto mb-10 max-w-[760px] text-center">
            <div className="mb-5 inline-flex items-center gap-2 rounded-full border border-white/[0.1] bg-white/[0.04] px-3 py-1">
              {/* eslint-disable-next-line @next/next/no-img-element */}
              <img src="/icon.svg" alt="" width={16} height={16} className="size-4 rounded-[3px]" />
              <span className="font-mono text-[11.5px] font-medium text-[#D1D5DB]">
                {content.hero.eyebrow}
              </span>
            </div>

            <h1 className="whitespace-pre-line text-[40px] leading-[1.06] font-semibold tracking-[-0.035em] text-white sm:text-[60px]">
              {content.hero.title}
            </h1>

            <p className="mx-auto mt-4 max-w-[560px] text-[16px] leading-[1.6] text-[#9CA3AF] sm:text-[17px]">
              {content.hero.subtitle}
            </p>

            <div className="mt-7 flex flex-wrap items-center justify-center gap-3">
              <a
                href="#download"
                className="inline-flex h-10 items-center gap-2 rounded-full bg-[#F5F6F8] px-5 text-[13.5px] font-semibold text-[#08090C] shadow-[0_0_20px_rgba(245,158,11,0.2)] transition-all hover:bg-white"
              >
                <DownloadIcon className="size-4" />
                <span>{content.hero.primaryCta}</span>
              </a>
              <a
                href={REPO_URL}
                target="_blank"
                rel="noreferrer"
                className="inline-flex h-10 items-center gap-1.5 rounded-full border border-white/[0.12] bg-white/[0.04] px-5 text-[13.5px] font-medium text-[#E5E7EB] transition-colors hover:bg-white/[0.09]"
              >
                <span>{content.hero.secondaryCta}</span>
                <ArrowUpRightIcon className="size-3.5" />
              </a>
            </div>

            <p className="mt-4 text-[12px] text-[#6B7280]">{content.hero.hint}</p>
          </div>

          <HeroPlayground locale={locale} content={content.playground} />
        </section>

        {/* 2. Interactive Workflow Tabs */}
        <WorkflowShowcase content={content.workflows} />

        {/* 3. Benchmarks & Engineering Highlights */}
        <PerformanceSection content={content.performance} />

        {/* 4. Download & Attribution Footer */}
        <DownloadFooter locale={locale} download={content.download} footer={content.footer} />
      </main>
    </div>
  );
}
