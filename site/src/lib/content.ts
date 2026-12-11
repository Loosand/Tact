export type Locale = "en" | "zh-CN";

export const REPO_URL = "https://github.com/Loosand/Tact";
export const RELEASES_URL = "https://github.com/Loosand/Tact/releases";
export const MECHVIBES_URL = "https://mechvibes.com/sound-packs";

export type BundledPackId =
  | "eg-oreo"
  | "eg-crystal-purple"
  | "topre-purple-hybrid-pbt"
  | "cherrymx-brown-pbt"
  | "cherrymx-blue-pbt";

export interface BundledPackMeta {
  id: BundledPackId;
  name: string;
  feel: string;
}

export type WorkflowTabId = "menubar" | "mechvibes" | "acoustics" | "guards";

export interface WorkflowTabContent {
  id: WorkflowTabId;
  label: string;
  headline: string;
  caption: string;
  specs: string;
}

export interface PerfBar {
  label: string;
  tactValue: string;
  otherValue: string;
  tactPct: number;
  otherPct: number;
}

export interface EngineeringItem {
  title: string;
  description: string;
}

export interface CliChip {
  command: string;
  label: string;
}

export interface SiteContent {
  meta: {
    title: string;
    description: string;
  };
  nav: {
    links: { label: string; href: string }[];
    langSwitchLabel: string;
    ctaLabel: string;
  };
  hero: {
    eyebrow: string;
    title: string;
    subtitle: string;
    primaryCta: string;
    secondaryCta: string;
    hint: string;
  };
  playground: {
    menuOpenPanel: string;
    menuMuted: string;
    demoButton: string;
    demoPlaying: string;
    typeHint: string;
    stereoLabel: string;
    keyUpLabel: string;
    heatmapLabel: string;
    keysLabel: string;
    wpmLabel: string;
    volumeLabel: string;
    packsHeading: string;
    packs: BundledPackMeta[];
  };
  workflows: {
    title: string;
    subtitle: string;
    tabs: WorkflowTabContent[];
  };
  performance: {
    title: string;
    subtitle: string;
    perfCardTitle: string;
    perfHeadline: string;
    tactLegend: string;
    otherLegend: string;
    bars: PerfBar[];
    stackComparison: {
      tactLabel: string;
      tactChain: string[];
      otherLabel: string;
      otherChain: string[];
    };
    cpuiNote: {
      badge: string;
      title: string;
      body: string;
    };
    perfFootnote: string;
    archCardTitle: string;
    highlights: EngineeringItem[];
    cliHeading: string;
    copiedLabel: string;
    cliChips: CliChip[];
  };
  download: {
    eyebrow: string;
    title: string;
    subtitle: string;
    buttonLabel: string;
    specs: string;
    sourceLabel: string;
    sourceCommand: string;
  };
  footer: {
    credits: string;
    license: string;
    github: string;
    langSwitch: string;
  };
}

