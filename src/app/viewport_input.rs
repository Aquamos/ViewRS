//! 视口缩放/适应、无边框贴合置顶模式、键鼠手势输入与窗口置顶控制。

use std::sync::Arc;

use gpui::{
    Context, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PinchEvent, ScrollDelta, ScrollEvent,
    Window, px,
};

use super::ViewRsApp;
use super::theme::TOP_BAR_HEIGHT;
use crate::decoder::{self, Rotation};
use crate::settings::WheelAction;
use crate::viewer::{FitMode, Viewport};

impl ViewRsApp {
    /// 当画面物理渲染尺寸超过 `2048px` 显示代理纹理时（放大、1:1、或 Retina 高分屏浏览超大图），
    /// 在后台异步解码完整原图（上限 16384px）并原地无缝替换，切走后即释放以保持极低常驻内存。
    pub(super) fn maybe_upgrade_proxy_to_full(&mut self, window: &Window, cx: &mut Context<Self>) {
        let Some(image) = self.current_image.as_ref() else {
            return;
        };
        if !image.is_proxy {
            return;
        }
        let generation = self.load_generation;
        if self.full_res_loading_gen == Some(generation) {
            return;
        }
        let scale_factor = window.scale_factor().max(1.0);
        let rendered_phys_longest =
            (image.orig_width.max(image.orig_height) as f32) * self.viewport.zoom() * scale_factor;
        let proxy_longest = image.width.max(image.height) as f32;
        if rendered_phys_longest <= proxy_longest * 1.15 {
            return;
        }
        let Some(path) = self.files.get(self.current_index).cloned() else {
            return;
        };
        let turns = self.rotation_turns;
        self.full_res_loading_gen = Some(generation);

        let task = cx.background_executor().spawn(async move {
            let mut full = decoder::decode_file_for_display_full(&path)?;
            for _ in 0..(turns % 4) {
                full = full.rotated(Rotation::Cw90);
            }
            Ok::<_, decoder::DecodeError>(Arc::new(full))
        });

        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |app, cx| {
                if app.load_generation != generation || app.rotation_turns != turns {
                    if let Ok(stale) = result {
                        Self::drop_decoded_textures(&stale, cx);
                    }
                    return;
                }
                app.full_res_loading_gen = None;
                if let Ok(full) = result {
                    let old = app.current_image.replace(full);
                    app.drop_current_texture_if_replaced(old, app.current_image.as_ref(), cx);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn enter_frameless_fit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.mark_active();
        let Some(image) = self.current_image.as_ref() else {
            return;
        };
        let (orig_w, orig_h) = (image.orig_width as f32, image.orig_height as f32);
        if window.is_fullscreen() {
            window.toggle_fullscreen();
        }
        #[cfg(target_os = "windows")]
        if window.is_maximized() {
            // GPUI 0.3.0 的 Windows zoom_window() 固定调用 SW_MAXIMIZE，不会还原最大化窗口。
            self.show_toast("请先还原最大化窗口后再进入无边框贴图", false, cx);
            return;
        }
        #[cfg(not(target_os = "windows"))]
        if window.is_maximized() {
            window.zoom_window();
        }
        let cur_size = window.viewport_size();
        let (win_w, win_h) = (
            f32::from(cur_size.width).max(1.0),
            f32::from(cur_size.height).max(1.0),
        );
        if !self.frameless_fit_mode {
            self.pre_frameless_size = Some((win_w, win_h));
        }
        let (budget_w, budget_h) = self.pre_frameless_size.unwrap_or((win_w, win_h));
        let (target_w, target_h) =
            Viewport::frameless_window_size(orig_w, orig_h, budget_w, budget_h);
        self.frameless_fit_mode = true;
        self.pending_frameless_resize = false;
        self.show_info = false;
        window.resize(gpui::size(px(target_w), px(target_h)));
        self.viewport_size = (target_w, target_h);
        self.viewport.reset_fit(orig_w, orig_h, target_w, target_h);
        self.maybe_upgrade_proxy_to_full(window, cx);
        self.show_toast("无边框贴图模式 · 拖动画面移动，按 Esc 退出", true, cx);
        cx.notify();
    }

    fn exit_frameless_fit(&mut self, window: &mut Window, show_hint: bool, cx: &mut Context<Self>) {
        if !self.frameless_fit_mode {
            return;
        }
        self.frameless_fit_mode = false;
        self.pending_frameless_resize = false;
        if let Some((prev_w, prev_h)) = self.pre_frameless_size.take() {
            window.resize(gpui::size(px(prev_w), px(prev_h)));
            let bottom_inset = self.bottom_stage_inset(window.is_fullscreen());
            let top_inset = if self.chrome_is_overlay(window.is_fullscreen()) {
                0.0
            } else {
                TOP_BAR_HEIGHT
            };
            self.viewport_size = (
                prev_w.max(1.0),
                (prev_h - top_inset - bottom_inset).max(1.0),
            );
        } else {
            self.viewport_size = self.stage_size(window);
        }
        if let Some(image) = self.current_image.as_ref() {
            self.viewport.reset_fit(
                image.orig_width as f32,
                image.orig_height as f32,
                self.viewport_size.0,
                self.viewport_size.1,
            );
        }
        if show_hint {
            self.show_toast("已退出无边框贴图模式", false, cx);
        }
        cx.notify();
    }

    pub(super) fn toggle_frameless_fit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.frameless_fit_mode {
            self.exit_frameless_fit(window, true, cx);
        } else {
            self.enter_frameless_fit(window, cx);
        }
    }

    pub(super) fn set_fit_window(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.mark_active();
        if self.frameless_fit_mode {
            self.exit_frameless_fit(window, false, cx);
            return;
        }
        self.viewport_size = self.stage_size(window);
        let Some(image) = self.current_image.as_ref() else {
            return;
        };
        self.viewport.reset_fit(
            image.orig_width as f32,
            image.orig_height as f32,
            self.viewport_size.0,
            self.viewport_size.1,
        );
        cx.notify();
    }

    pub(super) fn set_actual_size(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.mark_active();
        if self.frameless_fit_mode {
            self.exit_frameless_fit(window, false, cx);
        }
        self.viewport_size = self.stage_size(window);
        let Some(image) = self.current_image.as_ref() else {
            return;
        };
        let (orig_w, orig_h) = (image.orig_width as f32, image.orig_height as f32);
        self.viewport
            .reset_fit(orig_w, orig_h, self.viewport_size.0, self.viewport_size.1);
        self.viewport.toggle_fit_or_actual(
            orig_w,
            orig_h,
            self.viewport_size.0,
            self.viewport_size.1,
        );
        self.maybe_upgrade_proxy_to_full(window, cx);
        cx.notify();
    }

    pub(super) fn toggle_fit_actual(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.mark_active();
        if self.frameless_fit_mode {
            self.exit_frameless_fit(window, true, cx);
            return;
        }
        self.viewport_size = self.stage_size(window);
        let Some(image) = self.current_image.as_ref() else {
            return;
        };
        match self.viewport.mode() {
            FitMode::ActualSize => {
                self.enter_frameless_fit(window, cx);
                return;
            }
            FitMode::Manual => {
                self.viewport.reset_fit(
                    image.orig_width as f32,
                    image.orig_height as f32,
                    self.viewport_size.0,
                    self.viewport_size.1,
                );
                self.show_toast("适应窗口", false, cx);
                cx.notify();
                return;
            }
            FitMode::FitWindow => {}
        }
        self.viewport.toggle_fit_or_actual(
            image.orig_width as f32,
            image.orig_height as f32,
            self.viewport_size.0,
            self.viewport_size.1,
        );
        self.maybe_upgrade_proxy_to_full(window, cx);
        self.show_toast("实际尺寸 1:1（再点进入无边框贴图）", false, cx);
        cx.notify();
    }

    fn toggle_fit_actual_two_state(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.mark_active();
        self.viewport_size = self.stage_size(window);
        let Some(image) = self.current_image.as_ref() else {
            return;
        };
        self.viewport.toggle_fit_or_actual(
            image.orig_width as f32,
            image.orig_height as f32,
            self.viewport_size.0,
            self.viewport_size.1,
        );
        self.maybe_upgrade_proxy_to_full(window, cx);
        cx.notify();
    }

    pub(super) fn zoom_center(&mut self, factor: f32, window: &Window, cx: &mut Context<Self>) {
        self.mark_active();
        self.viewport_size = self.stage_size(window);
        let Some(image) = self.current_image.as_ref() else {
            return;
        };
        let (view_w, view_h) = self.viewport_size;
        self.viewport.zoom_at(
            factor,
            view_w * 0.5,
            view_h * 0.5,
            image.orig_width as f32,
            image.orig_height as f32,
            view_w,
            view_h,
        );
        self.maybe_upgrade_proxy_to_full(window, cx);
        cx.notify();
    }

    /// Esc 优先级：退出幻灯片 → 关闭打印弹窗 → 退出全屏 → 关闭信息浮层 → 关闭提示。
    pub(super) fn handle_escape(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.mark_active();
        if self.slideshow_active {
            self.slideshow_active = false;
            self.slideshow_generation = self.slideshow_generation.wrapping_add(1);
            self.show_toast("已退出幻灯片播放", false, cx);
            return;
        }
        if self.show_print_dialog {
            self.close_print_dialog(cx);
            return;
        }
        if self.show_export_dialog {
            self.close_export_dialog(cx);
            return;
        }
        if self.show_editor_dialog {
            self.close_editor_dialog(cx);
            return;
        }
        if self.show_whats_new {
            self.show_whats_new = false;
            cx.notify();
            return;
        }
        if self.show_rename_dialog {
            self.close_rename_dialog(window, cx);
            return;
        }
        if self.show_trash_confirm {
            self.close_trash_confirm(cx);
            return;
        }
        if self.show_assoc_dialog {
            self.close_assoc_dialog(cx);
            return;
        }
        if self.frameless_fit_mode {
            self.exit_frameless_fit(window, true, cx);
            return;
        }
        if window.is_fullscreen() {
            self.mark_active();
            window.toggle_fullscreen();
            cx.notify();
            return;
        }
        if self.show_info {
            self.show_info = false;
            cx.notify();
            return;
        }
        if self.settings.toolbar_disabled() {
            self.settings.toolbar_hide_secs = 0;
            self.chrome_visible = true;
            self.peeking_top_bar = false;
            self.persist_settings();
            self.show_toast("已恢复显示工具栏", false, cx);
            cx.notify();
            return;
        }
        if self.toast.is_some() {
            self.clear_toast(cx);
        }
    }

    pub(super) fn has_modal_dialog(&self) -> bool {
        self.show_print_dialog
            || self.show_whats_new
            || self.show_export_dialog
            || self.show_editor_dialog
            || self.show_assoc_dialog
            || self.show_trash_confirm
            || self.show_rename_dialog
    }

    pub(super) fn on_pinch(
        &mut self,
        event: &PinchEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.mark_active();
        if self.has_modal_dialog() || event.delta.abs() < f32::EPSILON {
            return;
        }
        let Some(image) = self.current_image.as_ref() else {
            return;
        };
        let stage_top = if self.chrome_is_overlay(window.is_fullscreen()) {
            0.0
        } else {
            TOP_BAR_HEIGHT
        };
        self.viewport_size = self.stage_size(window);
        let factor = (1.0 + event.delta).clamp(0.5, 2.0);
        let stage_cursor_y =
            (f32::from(event.position.y) - stage_top).clamp(0.0, self.viewport_size.1);
        self.viewport.zoom_at(
            factor,
            f32::from(event.position.x),
            stage_cursor_y,
            image.orig_width as f32,
            image.orig_height as f32,
            self.viewport_size.0,
            self.viewport_size.1,
        );
        self.maybe_upgrade_proxy_to_full(window, cx);
        cx.notify();
    }

    pub(super) fn on_scroll(
        &mut self,
        event: &ScrollEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.mark_active();
        if self.has_modal_dialog() {
            return;
        }
        let Some(image) = self.current_image.as_ref() else {
            return;
        };
        let stage_top = if self.chrome_is_overlay(window.is_fullscreen()) {
            0.0
        } else {
            TOP_BAR_HEIGHT
        };
        self.viewport_size = self.stage_size(window);
        let (is_pixels, raw_y) = match event.delta {
            ScrollDelta::Lines(point) => (false, point.y),
            ScrollDelta::Pixels(point) => (true, f32::from(point.y)),
        };
        if raw_y.abs() < f32::EPSILON {
            return;
        }
        let ctrl_or_cmd = if cfg!(target_os = "macos") {
            event.modifiers.platform
        } else {
            event.modifiers.control
        };
        let should_navigate = match self.settings.wheel_action {
            WheelAction::Zoom => ctrl_or_cmd,
            WheelAction::Navigate => !ctrl_or_cmd,
        };
        if should_navigate {
            if is_pixels {
                self.wheel_flip_accum += raw_y;
                if self.wheel_flip_accum.abs() < 48.0 {
                    return;
                }
                let dir = if self.wheel_flip_accum > 0.0 { -1 } else { 1 };
                self.wheel_flip_accum = 0.0;
                self.step_image(dir, cx);
            } else if raw_y > 0.0 {
                self.step_image(-1, cx);
            } else {
                self.step_image(1, cx);
            }
            return;
        }
        self.wheel_flip_accum = 0.0;
        let step = self.settings.wheel_zoom_factor();
        let factor = if is_pixels {
            step.powf((raw_y / 48.0).clamp(-3.0, 3.0))
        } else if raw_y > 0.0 {
            step
        } else {
            1.0 / step
        };
        let stage_cursor_y =
            (f32::from(event.position.y) - stage_top).clamp(0.0, self.viewport_size.1);
        self.viewport.zoom_at(
            factor,
            f32::from(event.position.x),
            stage_cursor_y,
            image.orig_width as f32,
            image.orig_height as f32,
            self.viewport_size.0,
            self.viewport_size.1,
        );
        self.maybe_upgrade_proxy_to_full(window, cx);
        cx.notify();
    }

    pub(super) fn toggle_always_on_top(&mut self, cx: &mut Context<Self>) {
        self.mark_active();
        let target = !self.always_on_top;
        self.always_on_top = target;
        cx.notify();

        let task = cx
            .background_executor()
            .spawn(async move { apply_window_always_on_top(target) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |app, cx| match result {
                Ok(()) => {
                    let msg = if target {
                        "已置顶窗口"
                    } else {
                        "已取消窗口置顶"
                    };
                    app.show_toast(msg, false, cx);
                }
                Err(err) => {
                    app.always_on_top = !target;
                    app.show_toast(err, true, cx);
                }
            });
        })
        .detach();
    }

