# ViewRS 宣传图提示词（中英双语 / Bilingual Prompts）

本文件整理了 ViewRS 仓库与社区宣发所需的全部视觉资产提示词。每套图均分为 **中文版** 与 **English Version**，可直接粘贴至 Nano Banana / Gemini Imagen / Flux / Midjourney 等支持精准文字渲染的绘图模型使用。

---

## 视觉规范与实测数据口径（生成前参考）

- **设计风格**：Gemini 哑光暗色极简（Matte Dark Minimalism），克制、锐利、高可读性，**禁止霓虹发光、重投影和杂乱贴纸**。
- **标准色板**：
  - 画布底色：`#131314`
  - 卡片 / 面板表面：`#1E1F20`
  - 1px 细边框：`#2F3133`
  - 强调蓝：`#8AB4F8`
  - 主文字：`#E3E3E3` / 次文字：`#9AA0A6`
- **当前实测数据（2026-12，v0.2.38 周期）**：
  - 单文件体积：**~21 MB**（实测 `20.94 MB`，对比 Windows 11 照片 `881 MB`，小 **42 倍**）
  - 冷启动耗时：**0.12s（124 ms）**（对比 Windows 11 照片 `348 ms`，快 **2.8 倍**）
  - 常驻内存：**~30 MB**（对比 Windows 11 照片 `142 MB`，省 **4.7 倍**）
  - 超大/超长图：**单边最高 262,144 px** 分条渲染、支持 **1.9 GB TIFF**、HiDPI 1:1 物理像素锐化
  - 新特性亮点：**系统原生 OCR 实况文本（O）**、**系统原生 AVIF 解码**、**沉浸全屏幻灯片（F5）**、**JXL / SVG / RAW / PSD / HEIC 20+ 格式**、**SignPath 官方代码签名（v0.2.38 正式证书到位后启用）**

> **关于「Windows 官方代码签名」徽章的使用时机**：  
> 提示词中已预留 `SignPath 官方签名 / Code-Signed` 标签。建议现在先把图出好，等 SignPath `Release certificate 2026` 下发并正式发布 **`v0.2.38`** 时再把带签名徽章的版本替换到 README 和社区宣发；若在 `v0.2.38` 之前先用，把对应那一行徽章文字删掉即可。

---

## 1. README 顶部 Hero 横幅（16:9 · `1920×1080`）

对应文件：`docs/promo/hero.webp`（中文）/ `docs/promo/hero-en.webp`（英文）

### 中文版（`hero.webp`）

```text
Modern minimalist software hero banner, 16:9 aspect ratio (1920x1080), ultra-clean Gemini matte dark UI aesthetic.
Background: flat deep obsidian matte dark (#131314) with an extremely subtle radial ambient gradient at the top-right, no neon glow, no clutter.

Left side (45% width), crisp clean Chinese & English sans-serif typography (Noto Sans SC / Inter):
- Top small rounded matte pill badge (#1E1F20 with 1px #2F3133 border, #8AB4F8 accent dot): "Rust + GPUI · MIT 开源免费"
- Main bold title in #E3E3E3: "ViewRS"
- Subtitle in #E3E3E3: "极致轻快的原生跨平台看图软件"
- Secondary concise line in #9AA0A6: "告别卡顿与广告 · 0.12s 秒开 · 原生 OCR · 超长/亿级大图轻松驾驭"
- Three clean horizontal metric cards (#1E1F20, 1px #2F3133 border, subtle rounded corners):
  1. "~21 MB" / "单文件便携"
  2. "0.12s" / "原生秒开"
  3. "262K px" / "超长图 1:1 锐利"
- Bottom quiet micro-badges in #9AA0A6: "Windows · macOS · Linux  |  AVIF · JXL · SVG · RAW  |  SignPath 官方代码签名"

Right side (55% width):
A sleek, realistic floating desktop application window mockup of ViewRS on a matte dark surface (#1E1F20 frame, crisp 1px #2F3133 border, soft minimal elevation):
- Ultra-slim single-row dark title bar showing a tiny orange-blue gear-mountain app icon, filename "sunset_alpine_4k.avif", and minimal monochrome line icons on the right.
- Main canvas displaying a razor-sharp, breathtaking alpine twilight landscape photo with subtle live-text OCR highlight box on a small road sign inside the photo.
- Slim dark bottom status bar showing "AVIF · 3840 × 2160 · 48 KB", center index "12 / 64", and right-side scan-text icon + "100%".

Overall composition: balanced negative space, Apple/Google product launch quality, razor-sharp typography, zero typos, no watermarks.
```

