---
name: viewrs-gpui-motion
description: Design, implement, and review macOS-inspired native motion across ViewRS (Rust + GPUI 0.3.0)—covering discrete canvas zoom, floating chrome auto-hide, frameless spring filmstrip, panels/HUDs, slideshow crossfade, reduced-motion fallback, and strict zero-motion redlines.
---

# ViewRS GPUI Motion Guidelines

## Core Principles
1. **Desktop Restraint First**: Motion exists only to preserve spatial continuity or soften idle transitions—never as decoration.
2. **Interruptible by Default**: Any running transition (discrete zoom, chrome/nav fade, panel reveal, toast fade, filmstrip spring, slideshow crossfade) must retarget or cancel smoothly from its current interpolated value without snapping back.
3. **Zero Stage Layout Thrash**: Never animate properties that shift the main image stage. Keep floating chrome, filmstrip, info drawer, and HUD pills inside `absolute()` overlays (`opacity` plus at most `4–6px` offset; independent `absolute()` overlays like the filmstrip may animate internal sub-pixel slot positions).
4. **Zero Idle Frame Cost**: Drive animations with `window.request_animation_frame()` + `Instant` delta. Snap cleanly to the target and stop requesting frames as soon as delta falls below threshold (`< 0.001` opacity/scale or `< 0.5px`).
5. **Memory Discipline**: Keep ViewRS's low-memory baseline intact. Release `transition_prev` textures (`drop_current_texture_if_replaced`) on the exact frame a crossfade completes or cancels; never drop borrowed `ThumbnailCache` handles.
6. **Respect Reduced Motion**: Check `cx.reduce_motion()` before animating. When enabled, snap discrete zoom, panel/chrome/HUD opacity, and filmstrip position immediately (or cap fade to `<= 80ms`) with zero extra frames.

## Strict Zero-Motion Redlines (Do NOT Animate)
- **Cold Start / First Frame Render**: `0ms` direct render; no window fade-in delay.
- **Trackpad Pinch-to-Zoom & Active Dragging**: `1:1` direct input with zero lag or smoothing filter; immediately cancel any active discrete zoom animation on touch/drag.
- **90° Rotation (GPUI 0.3.0)**: `0ms` instant switch using rotation-aware cache (`Window::paint_image` has no native rotation matrix; never CPU-rotate pixels per frame).
- **Context Menus & High-Frequency Buttons**: Instant open and instant `.hover()` background color change (no per-button hover animation timers or scale bounce).

## Navigation & Slideshow
- **Manual Image Navigation**: Default `TransitionMode::Fade` (`220ms`), user-configurable `None / Fade / Slide / Zoom`. Pair uncached large images with `0ms` thumbnail placeholder + `45ms` rapid-scrub debounce so fast browsing stays synchronized and never stalls background decoding.
- **Slideshow Mode**: Clean opacity crossfade (`220–300ms`, ease-out); any manual next/prev input immediately cancels the active crossfade cleanly. Show a brief translucent play/pause indicator (`~600ms` hold + `~220ms` fade) without waking hidden chrome.

## Canvas, Filmstrip & Panel Motion
- **Discrete Zoom (`Double-Click` / `1:1` / `FitWindow` / `+/-`)**: `160–200ms` strong ease-out (`1 - (1 - t)^4`) interpolating zoom and pan together anchored to the cursor or stage center; immediately interruptible by pinch, scroll, drag, resize, or image switch.
- **Frameless Filmstrip**: Transparent `absolute()` overlay with critically-damped 2nd-order spring (`pos` + `vel`), continuous sub-pixel sliding track, edge fade-in/out, and `rgba` border alpha fade on focus.
- **Panels & HUD Pills**:
  - EXIF info drawer (`I`): `150–180ms` ease-out opacity + subtle `6px` horizontal slide.
  - Toast HUD: enters in `~100ms` (`opacity 0→1`, `4px→0` rise), holds for reading (`~2.8s` info / `~4.5s` error), fades out in `~220ms` before clearing.

## Floating Chrome & Auto-Hide
- **Asymmetric Timing**: Reveal `120–160ms` ease-out; idle delay follows user setting (`隐藏 / 2秒 / 3秒 / 5秒 / 常驻`), while fullscreen defaults to `3s` auto-hide even if windowed mode is set to `常驻`; hide `260–320ms` ease-out.
- **Deadzone & Hover Lock**: Wake auto-hidden chrome/nav buttons only when pointer moves `>= 5px` (accumulated displacement); pause the idle timer while hovering top bar, bottom bar, filmstrip, or nav buttons, while dragging, or while modals/info are open.
- **Hidden Hygiene**: At `opacity <= 0.01`, stop rendering hidden controls so hit-testing is disabled and idle CPU/GPU drops to `0%`.

## Pre-Merge Review Checklist
- [ ] Cold start, trackpad pinch, dragging, and 90° rotation remain `0ms / 1:1` direct?
- [ ] Mid-flight inputs (pinch/scroll/drag during zoom, mouse move during chrome fade, rapid image switching) retarget or cancel smoothly without snapping?
- [ ] Floating chrome, filmstrip, info drawer, and HUDs cause `0px` main-image stage shift and drop idle CPU/GPU to `0%` once settled?
- [ ] `cx.reduce_motion()` cleanly disables/shortens transitions without leaving orphaned animation frames?
- [ ] `transition_prev` textures are released on the exact frame a crossfade ends or cancels?