export const SITE_CONTENT: Record<Locale, SiteContent> = {
  en: {
    meta: {
      title: "Tact — Native Mechanical Typing Sounds for macOS",
      description:
        "3.6 MB pure Rust macOS menu bar app with studio-recorded switches, spatial stereo panning, and Mechvibes pack compatibility.",
    },
    nav: {
      links: [
        { label: "Playground", href: "#playground" },
        { label: "Workflow", href: "#workflow" },
        { label: "Architecture", href: "#architecture" },
        { label: "Download", href: "#download" },
      ],
      langSwitchLabel: "中文",
      ctaLabel: "Download",
    },
    hero: {
      eyebrow: "Native Rust · macOS 13+",
      title: "Mechanical acoustics.\n3.6 MB native.",
      subtitle:
        "Studio-recorded keystrokes for every Mac keyboard — pure CPU UI, <5 ms audio latency, zero Electron bloat.",
      primaryCta: "Download for macOS",
      secondaryCta: "GitHub",
      hint: "Press any physical key on your keyboard or tap Demo Typing below",
    },
    playground: {
      menuOpenPanel: "Click icon to toggle",
      menuMuted: "Muted",
      demoButton: "Demo Typing",
      demoPlaying: "Typing...",
      typeHint: "Press keys or click switches",
      stereoLabel: "Stereo",
      keyUpLabel: "Key-Up",
      heatmapLabel: "Heatmap",
      keysLabel: "Keys",
      wpmLabel: "WPM",
      volumeLabel: "Volume",
      packsHeading: "Built-in · CC BY 4.0",
      packs: [
        { id: "eg-oreo", name: "Everglide Oreo", feel: "Crisp tactile" },
        { id: "eg-crystal-purple", name: "Everglide Crystal Purple", feel: "Smooth tactile" },
        { id: "topre-purple-hybrid-pbt", name: "Topre Purple Hybrid PBT", feel: "Deep capacitive" },
        { id: "cherrymx-brown-pbt", name: "Cherry MX Brown PBT", feel: "Classic tactile" },
        { id: "cherrymx-blue-pbt", name: "Cherry MX Blue PBT", feel: "Crisp clicky" },
      ],
    },
    workflows: {
      title: "Built for how you actually type on a Mac.",
      subtitle: "Menu bar first, community compatible, and invisible until you want to tweak it.",
      tabs: [
        {
          id: "menubar",
          label: "Menu Bar & Panel",
          headline: "Stays out of your Dock. One click from anywhere.",
          caption:
            "Lives quietly in the macOS menu bar with a borderless popover, or pops out into a standalone window when tuning.",
          specs: "NSStatusItem · Borderless Popover + Resizable Control Window · EN / 简体中文",
        },
        {
          id: "mechvibes",
          label: "Mechvibes Packs",
          headline: "Drag, drop, or auto-import from ~/Downloads.",
          caption:
            "Full native parser for Mechvibes V1 & V2 single and multi-sample sound packs—folder or .zip, zero third-party server dependency.",
          specs: "V1 / V2 Single & Multi · Pure-Rust ZIP Unpack · Traversal Guard",
        },
        {
          id: "acoustics",
          label: "Acoustic Feel",
          headline: "Real recordings tuned with subtle physics.",
          caption:
            "Separate key-down & release volume, adjustable QWERTY stereo panning width, ±2% pitch micro-jitter, and fast-burst softening.",
          specs: "kira 0.12 · 65 ms Burst Softening · Independent Key-Up Gain",
        },
        {
          id: "guards",
          label: "Silent Guards",
          headline: "Password safe. AirPods hot-swap ready.",
          caption:
            "Automatically silences inside macOS Secure Input fields, clears held keys on sleep/lock, and recovers when switching audio devices.",
          specs: "IsSecureEventInputEnabled · CoreAudio dOut Listener · 30s Idle Suspend",
        },
      ],
    },
    performance: {
      title: "Fast enough to forget it's running.",
      subtitle: "Zero WebView, zero Chromium, zero background polling when you stop typing.",
      perfCardTitle: "Measured Footprint",
      perfHeadline: "vs Electron Apps",
      tactLegend: "Tact (Rust + cpui)",
      otherLegend: "Typical Electron / WebView",
      bars: [
        {
          label: "Release Binary",
          tactValue: "3.6 MB",
          otherValue: "140 MB",
          tactPct: 4,
          otherPct: 100,
        },
        {
          label: "Background Memory",
          tactValue: "~18 MB",
          otherValue: "240 MB",
          tactPct: 8,
          otherPct: 100,
        },
        {
          label: "Idle CPU (30s+)",
          tactValue: "0.0%",
          otherValue: "3.5%",
          tactPct: 2,
          otherPct: 100,
        },
        {
          label: "Key-to-Audio Latency",
          tactValue: "<5 ms",
          otherValue: "28 ms",
          tactPct: 15,
          otherPct: 100,
        },
      ],
      stackComparison: {
        tactLabel: "Tact",
        tactChain: ["CGEventTap", "Dispatcher", "kira Mixer", "cpui (CPU)"],
        otherLabel: "Electron",
        otherChain: ["Chromium", "V8 Runtime", "Node IPC", "WebAudio"],
      },
      cpuiNote: {
        badge: "PURE CPU UI",
        title: "Zero GPU wakeups with cpui",
        body: "Renders the 65% vector keyboard, sliders, and heatmaps on CPU only while visible. Closing the window releases GPU surfaces immediately.",
      },
      perfFootnote: "* Release arm64 Mach-O (3.6 MB binary, 8.6 MB compressed .dmg) on macOS Sequoia.",
      archCardTitle: "Engineering Guarantees",
      highlights: [
        {
          title: "Physical keycodes only, never text",
          description:
            "Listen-only CGEventTap inspects hardware keycodes and autorepeat flags only. Safe crates enforce #![deny(unsafe_code)].",
        },
        {
          title: "CoreAudio hot-swap recovery",
          description:
            "Listens to macOS default output device changes so plugging in AirPods or unplugging monitors never leaves Tact silent.",
        },
        {
          title: "30-second smooth idle suspend",
          description:
            "After 30 seconds without typing, kira fades out in 30 ms and releases the CoreAudio output stream until your next keystroke.",
        },
        {
          title: "Native CLI included inside Tact.app",
          description:
            "Audition any pack, import archives, run headless listeners, or inspect macOS TCC permissions straight from your terminal.",
        },
      ],
      cliHeading: "CLI Quick Commands",
      copiedLabel: "Copied",
      cliChips: [
        { label: "Audition Pack", command: "tact --preview eg-oreo" },
        { label: "Diagnose TCC", command: "tact --diagnose" },
        { label: "Import Archive", command: "tact --import ~/Downloads/pack.zip" },
        { label: "Silent Tray", command: "tact --background" },
      ],
    },
    download: {
      eyebrow: "macOS 13+ · Apple Silicon",
      title: "Ready in five seconds.",
      subtitle: "Drag Tact.app to Applications, grant Input Monitoring once, and type.",
      buttonLabel: "Download Tact v0.1.0 (.dmg)",
      specs: "v0.1.0 · 8.6 MB .dmg · Persistent Code Signing · Apache-2.0",
      sourceLabel: "Or build from source",
      sourceCommand: "cargo run --release -- --panel",
    },
    footer: {
      credits: "Bundled recordings: Mechvibes (CC BY 4.0)",
      license: "Apache-2.0 License",
      github: "GitHub",
      langSwitch: "简体中文",
    },
  },
  "zh-CN": {
    meta: {
      title: "Tact — macOS 原生机械键盘打字音效工具",
      description:
        "3.6 MB 纯 Rust 原生 macOS 菜单栏工具：内置开源真轴实录、物理键位立体声声像、实时 65% 键盘反馈与 Mechvibes 音效包兼容。",
    },
    nav: {
      links: [
        { label: "实时试音", href: "#playground" },
        { label: "场景演示", href: "#workflow" },
        { label: "架构与性能", href: "#architecture" },
        { label: "下载", href: "#download" },
      ],
      langSwitchLabel: "English",
      ctaLabel: "下载",
    },
    hero: {
      eyebrow: "纯 Rust 原生 · macOS 13+",
      title: "机械轴声学质感。\n3.6 MB 原生轻量。",
      subtitle:
        "为每一台 Mac 键盘注入真轴敲击反馈 —— 纯 CPU 自绘、低于 5 ms 音频延迟、零 Electron 与 WebView 臃肿开销。",
      primaryCta: "下载 macOS 版",
      secondaryCta: "GitHub 仓库",
      hint: "直接敲击你的实体键盘，或点击下方「自动演示」实时试听",
    },
    playground: {
      menuOpenPanel: "点击图标切换面板",
      menuMuted: "已静音",
      demoButton: "自动演示",
      demoPlaying: "演示中...",
      typeHint: "敲击键盘或点按下方键帽试音",
      stereoLabel: "立体声像",
      keyUpLabel: "回弹音",
      heatmapLabel: "热力图",
      keysLabel: "击键",
      wpmLabel: "速度",
      volumeLabel: "主音量",
      packsHeading: "内置实录 · CC BY 4.0",
      packs: [
        { id: "eg-oreo", name: "Everglide Oreo", feel: "清脆段落" },
        { id: "eg-crystal-purple", name: "Everglide Crystal Purple", feel: "柔润段落" },
        { id: "topre-purple-hybrid-pbt", name: "Topre Purple Hybrid PBT", feel: "静电容闷响" },
        { id: "cherrymx-brown-pbt", name: "Cherry MX Brown PBT", feel: "经典茶轴" },
        { id: "cherrymx-blue-pbt", name: "Cherry MX Blue PBT", feel: "清脆青轴" },
      ],
    },
    workflows: {
      title: "为每天在 Mac 上的真实打字而打磨。",
      subtitle: "平时安静驻留菜单栏，需要时一点即出，完美兼容庞大的社区音效包生态。",
      tabs: [
        {
          id: "menubar",
          label: "菜单栏与独立窗口",
          headline: "不占 Dock 图标，随时随地一键呼出。",
          caption: "平时极简常驻顶部菜单栏，调音时可随时弹开独立控制窗口，支持自动跟随与手动切换深浅外观及中英双语。",
          specs: "NSStatusItem · 菜单栏弹出卡片 + 可调独立窗口 · 简体中文 / English",
        },
        {
          id: "mechvibes",
          label: "兼容 Mechvibes 社区",
          headline: "拖入即用，自动发现 ~/Downloads 新包。",
          caption: "原生解析 Mechvibes V1 / V2 单音频与多音频包（文件夹或 .zip），内置路径穿越防护，无需重型外部解压工具。",
          specs: "V1 / V2 单双文件格式 · 纯 Rust ZIP 解析 · 路径安全校验",
        },
        {
          id: "acoustics",
          label: "真实听感与物理声像",
          headline: "真实工作室录音，配合细腻声学微调。",
          caption: "按下/回弹音量独立调节、可调 QWERTY 左右声像宽度、±2% 音高微随机、以及 65 ms 高速连打柔化。",
          specs: "kira 0.12 · 65 ms 连打柔化 · 独立回弹音量控制",
        },
        {
          id: "guards",
          label: "安全与热切换守护",
          headline: "密码框自动静默，插拔耳机不断声。",
          caption: "检测 macOS Secure Input 安全输入态自动静音，锁屏休眠清理按压状态，切换 AirPods/外接音频设备自动重建输出流。",
          specs: "IsSecureEventInputEnabled · CoreAudio 设备监听 · 30s 空闲挂起",
        },
      ],
    },
    performance: {
      title: "轻到几乎感觉不到它在后台。",
      subtitle: "零 WebView、零 Chromium，停手 30 秒后平滑挂起音频流，彻底释放系统资源。",
      perfCardTitle: "实测资源占用",
      perfHeadline: "对比常见 Electron 方案",
      tactLegend: "Tact (Rust + cpui)",
      otherLegend: "常见 Electron / WebView 工具",
      bars: [
        {
          label: "Release 可执行体积",
          tactValue: "3.6 MB",
          otherValue: "140 MB",
          tactPct: 4,
          otherPct: 100,
        },
        {
          label: "后台常驻内存",
          tactValue: "~18 MB",
          otherValue: "240 MB",
          tactPct: 8,
          otherPct: 100,
        },
        {
          label: "空闲 CPU 占用",
          tactValue: "0.0%",
          otherValue: "3.5%",
          tactPct: 2,
          otherPct: 100,
        },
        {
          label: "按键到发声延迟",
          tactValue: "<5 ms",
          otherValue: "28 ms",
          tactPct: 15,
          otherPct: 100,
        },
      ],
      stackComparison: {
        tactLabel: "Tact",
        tactChain: ["CGEventTap", "状态分发", "kira 混音", "cpui 自绘"],
        otherLabel: "Electron",
        otherChain: ["Chromium", "V8 引擎", "Node IPC", "WebAudio"],
      },
      cpuiNote: {
        badge: "纯 CPU 自绘",
        title: "零 GPU 常驻唤醒开销",
        body: "65% 矢量键盘、热力图与滑块全部通过 cpui 在 CPU 完成绘制；关闭控制窗口即刻回收显存与离屏缓冲区。",
      },
      perfFootnote: "* 基于 macOS arm64 Release 实测（单二进制 3.6 MB，完整 .dmg 安装包 8.6 MB）。",
      archCardTitle: "工程细节与 CLI 能力",
      highlights: [
        {
          title: "只读物理键码，绝不触碰输入文本",
          description:
            "通过只读 CGEventTap 仅读取硬件扫描码与连击标志位，业务 crate 严格开启 #![deny(unsafe_code)]。",
        },
        {
          title: "CoreAudio 输出设备热切换自愈",
          description: "监听系统默认音频设备变更，戴上/摘下 AirPods 或切换外接显示器音频口后自动恢复发声。",
        },
        {
          title: "30 秒空闲淡出挂起省电",
          description: "停止打字 30 秒后以 30 ms 平滑淡出并释放硬件音频流，下次敲击瞬时低延迟唤醒。",
        },
        {
          title: "内置完整命令行诊断工具",
          description: "支持从终端快速试听音色、导入本地安装包、后台静默启动或一键诊断 TCC 权限与设备状态。",
        },
      ],
      cliHeading: "命令行快捷指令",
      copiedLabel: "已复制",
      cliChips: [
        { label: "试听内置音色", command: "tact --preview eg-oreo" },
        { label: "诊断系统权限", command: "tact --diagnose" },
        { label: "导入压缩包", command: "tact --import ~/Downloads/pack.zip" },
        { label: "后台静默驻留", command: "tact --background" },
      ],
    },
    download: {
      eyebrow: "macOS 13+ · Apple Silicon",
      title: "五秒装好，立刻上手。",
      subtitle: "将 Tact.app 拖入「应用程序」，授予一次输入监控权限即可畅享清脆敲击体验。",
      buttonLabel: "下载 Tact v0.1.0 (.dmg)",
      specs: "v0.1.0 · 8.6 MB .dmg · 持久化签名 · Apache-2.0",
      sourceLabel: "或从源码编译运行",
      sourceCommand: "cargo run --release -- --panel",
    },
    footer: {
      credits: "内置实录来源：Mechvibes (CC BY 4.0)",
      license: "Apache-2.0 协议",
      github: "GitHub",
      langSwitch: "English",
    },
  },
};