### English Version（`hero-en.webp`）

```text
Modern minimalist software hero banner, 16:9 aspect ratio (1920x1080), ultra-clean Gemini matte dark UI aesthetic.
Background: flat deep obsidian matte dark (#131314) with an extremely subtle ambient gradient at the top-right, no neon glow, no clutter.

Left side (45% width), crisp clean geometric sans-serif typography (Inter / SF Pro):
- Top small rounded matte pill badge (#1E1F20 with 1px #2F3133 border, #8AB4F8 accent dot): "Rust + GPUI · MIT Open Source"
- Main bold title in #E3E3E3: "ViewRS"
- Subtitle in #E3E3E3: "Fast, Minimalist Native Image Viewer"
- Secondary concise line in #9AA0A6: "Zero ads. 0.12s instant launch. OS-native Live Text OCR & gigapixel ready."
- Three clean horizontal metric cards (#1E1F20, 1px #2F3133 border, subtle rounded corners):
  1. "~21 MB" / "Single Binary"
  2. "0.12s" / "Instant Launch"
  3. "262K px" / "Strip-Tiled Sharp"
- Bottom quiet micro-badges in #9AA0A6: "Windows · macOS · Linux  |  AVIF · JXL · SVG · RAW  |  SignPath Code-Signed"

Right side (55% width):
A sleek, realistic floating desktop application window mockup of ViewRS (#1E1F20 frame, crisp 1px #2F3133 border, subtle minimal shadow):
- Ultra-slim single-row dark title bar with a tiny orange-blue gear-mountain app icon, filename "alpine_twilight_4k.avif", and minimal monochrome line icons.
- Main canvas displaying a razor-sharp alpine twilight photograph with a subtle translucent macOS-blue Live Text OCR selection highlight on a small sign.
- Slim dark bottom status bar showing "AVIF · 3840 × 2160 · 48 KB", center index "12 / 64", and right-side OCR icon + "100%".

Overall composition: generous negative space, flagship developer-tool presentation, crystal-clear text rendering, zero typos, no watermarks.
```

---

## 2. 性能与能力对比卡（1:1 · `1200×1200`）

对应文件：`docs/promo/compare.webp`（中文）/ `docs/promo/compare-en.webp`（英文）

### 中文版（`compare.webp`）

```text
Clean infographic comparison card, 1:1 square aspect ratio (1200x1200), Gemini matte dark design language.
Background: solid matte dark (#131314). Clean Swiss grid layout with generous padding, flat cards (#1E1F20) with 1px borders (#2F3133), accent color soft blue (#8AB4F8), muted gray (#9AA0A6) for competitor bars.

Top header:
- Bold title in #E3E3E3 (Noto Sans SC): "ViewRS vs Windows 11 自带「照片」"
- Subtitle in #9AA0A6: "同样是看图，原生 Rust + GPUI 到底快多少、省多少？"

Middle section — 3 horizontal bar-chart comparison rows inside clean matte cards (#1E1F20):
1. Label: "安装包 / 程序体积" | Highlight badge (#8AB4F8): "小 42 倍"
   - ViewRS bar (very short, bright #8AB4F8): "~21 MB"
   - Windows 11 照片 bar (full width, muted #4A4D52): "881 MB"
2. Label: "冷启动首帧耗时" | Highlight badge (#8AB4F8): "快 2.8 倍"
   - ViewRS bar (short, #8AB4F8): "124 ms"
   - Windows 11 照片 bar (long, #4A4D52): "348 ms"
3. Label: "日常常驻内存" | Highlight badge (#8AB4F8): "省 4.7 倍"
   - ViewRS bar (short, #8AB4F8): "~30 MB"
   - Windows 11 照片 bar (long, #4A4D52): "142 MB"

Bottom section — compact 2x2 capability highlight grid (#1E1F20 cards, 1px #2F3133 border, minimal line icons in #8AB4F8):
- Card 1: "超长 / 亿级大图" — "支持单边 262,144 px 分条渲染 & 1.9 GB TIFF"
- Card 2: "系统原生 OCR" — "按 O 原位框选复制，零内置模型体积"
- Card 3: "现代格式全支持" — "原生 AVIF / JXL / SVG / RAW / PSD / HEIC"
- Card 4: "纯净开源 · 官方签名" — "MIT 开源零广告 · SignPath 代码签名"

Footer tiny muted text (#9AA0A6): "github.com/pandaJS404/ViewRS"
Ultra-crisp Chinese typography, zero visual clutter, zero spelling errors, editorial data-visualization precision.
```