    pub(super) fn canvas_window_drag_active(&self) -> bool {
        let drag_mode =
            self.frameless_fit_mode || (self.settings.toolbar_disabled() && !self.peeking_top_bar);
        drag_mode
            && !self.has_modal_dialog()
            && self.current_image.as_ref().is_some_and(|img| {
                let draw_w = img.orig_width as f32 * self.viewport.zoom();
                let draw_h = img.orig_height as f32 * self.viewport.zoom();
                draw_w <= self.viewport_size.0 + 1.0 && draw_h <= self.viewport_size.1 + 1.0
            })
    }

    pub(super) fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.mark_active();
        if self.has_modal_dialog() {
            return;
        }
        if self.should_show_chrome() && f32::from(event.position.y) < TOP_BAR_HEIGHT {
            return;
        }
        if self.show_info {
            self.show_info = false;
            cx.notify();
        }
        if event.click_count >= 2 && self.current_image.is_some() {
            if self.canvas_window_drag_active() {
                cx.stop_propagation();
            }
            if self.frameless_fit_mode {
                self.exit_frameless_fit(window, true, cx);
            } else {
                self.toggle_fit_actual_two_state(window, cx);
            }
            return;
        }
        if self.canvas_window_drag_active() {
            // 不消费按下事件，交由系统原生 WindowControlArea::Drag (HTCAPTION) 流畅拖动窗口。
            return;
        }
        if self.current_image.is_some() {
            self.is_dragging = true;
            self.last_mouse_pos = Some(event.position);
            cx.notify();
        }
    }

    pub(super) fn on_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let was_hidden = !self.chrome_visible;
        let mut peek_changed = false;
        let mouse_y = f32::from(event.position.y);
        if self.settings.toolbar_disabled() && !self.frameless_fit_mode && !self.has_modal_dialog()
        {
            let next_peek = if self.peeking_top_bar {
                mouse_y <= TOP_BAR_HEIGHT + 8.0
            } else {
                mouse_y <= 22.0
            };
            if next_peek != self.peeking_top_bar {
                self.peeking_top_bar = next_peek;
                peek_changed = true;
            }
        } else if self.peeking_top_bar {
            self.peeking_top_bar = false;
            peek_changed = true;
        }
        self.mark_active();
        if !self.has_modal_dialog() {
            self.wake_chrome(cx);
            self.wake_nav_buttons(cx);
        }
        if self.is_dragging
            && let (Some(prev), Some(image)) = (self.last_mouse_pos, self.current_image.as_ref())
        {
            let dx = f32::from(event.position.x - prev.x);
            let dy = f32::from(event.position.y - prev.y);
            self.viewport.pan_by(
                dx,
                dy,
                image.orig_width as f32,
                image.orig_height as f32,
                self.viewport_size.0,
                self.viewport_size.1,
            );
            self.last_mouse_pos = Some(event.position);
            cx.notify();
            return;
        }
        self.last_mouse_pos = Some(event.position);
        if was_hidden || peek_changed {
            cx.notify();
        }
    }

    pub(super) fn on_mouse_up(
        &mut self,
        _event: &MouseUpEvent,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) {
        self.is_dragging = false;
        self.last_mouse_pos = None;
    }
}

