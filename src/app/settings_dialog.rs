//! 设置中心框架、文件关联管理、自动更新检查与更新日志弹窗。

use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{
    Context, FontWeight, InteractiveElement, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, div, img, px, rgb, svg,
};

use super::ViewRsApp;
use super::theme::{SettingsTab, ThemeMode, ThemePalette};
use crate::associations;
use crate::metadata::open_map_url;
use crate::settings::{self, AppSettings};
use crate::updater;

impl ViewRsApp {
    /// 若开启了「自动检查更新」，在应用启动 1 分钟后且距上次检查已满 24 小时时静默检查一次。
    pub(super) fn schedule_auto_update_check(&self, cx: &mut Context<Self>) {
        if !self.settings.auto_check_updates || !updater::should_auto_check_now() {
            return;
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_secs(60))
                .await;
            let should_check = this
                .update(cx, |app, _cx| {
                    app.settings.auto_check_updates
                        && app.available_update.is_none()
                        && !app.update_checking
                        && updater::should_auto_check_now()
                })
                .unwrap_or(false);
            if !should_check {
                return;
            }
            updater::record_auto_check_now();
            let result = cx
                .background_executor()
                .spawn(async move { updater::check_for_updates() })
                .await;
            if let Ok(Some(info)) = result {
                let _ = this.update(cx, |app, cx| {
                    if app.settings.auto_check_updates && app.available_update.is_none() {
                        app.available_update = Some(info);
                        cx.notify();
                    }
                });
            }
        })
        .detach();
    }

    pub(super) fn open_about_settings(&mut self, cx: &mut Context<Self>) {
        self.settings_tab = SettingsTab::About;
        self.update_error = None;
        self.open_assoc_dialog(cx);
    }

    pub(super) fn check_updates_manual(&mut self, cx: &mut Context<Self>) {
        self.mark_active();
        if self.update_checking {
            return;
        }
        if self.available_update.is_some() {
            self.open_about_settings(cx);
            return;
        }
        self.update_checking = true;
        self.update_error = None;
        updater::record_auto_check_now();
        let task = cx
            .background_executor()
            .spawn(async move { updater::check_for_updates() });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |app, cx| {
                app.update_checking = false;
                match result {
                    Ok(Some(info)) => {
                        app.available_update = Some(info);
                        app.settings_tab = SettingsTab::About;
                        app.show_assoc_dialog = true;
                        app.clear_toast(cx);
                    }
                    Ok(None) => {
                        app.show_toast(
                            format!("当前已是最新版本（v{}）", updater::CURRENT_VERSION),
                            false,
                            cx,
                        );
                    }
                    Err(err) => {
                        app.show_toast(err, true, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(super) fn open_update_release_page(&mut self, cx: &mut Context<Self>) {
        let url = self
            .available_update
            .as_ref()
            .map_or(updater::RELEASES_PAGE, |u| u.release_url.as_str());
        match open_map_url(url) {
            Ok(()) => self.show_toast("已在浏览器打开下载页", false, cx),
            Err(err) => self.show_toast(err, true, cx),
        }
    }

    pub(super) fn start_update_download(&mut self, cx: &mut Context<Self>) {
        if self.update_downloading {
            return;
        }
        let Some(info) = self.available_update.clone() else {
            return;
        };
        if !info.can_auto_upgrade() {
            self.open_update_release_page(cx);
            return;
        }

        self.update_downloading = true;
        self.update_error = None;
        let progress = Arc::new(updater::DownloadProgress::default());
        self.update_progress = Some(Arc::clone(&progress));
        cx.notify();

        let progress_for_worker = Arc::clone(&progress);
        let task = cx
            .background_executor()
            .spawn(async move { updater::download_and_verify_update(&info, &progress_for_worker) });

        // 定时刷新下载进度条，下载结束后自动退出循环。
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(80))
                    .await;
                let keep_polling = this.update(cx, |app, cx| {
                    if !app.update_downloading {
                        return false;
                    }
                    cx.notify();
                    true
                });
                if !matches!(keep_polling, Ok(true)) {
                    break;
                }
            }
        })
        .detach();

        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |app, cx| match result {
                Ok(installer_path) => {
                    match updater::launch_windows_silent_installer(&installer_path) {
                        Ok(()) => {
                            cx.quit();
                        }
                        Err(err) => {
                            app.update_downloading = false;
                            app.update_progress = None;
                            app.update_error = Some(err);
                            cx.notify();
                        }
                    }
                }
                Err(err) => {
                    app.update_downloading = false;
                    app.update_progress = None;
                    app.update_error = Some(err);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn persist_settings(&mut self) {
        self.settings.dark_theme = self.theme == ThemeMode::Dark;
        self.settings.show_checkerboard = self.show_checkerboard;
        self.settings.show_filmstrip = self.show_filmstrip;
        settings::save_settings(self.settings);
    }

    pub(super) fn reset_settings_to_default(&mut self, cx: &mut Context<Self>) {
        self.settings = AppSettings::default();
        self.theme = ThemeMode::Dark;
        self.show_checkerboard = self.settings.show_checkerboard;
        self.show_filmstrip = self.settings.show_filmstrip;
        settings::save_settings(self.settings);
        self.show_toast("已恢复默认设置", false, cx);
        cx.notify();
    }

    fn ensure_assoc_cache_loaded(&mut self, cx: &mut Context<Self>) {
        if !self.assoc_items.is_empty()
            && self
                .assoc_last_refreshed
                .is_some_and(|t| t.elapsed() < associations::ASSOC_CACHE_TTL)
        {
            return;
        }
        if let Some(cached) = associations::load_cached_associations(associations::ASSOC_CACHE_TTL)
        {
            self.assoc_selected = cached
                .iter()
                .filter(|item| item.registered || item.is_default)
                .map(|item| item.ext.to_owned())
                .collect();
            self.assoc_items = cached;
            self.assoc_last_refreshed = Some(Instant::now());
            return;
        }
        self.refresh_associations(cx);
    }

    pub(super) fn open_assoc_dialog(&mut self, cx: &mut Context<Self>) {
        self.mark_active();
        self.show_print_dialog = false;
        self.show_export_dialog = false;
        self.show_editor_dialog = false;
        self.show_assoc_dialog = true;
        self.assoc_notice = None;
        if self.settings_tab == SettingsTab::Associations {
            self.ensure_assoc_cache_loaded(cx);
        }
        cx.notify();
    }

    pub(super) fn close_assoc_dialog(&mut self, cx: &mut Context<Self>) {
        self.show_assoc_dialog = false;
        cx.notify();
    }

    pub(super) fn refresh_associations(&mut self, cx: &mut Context<Self>) {
        if self.assoc_loading {
            return;
        }
        self.assoc_loading = true;
        cx.notify();

        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { associations::inspect_associations() })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.assoc_loading = false;
                match result {
                    Ok(items) => {
                        associations::save_cached_associations(&items);
                        app.assoc_selected = items
                            .iter()
                            .filter(|item| item.registered || item.is_default)
                            .map(|item| item.ext.to_owned())
                            .collect();
                        app.assoc_items = items;
                        app.assoc_last_refreshed = Some(Instant::now());
                    }
                    Err(err) => {
                        app.show_toast(err, true, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn apply_associations(&mut self, cx: &mut Context<Self>) {
        if self.assoc_applying || self.assoc_loading {
            return;
        }
        self.assoc_applying = true;
        self.assoc_notice = None;
        let selected = self.assoc_selected.clone();
        cx.notify();

        cx.spawn(async move |this, cx| {
            let outcome = cx
                .background_executor()
                .spawn(async move {
                    let report = associations::apply_associations(&selected)?;
                    let refreshed = associations::inspect_associations().ok();
                    Ok::<_, String>((report, refreshed))
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.assoc_applying = false;
                match outcome {
                    Ok((report, refreshed)) => {
                        if let Some(items) = refreshed {
                            associations::save_cached_associations(&items);
                            app.assoc_selected = items
                                .iter()
                                .filter(|item| item.registered || item.is_default)
                                .map(|item| item.ext.to_owned())
                                .collect();
                            app.assoc_items = items;
                            app.assoc_last_refreshed = Some(Instant::now());
                        }
                        let msg = if report.registered_count == 0 {
                            format!("已取消 {} 项格式关联", report.unregistered_count)
                        } else if report.needs_os_confirm_count > 0 {
                            #[cfg(target_os = "windows")]
                            let auto_opened = associations::open_system_default_apps().is_ok();
                            #[cfg(not(target_os = "windows"))]
                            let auto_opened = false;
                            if auto_opened {
                                format!(
                                    "已打开系统设置，请确认 {} 项后点「刷新」",
                                    report.needs_os_confirm_count
                                )
                            } else {
                                format!(
                                    "已生效 {} 项，另有 {} 项需在系统设置中确认",
                                    report.immediate_default_count, report.needs_os_confirm_count
                                )
                            }
                        } else {
                            format!("已将 {} 项设为默认打开", report.immediate_default_count)
                        };
                        app.assoc_notice = Some(msg.clone());
                        app.show_toast(msg, false, cx);
                    }
                    Err(err) => {
                        app.assoc_notice = Some(err.clone());
                        app.show_toast(err, true, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn open_system_default_apps(&mut self, cx: &mut Context<Self>) {
        if let Err(err) = associations::open_system_default_apps() {
            self.show_toast(err, true, cx);
        }
    }

    pub(super) fn render_assoc_dialog(
        &self,
        palette: ThemePalette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let primary_fg = match self.theme {
            ThemeMode::Dark => 0x131314,
            ThemeMode::Light => 0xffffff,
        };
        let overlay_bg = match self.theme {
            ThemeMode::Dark => gpui::rgba(0x000000b0),
            ThemeMode::Light => gpui::rgba(0x00000055),
        };
        let theme_icon = match self.theme {
            ThemeMode::Dark => "icons/moon.svg",
            ThemeMode::Light => "icons/sun.svg",
        };
        let is_dark = self.theme == ThemeMode::Dark;
        let active_tab = self.settings_tab;
        let has_update = self.available_update.is_some();

        let nav_item = |id: &'static str,
                        tab: SettingsTab,
                        icon: &'static str,
                        label: &'static str,
                        show_dot: bool| {
            let selected = active_tab == tab;
            let mut row = div()
                .id(id)
                .h(px(36.0))
                .px_3()
                .rounded_lg()
                .cursor_pointer()
                .bg(rgb(if selected {
                    palette.active_bg
                } else {
                    palette.surface_bg
                }))
                .hover(move |s| s.bg(rgb(palette.hover_bg)))
                .flex()
                .items_center()
                .justify_between()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.settings_tab = tab;
                    if tab == SettingsTab::Associations {
                        this.ensure_assoc_cache_loaded(cx);
                    }
                    cx.notify();
                }))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2p5()
                        .child(svg().path(icon).size(px(15.0)).text_color(rgb(if selected {
                            palette.accent
                        } else {
                            palette.text_muted
                        })))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(if selected {
                                    FontWeight::SEMIBOLD
                                } else {
                                    FontWeight::NORMAL
                                })
                                .text_color(rgb(if selected {
                                    palette.accent
                                } else {
                                    palette.text_primary
                                }))
                                .child(label),
                        ),
                );
            if show_dot {
                row = row.child(
                    div()
                        .w(px(6.0))
                        .h(px(6.0))
                        .rounded_full()
                        .bg(rgb(palette.accent)),
                );
            }
            row
        };

        let sidebar = div()
            .w(px(184.0))
            .flex_shrink_0()
            .h_full()
            .bg(rgb(palette.surface_bg))
            .border_r_1()
            .border_color(rgb(palette.border_color))
            .flex()
            .flex_col()
            .child(
                div()
                    .h(px(52.0))
                    .px_4()
                    .flex()
                    .items_center()
                    .gap_2p5()
                    .child(img("app-icon.png").w(px(18.0)).h(px(18.0)).flex_shrink_0())
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(palette.text_primary))
                            .child("设置"),
                    ),
            )
            .child(
                div()
                    .px_2p5()
                    .py_1()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(nav_item(
                        "settings-tab-appearance",
                        SettingsTab::Appearance,
                        theme_icon,
                        "外观与显示",
                        false,
                    ))
                    .child(nav_item(
                        "settings-tab-browsing",
                        SettingsTab::Browsing,
                        "icons/play.svg",
                        "浏览与播放",
                        false,
                    ))
                    .child(nav_item(
                        "settings-tab-assoc",
                        SettingsTab::Associations,
                        "icons/file-image.svg",
                        "默认应用",
                        false,
                    ))
                    .child(nav_item(
                        "settings-tab-shortcuts",
                        SettingsTab::Shortcuts,
                        "icons/keyboard.svg",
                        "快捷键",
                        false,
                    ))
                    .child(nav_item(
                        "settings-tab-about",
                        SettingsTab::About,
                        "icons/info.svg",
                        "关于与更新",
                        has_update,
                    )),
            )
            .child(
                div()
                    .mt_auto()
                    .px_4()
                    .py_3()
                    .text_xs()
                    .text_color(rgb(palette.text_muted))
                    .child(format!("ViewRS v{}", updater::CURRENT_VERSION)),
            );

        let page_title = match active_tab {
            SettingsTab::Appearance => "外观与显示",
            SettingsTab::Browsing => "浏览与播放",
            SettingsTab::Associations => "默认应用",
            SettingsTab::Shortcuts => "快捷键",
            SettingsTab::About => "关于与更新",
        };

        let content = div()
            .id("settings-scroll-body")
            .flex_1()
            .overflow_y_scroll()
            .px_6()
            .py_5()
            .flex()
            .flex_col()
            .gap_4();

        let content = match active_tab {
            SettingsTab::Appearance => self.render_settings_appearance_tab(
                content, palette, primary_fg, is_dark, theme_icon, cx,
            ),
            SettingsTab::Browsing => {
                self.render_settings_browsing_tab(content, palette, primary_fg, cx)
            }
            SettingsTab::Associations => {
                self.render_settings_assoc_tab(content, palette, primary_fg, cx)
            }
            SettingsTab::Shortcuts => self.render_settings_shortcuts_tab(content, palette),
            SettingsTab::About => {
                self.render_settings_about_tab(content, palette, primary_fg, has_update, cx)
            }
        };

        let right_pane = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .bg(rgb(palette.canvas_bg))
            .flex()
            .flex_col()
            .child(
                div()
                    .h(px(52.0))
                    .px_6()
                    .border_b_1()
                    .border_color(rgb(palette.border_color))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(palette.text_primary))
                            .child(page_title),
                    )
                    .child(
                        div()
                            .id("assoc-close-btn")
                            .w(px(28.0))
                            .h(px(28.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_md()
                            .cursor_pointer()
                            .hover(move |style| style.bg(rgb(palette.hover_bg)))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.close_assoc_dialog(cx);
                            }))
                            .child(
                                svg()
                                    .path("icons/x.svg")
                                    .size(px(14.0))
                                    .text_color(rgb(palette.text_muted)),
                            ),
                    ),
            )
            .child(content);

        let panel = div()
            .id("assoc-dialog-panel")
            .w(px(740.0))
            .h(px(540.0))
            .rounded_xl()
            .bg(rgb(palette.canvas_bg))
            .border_1()
            .border_color(rgb(palette.border_color))
            .overflow_hidden()
            .flex()
            .flex_row()
            .child(sidebar)
            .child(right_pane);

        div()
            .id("assoc-dialog-backdrop")
            .absolute()
            .inset_0()
            .bg(overlay_bg)
            .flex()
            .items_center()
            .justify_center()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(panel)
    }

    pub(super) fn render_whats_new_dialog(
        &self,
        palette: ThemePalette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let primary_fg = match self.theme {
            ThemeMode::Dark => 0x131314,
            ThemeMode::Light => 0xffffff,
        };
        let overlay_bg = match self.theme {
            ThemeMode::Dark => gpui::rgba(0x000000b0),
            ThemeMode::Light => gpui::rgba(0x00000055),
        };
        let notes = updater::current_version_changelog();
        let note_lines = updater::format_notes_for_ui(&notes);
        let mut notes_box = div()
            .id("whats-new-notes-scroll")
            .max_h(px(260.0))
            .overflow_y_scroll()
            .p_3()
            .rounded_lg()
            .bg(rgb(palette.canvas_bg))
            .border_1()
            .border_color(rgb(palette.border_color))
            .flex()
            .flex_col()
            .gap_1p5();
        for (idx, (is_heading, text)) in note_lines.into_iter().enumerate() {
            if is_heading {
                let mut h = div()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(palette.text_primary))
                    .child(text);
                if idx > 0 {
                    h = h.pt_1();
                }
                notes_box = notes_box.child(h);
            } else {
                notes_box = notes_box.child(
                    div()
                        .text_xs()
                        .text_color(rgb(palette.text_muted))
                        .child(text),
                );
            }
        }

        let card = div()
            .id("whats-new-card")
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .w(px(520.0))
            .max_w(px(560.0))
            .rounded_xl()
            .bg(rgb(palette.surface_bg))
            .border_1()
            .border_color(rgb(palette.border_color))
            .px_6()
            .py_5()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_base()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(palette.text_primary))
                            .child(format!("已更新至 v{}", updater::CURRENT_VERSION)),
                    )
                    .child(
                        div()
                            .id("whats-new-close-btn")
                            .w(px(28.0))
                            .h(px(28.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_md()
                            .cursor_pointer()
                            .hover(move |style| style.bg(rgb(palette.hover_bg)))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.show_whats_new = false;
                                cx.notify();
                            }))
                            .child(
                                svg()
                                    .path("icons/x.svg")
                                    .size(px(14.0))
                                    .text_color(rgb(palette.text_muted)),
                            ),
                    ),
            )
            .child(notes_box)
            .child(
                div().flex().items_center().justify_end().pt_1().child(
                    div()
                        .id("whats-new-ok-btn")
                        .h(px(34.0))
                        .px_5()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_lg()
                        .bg(rgb(palette.accent))
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(primary_fg))
                        .cursor_pointer()
                        .hover(move |style| style.opacity(0.9))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.show_whats_new = false;
                            cx.notify();
                        }))
                        .child("知道了"),
                ),
            );

        div()
            .id("whats-new-backdrop")
            .absolute()
            .inset_0()
            .bg(overlay_bg)
            .flex()
            .items_center()
            .justify_center()
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.show_whats_new = false;
                    cx.notify();
                }),
            )
            .child(card)
    }
}