### English Version（`compare-en.webp`）

```text
Clean infographic comparison card, 1:1 square aspect ratio (1200x1200), Gemini matte dark design language.
Background: solid matte dark (#131314). Clean Swiss grid layout with generous margins, flat matte cards (#1E1F20) with 1px borders (#2F3133), soft blue accent (#8AB4F8), muted slate (#4A4D52) for baseline bars.

Top header:
- Bold title in #E3E3E3 (Inter): "ViewRS vs Windows 11 Photos"
- Subtitle in #9AA0A6: "Real-world footprint & performance — built with Rust + GPUI"

Middle section — 3 horizontal bar-chart comparison rows inside matte cards (#1E1F20):
1. Label: "App Footprint" | Pill badge (#8AB4F8): "42× Smaller"
   - ViewRS bar (very short, #8AB4F8): "~21 MB"
   - Windows 11 Photos bar (full width, #4A4D52): "881 MB"
2. Label: "Cold Start Latency" | Pill badge (#8AB4F8): "2.8× Faster"
   - ViewRS bar (short, #8AB4F8): "124 ms"
   - Windows 11 Photos bar (long, #4A4D52): "348 ms"
3. Label: "Idle Memory Usage" | Pill badge (#8AB4F8): "4.7× Less RAM"
   - ViewRS bar (short, #8AB4F8): "~30 MB"
   - Windows 11 Photos bar (long, #4A4D52): "142 MB"

Bottom section — compact 2x2 feature highlight grid (#1E1F20 cards, 1px #2F3133 border, minimal line icons in #8AB4F8):
- Card 1: "Ultra-Long & Gigapixel" — "Up to 262,144 px strip tiling & 1.9 GB TIFF"
- Card 2: "OS-Native Live Text OCR" — "Press O to select & copy in place, zero bundled model"
- Card 3: "20+ Modern Formats" — "Native AVIF, JXL, SVG, RAW, PSD & HEIC"
- Card 4: "Clean & Code-Signed" — "MIT Open Source · Zero Ads · SignPath Signed"

Footer subtle text (#9AA0A6): "github.com/pandaJS404/ViewRS"
Razor-sharp English typography, clean data visualization, zero clutter, zero typos.
```

---

## 3. GitHub Social Preview 分享卡片（2:1 · `1280×640`）

对应文件：`docs/promo/social-preview.png`（英文为主，适合 GitHub 仓库 Settings → Social preview；另附中文版供国内分享链接使用）

### English Version（推荐用于 GitHub 仓库默认预览 `social-preview.png`）