/// 切换当前 ViewRS 窗口的置顶状态（零 `unsafe`，Windows 原生 `SetWindowPos` / Linux `wmctrl`）。
fn apply_window_always_on_top(enabled: bool) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        use std::process::Command;

        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let script = r#"
$pidVal = [int]$env:VIEWRS_PID
$topmost = $env:VIEWRS_TOPMOST -eq '1'
$hwnd = (Get-Process -Id $pidVal -ErrorAction Stop).MainWindowHandle
if ($hwnd -eq [System.IntPtr]::Zero) { throw '未找到主窗口句柄' }
Add-Type -Namespace ViewRsWin -Name TopmostApi -MemberDefinition '[System.Runtime.InteropServices.DllImport("user32.dll", SetLastError=true)] public static extern bool SetWindowPos(System.IntPtr hWnd, System.IntPtr hWndInsertAfter, int X, int Y, int cx, int cy, uint uFlags);' -ErrorAction SilentlyContinue
$after = if ($topmost) { [System.IntPtr]::new(-1) } else { [System.IntPtr]::new(-2) }
$ok = [ViewRsWin.TopmostApi]::SetWindowPos($hwnd, $after, 0, 0, 0, 0, 0x0013)
if (-not $ok) { throw 'SetWindowPos 调用失败' }
"#;
        let output = Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                script,
            ])
            .env("VIEWRS_PID", std::process::id().to_string())
            .env("VIEWRS_TOPMOST", if enabled { "1" } else { "0" })
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|err| format!("窗口置顶调用失败：{err}"))?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let msg = stderr
                .lines()
                .map(str::trim)
                .find(|l| !l.is_empty())
                .unwrap_or("切换窗口置顶失败");
            return Err(format!("窗口置顶失败：{msg}"));
        }
        Ok(())
    }
    #[cfg(target_os = "linux")]
    {
        use std::process::Command;
        let action = if enabled { "add,above" } else { "remove,above" };
        let output = Command::new("wmctrl")
            .args(["-r", ":ACTIVE:", "-b", action])
            .output()
            .map_err(|_| "Linux 窗口置顶需要安装 wmctrl（仅 X11）".to_owned())?;
        if !output.status.success() {
            return Err("当前桌面环境暂不支持窗口置顶".to_owned());
        }
        Ok(())
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        let _ = enabled;
        Err("当前系统暂不支持窗口置顶".to_owned())
    }
}
