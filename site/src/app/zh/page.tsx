import type { Metadata } from "next";
import { LandingPage } from "@/components/LandingPage";
import { SITE_CONTENT } from "@/lib/content";

export const metadata: Metadata = {
  title: SITE_CONTENT["zh-CN"].meta.title,
  description: SITE_CONTENT["zh-CN"].meta.description,
};

export default function ZhHomePage() {
  return <LandingPage locale="zh-CN" />;
}