```text
GitHub repository Open Graph social preview card, exact 2:1 aspect ratio (1280x640), Gemini matte dark minimalist aesthetic.
Background: matte dark (#131314) with a subtle architectural dot grid fading toward the edges.

Centered-left layout with generous breathing room:
- Top row: sleek minimalist geometric logo icon (orange Rust gear framing a crisp alpine mountain peak) next to bold white wordmark "ViewRS" and a small pill tag "MIT Open Source" (#1E1F20, #8AB4F8 text).
- Large clear headline in #E3E3E3: "Fast, Minimalist Rust + GPUI Image Viewer"
- Clean feature line in #9AA0A6: "~21 MB · 0.12s Launch · Ultra-Long 262K px · OS-Native OCR · AVIF / JXL / SVG / RAW"
- Bottom row of 4 minimal outlined pills (#1E1F20, 1px #2F3133 border): "Windows" · "macOS" · "Linux" · "SignPath Signed"

Right edge accent: a tasteful cropped corner preview of the dark ViewRS app window showing a vibrant high-contrast landscape photo, cleanly masked into the dark canvas.
Ultra-sharp vector-like typography, zero clutter, zero typos.
```

### 中文版（`social-preview-zh.png`，适用于国内平台链接卡片）

```text
Open Graph social preview card, exact 2:1 aspect ratio (1280x640), Gemini matte dark minimalist aesthetic.
Background: matte dark (#131314) with a subtle fine dot grid fading toward the edges.

Centered-left layout with generous breathing room:
- Top row: sleek minimalist geometric app icon (orange gear framing a crisp mountain peak) next to bold white wordmark "ViewRS" and a small pill tag "MIT 开源免费" (#1E1F20, #8AB4F8 text).
- Large clear headline in #E3E3E3 (Noto Sans SC): "极致轻快的 Rust + GPUI 原生看图软件"
- Clean feature line in #9AA0A6: "~21 MB 便携 · 0.12s 秒开 · 262K 超长图 · 原生 OCR · AVIF / JXL / SVG"
- Bottom row of 4 minimal outlined pills (#1E1F20, 1px #2F3133 border): "Windows" · "macOS" · "Linux" · "SignPath 官方签名"

Right edge accent: a tasteful cropped preview of the dark ViewRS app window displaying a crisp high-contrast mountain photograph.
Ultra-sharp Chinese typography, zero clutter, zero typos.
```

---

## 4. 社区发版横版封面（开源中国 / 小众软件 / 公众号，16:9 · `1920×1080`）

对应文件：`docs/promo/oschina-cover.webp`（中文）/ `docs/promo/oschina-cover-en.webp`（英文）

### 中文版（`oschina-cover.webp`）

```text
Editorial tech release cover image, 16:9 aspect ratio (1920x1080), Gemini matte dark editorial style.
Background: matte dark (#131314) with clean horizontal grid division and refined 1px dividers (#2F3133).

Top-left brand tag: orange-blue gear-mountain icon + "ViewRS" + subtle pill badge "开源免费 · 跨平台" (#8AB4F8).
Center-left bold headline in #E3E3E3 (Noto Sans SC, large and punchy):
"告别臃肿弹窗，
原生 Rust 看图新体验"
Sub-headline in #9AA0A6:
"~21 MB 单文件 · Windows 官方代码签名 · 实况文本 OCR · 超长/亿级大图秒开"

Right side: angled clean layered showcase of two ViewRS dark windows:
- Back window: immersive pure-black fullscreen slideshow mode with a minimal matte floating bottom pill bar.
- Front window: crisp ViewRS main viewer showing a sharp architectural photo with an active blue Live Text OCR selection highlight and clean status bar "AVIF · 100%".

Bottom clean 4-column stat strip (#1E1F20 bar, 1px #2F3133 border):
"小 42 倍体积" | "快 2.8 倍启动" | "原生 AVIF & JXL" | "0 广告 0 遥测"

High-end software launch visual, razor-sharp Chinese text, zero visual noise, no watermarks.
```

### English Version（`oschina-cover-en.webp`）

```text
Editorial software release cover image, 16:9 aspect ratio (1920x1080), Gemini matte dark editorial style.
Background: matte dark (#131314) with clean architectural spacing and 1px hairline dividers (#2F3133).

Top-left brand tag: orange-blue gear-mountain icon + "ViewRS" + subtle pill badge "MIT Open Source" (#8AB4F8).
Center-left bold headline in #E3E3E3 (Inter, large and punchy):
"Zero Bloat.
Pure Native Speed."
Sub-headline in #9AA0A6:
"~21 MB Single Binary · SignPath Code-Signed · OS-Native OCR · 262K px Ultra-Long Ready"

Right side: clean layered showcase of two matte dark ViewRS desktop windows:
- Back window: immersive pure-black fullscreen slideshow mode with a minimal matte floating bottom HUD pill.
- Front window: crisp ViewRS main viewer displaying a sharp architectural photograph with an active blue Live Text OCR highlight and slim status bar "AVIF · 100%".

Bottom clean 4-column stat strip (#1E1F20 bar, 1px #2F3133 border):
"42× Smaller" | "2.8× Faster" | "Native AVIF & JXL" | "Zero Ads · Zero Telemetry"

Flagship developer release visual, crystal-clear English typography, zero clutter, no watermarks.
```

---

## 5. 竖版种草海报（小红书 / 酷安 / 移动端分享，3:4 · `1080×1440`）

对应文件：`docs/promo/cover-xhs.webp`（中文）/ `docs/promo/cover-xhs-en.webp`（英文）

### 中文版（`cover-xhs.webp`）

```text
Minimalist tech product poster, 3:4 vertical portrait aspect ratio (1080x1440), Gemini matte dark aesthetic, designed for mobile feed readability.
Background: matte dark (#131314), clean modern card layout, high contrast, zero clutter.

Top section:
- Small top pill badge (#1E1F20, 1px #2F3133 border, #8AB4F8 text): "Rust + GPUI · MIT 免费开源"
- Huge bold title in #E3E3E3 (Noto Sans SC): "ViewRS"
- Punchy tagline in #E3E3E3: "装完就回不去的极简看图神器"
- Sub-line in #9AA0A6: "Windows · macOS · Linux 全平台原生"

Middle section:
A crisp floating dark ViewRS application window mockup displaying a vibrant neon-free golden-hour cityscape photo, with a clean translucent blue Live Text OCR selection box on a billboard in the photo, and slim bottom bar "AVIF · 3840×2160 · 100%".

Bottom section — 2x2 rounded matte feature cards (#1E1F20, 1px #2F3133 border):
1. "~21 MB · 0.12s 秒开" / "体积比系统照片小 42 倍"
2. "超长/亿级大图" / "最高 262,144 px 1:1 锐利"
3. "原生实况 OCR" / "按 O 原位框选复制文字"
4. "纯净零广告" / "SignPath 官方代码签名"

Bottom footer in muted #9AA0A6: "GitHub 搜索 pandaJS404/ViewRS 免费下载"
Clean, authoritative, mobile-friendly typography, zero spelling mistakes, no messy stickers.
```

### English Version（`cover-xhs-en.webp`）

```text
Minimalist tech product poster, 3:4 vertical portrait aspect ratio (1080x1440), Gemini matte dark aesthetic, optimized for mobile social feeds.
Background: matte dark (#131314), clean modern card layout, high legibility, zero clutter.

Top section:
- Small top pill badge (#1E1F20, 1px #2F3133 border, #8AB4F8 text): "Rust + GPUI · MIT Open Source"
- Huge bold title in #E3E3E3 (Inter): "ViewRS"
- Punchy tagline in #E3E3E3: "The Fast Native Image Viewer You'll Actually Love"
- Sub-line in #9AA0A6: "Native on Windows · macOS · Linux"

Middle section:
A crisp floating dark ViewRS desktop window mockup displaying a sharp golden-hour cityscape photograph, featuring an active translucent blue Live Text OCR selection highlight on a street sign, with slim bottom status bar "AVIF · 3840×2160 · 100%".

Bottom section — 2x2 rounded matte feature cards (#1E1F20, 1px #2F3133 border):
1. "~21 MB · 0.12s Launch" / "42× smaller than Win11 Photos"
2. "Ultra-Long & Gigapixel" / "Up to 262,144 px strip-tiled"
3. "OS-Native Live Text" / "Press O to select & copy in place"
4. "Clean & Code-Signed" / "Zero ads · SignPath Signed"

Bottom footer in muted #9AA0A6: "Free on GitHub · pandaJS404/ViewRS"
Sharp, modern editorial typography, zero typos, no visual noise.
```
