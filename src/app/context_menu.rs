//! 画布右键上下文菜单（0ms 瞬出、4 语言适配、自动钳制在窗口可见区域内）。

use std::path::Path;
use std::process::Command;

use gpui::{
    ClickEvent, Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, Pixels, Point, StatefulInteractiveElement, Styled, Window, div, px, rgb, svg,
};

use super::ViewRsApp;
use super::theme::ThemePalette;
use super::widgets::build_tooltip;
use crate::decoder::Rotation;
use crate::i18n::Locale;

type MenuClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static>;

impl ViewRsApp {
    pub(super) fn open_context_menu(&mut self, pos: Point<Pixels>, cx: &mut Context<Self>) {
        self.mark_active();
        self.context_menu_pos = Some(pos);
        cx.notify();
    }

    pub(super) fn close_context_menu(&mut self, cx: &mut Context<Self>) {
        if self.context_menu_pos.take().is_some() {
            cx.notify();
        }
    }

    /// 唤起系统原生的「打开方式」程序选择列表来打开当前图片。
    pub(super) fn open_with_system_chooser(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.mark_active();
        let Some(path) = self.files.get(self.current_index).cloned() else {
            return;
        };

        #[cfg(target_os = "macos")]
        {
            let locale = self.locale();
            let title = locale.pick(
                "选择打开方式",
                "選擇開啟方式",
                "Choose Application",
                "アプリケーションを選択",
            );
            let task = cx.background_executor().spawn(async move {
                rfd::FileDialog::new()
                    .set_title(title)
                    .set_directory("/Applications")
                    .pick_file()
            });
            cx.spawn_in(window, async move |this, cx| {
                let Some(app_path) = task.await else {
                    return;
                };
                let res = Command::new("open")
                    .arg("-a")
                    .arg(&app_path)
                    .arg(&path)
                    .spawn()
                    .map(|_| ())
                    .map_err(|e| e.to_string());
                if let Err(err) = res {
                    let _ = this.update(cx, |app, cx| {
                        let msg = match app.locale() {
                            Locale::ZhCn => format!("打开方式失败：{err}"),
                            Locale::ZhTw => format!("開啟方式失敗：{err}"),
                            Locale::EnUs => format!("Failed to open with app: {err}"),
                            Locale::JaJp => format!("アプリで開けませんでした：{err}"),
                        };
                        app.show_toast(msg, true, cx);
                    });
                }
            })
            .detach();
            return;
        }

        #[cfg(not(target_os = "macos"))]
        {
            let _ = window;
            if let Err(err) = open_with_os_dialog(&path) {
                let msg = match self.locale() {
                    Locale::ZhCn => format!("无法打开系统打开方式列表：{err}"),
                    Locale::ZhTw => format!("無法開啟系統開啟方式清單：{err}"),
                    Locale::EnUs => format!("Failed to open system Open With dialog: {err}"),
                    Locale::JaJp => format!("システムのアプリ選択画面を開けませんでした：{err}"),
                };
                self.show_toast(msg, true, cx);
            }
        }
    }

    fn reveal_current_in_file_manager(&mut self, cx: &mut Context<Self>) {
        self.mark_active();
        let Some(path) = self.files.get(self.current_index).cloned() else {
            return;
        };
        if let Err(err) = reveal_in_file_manager(&path) {
            let msg = match self.locale() {
                Locale::ZhCn => format!("无法打开所在文件夹：{err}"),
                Locale::ZhTw => format!("無法開啟所在資料夾：{err}"),
                Locale::EnUs => format!("Failed to reveal file: {err}"),
                Locale::JaJp => format!("フォルダを開けませんでした：{err}"),
            };
            self.show_toast(msg, true, cx);
        }
    }

    #[allow(clippy::too_many_lines)]
    pub(super) fn render_context_menu(
        &self,
        pos: Point<Pixels>,
        window: &Window,
        palette: ThemePalette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let locale = self.locale();
        let is_fullscreen = window.is_fullscreen();
        let has_image = self.current_image.is_some();

        let menu_w = 232.0_f32;
        let est_h = if has_image { 406.0_f32 } else { 118.0_f32 };
        let vp = window.viewport_size();
        let vw = f32::from(vp.width).max(menu_w + 16.0);
        let vh = f32::from(vp.height).max(est_h + 16.0);
        let left = f32::from(pos.x).clamp(8.0, (vw - menu_w - 8.0).max(8.0));
        let top = f32::from(pos.y).clamp(8.0, (vh - est_h - 8.0).max(8.0));

        let divider = || div().h(px(1.0)).my_1().mx_2().bg(rgb(palette.border_color));

        let menu_item = |id: &'static str,
                         icon: &'static str,
                         label: &'static str,
                         shortcut: &'static str,
                         danger: bool,
                         on_click: MenuClickHandler| {
            let fg = if danger {
                0xe57373
            } else {
                palette.text_primary
            };
            let icon_fg = if danger { 0xe57373 } else { palette.text_muted };
            let mut row = div()
                .id(id)
                .h(px(30.0))
                .mx_1p5()
                .px_2p5()
                .rounded_md()
                .cursor_pointer()
                .hover(move |s| s.bg(rgb(palette.hover_bg)))
                .flex()
                .items_center()
                .justify_between()
                .gap_3()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(on_click)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2p5()
                        .min_w_0()
                        .child(svg().path(icon).size(px(14.0)).text_color(rgb(icon_fg)))
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(fg))
                                .whitespace_nowrap()
                                .truncate()
                                .child(label),
                        ),
                );
            if !shortcut.is_empty() {
                row = row.child(
                    div()
                        .text_xs()
                        .text_color(rgb(palette.text_muted))
                        .flex_shrink_0()
                        .child(shortcut),
                );
            }
            row
        };

        #[cfg(target_os = "macos")]
        let (k_open, k_open_dir, k_edit, k_ext, k_export, k_print, k_trash, k_settings) =
            ("⌘O", "⇧⌘O", "⌘E", "⌥E", "⌘S", "⌘P", "⌫", "⌘,");
        #[cfg(not(target_os = "macos"))]
        let (k_open, k_open_dir, k_edit, k_ext, k_export, k_print, k_trash, k_settings) = (
            "Ctrl+O",
            "Ctrl+Shift+O",
            "Ctrl+E",
            "Alt+E",
            "Ctrl+S",
            "Ctrl+P",
            "Del",
            "Ctrl+,",
        );
        #[cfg(target_os = "macos")]
        let copy_tip = locale.pick(
            "复制图片 (⌘C)",
            "複製圖片 (⌘C)",
            "Copy Image (⌘C)",
            "画像をコピー (⌘C)",
        );
        #[cfg(not(target_os = "macos"))]
        let copy_tip = locale.pick(
            "复制图片 (Ctrl+C)",
            "複製圖片 (Ctrl+C)",
            "Copy Image (Ctrl+C)",
            "画像をコピー (Ctrl+C)",
        );
        let theme = self.theme;
        let quick_icon_btn = |id: &'static str,
                              icon: &'static str,
                              tip: &'static str,
                              on_click: MenuClickHandler| {
            div()
                .id(id)
                .tooltip(build_tooltip(tip, theme))
                .flex_1()
                .h(px(32.0))
                .rounded_md()
                .cursor_pointer()
                .hover(move |s| s.bg(rgb(palette.hover_bg)))
                .flex()
                .items_center()
                .justify_center()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(on_click)
                .child(
                    svg()
                        .path(icon)
                        .size(px(15.0))
                        .text_color(rgb(palette.text_primary)),
                )
        };

        let mut panel = div()
            .id("context-menu-panel")
            .absolute()
            .left(px(left))
            .top(px(top))
            .w(px(menu_w))
            .py_1p5()
            .rounded_xl()
            .bg(rgb(palette.surface_bg))
            .border_1()
            .border_color(rgb(palette.border_color))
            .shadow_lg()
            .flex()
            .flex_col()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .on_scroll(|_, _, cx| cx.stop_propagation());

        if has_image {
            let frameless_label = if self.frameless_fit_mode {
                locale.pick(
                    "退出贴图模式",
                    "退出貼圖模式",
                    "Exit Frameless",
                    "枠なし終了",
                )
            } else {
                locale.pick(
                    "无边框贴图",
                    "無邊框貼圖",
                    "Frameless Fit",
                    "枠なしフィット",
                )
            };
            let full_label = if is_fullscreen {
                locale.pick(
                    "退出全屏",
                    "退出全螢幕",
                    "Exit Fullscreen",
                    "フルスクリーン終了",
                )
            } else {
                locale.pick("全屏", "全螢幕", "Fullscreen", "フルスクリーン")
            };
            #[cfg(target_os = "macos")]
            let reveal_label = locale.pick(
                "在访达中显示",
                "在 Finder 中顯示",
                "Reveal in Finder",
                "Finder で表示",
            );
            #[cfg(target_os = "windows")]
            let reveal_label = locale.pick(
                "在资源管理器中显示",
                "在檔案總管中顯示",
                "Show in Explorer",
                "エクスプローラーで表示",
            );
            #[cfg(not(any(target_os = "macos", target_os = "windows")))]
            let reveal_label = locale.pick(
                "在文件管理器中显示",
                "在檔案管理員中顯示",
                "Show in Folder",
                "フォルダで表示",
            );

            let quick_bar = div()
                .mx_1p5()
                .px_0p5()
                .flex()
                .items_center()
                .gap_1()
                .child(quick_icon_btn(
                    "ctx-quick-copy",
                    "icons/copy.svg",
                    copy_tip,
                    Box::new(cx.listener(|this, _, _, cx| {
                        this.close_context_menu(cx);
                        this.copy_current_to_clipboard(cx);
                    })),
                ))
                .child(quick_icon_btn(
                    "ctx-quick-rot-ccw",
                    "icons/rotate-ccw.svg",
                    locale.pick(
                        "逆时针旋转 90° (Shift+R)",
                        "逆時針旋轉 90° (Shift+R)",
                        "Rotate Left 90° (Shift+R)",
                        "左に90°回転 (Shift+R)",
                    ),
                    Box::new(cx.listener(|this, _, w, cx| {
                        this.close_context_menu(cx);
                        this.rotate_current(Rotation::Ccw90, w, cx);
                    })),
                ))
                .child(quick_icon_btn(
                    "ctx-quick-rot-cw",
                    "icons/rotate-cw.svg",
                    locale.pick(
                        "顺时针旋转 90° (R)",
                        "順時針旋轉 90° (R)",
                        "Rotate Right 90° (R)",
                        "右に90°回転 (R)",
                    ),
                    Box::new(cx.listener(|this, _, w, cx| {
                        this.close_context_menu(cx);
                        this.rotate_current(Rotation::Cw90, w, cx);
                    })),
                ))
                .child(quick_icon_btn(
                    "ctx-quick-fit",
                    "icons/actual-size.svg",
                    locale.pick(
                        "切换适应 / 1:1 (1 / 2)",
                        "切換適應 / 1:1 (1 / 2)",
                        "Toggle Fit / 1:1 (1 / 2)",
                        "フィット / 1:1 切替 (1 / 2)",
                    ),
                    Box::new(cx.listener(|this, _, w, cx| {
                        this.close_context_menu(cx);
                        if this.viewport.mode() == crate::viewer::FitMode::ActualSize {
                            this.set_fit_window(w, cx);
                        } else {
                            this.set_actual_size(w, cx);
                        }
                    })),
                ));

            panel = panel
                .child(quick_bar)
                .child(divider())
                .child(menu_item(
                    "ctx-frameless",
                    "icons/pin.svg",
                    frameless_label,
                    "3",
                    false,
                    Box::new(cx.listener(|this, _, w, cx| {
                        this.close_context_menu(cx);
                        this.toggle_frameless_fit(w, cx);
                    })),
                ))
                .child(menu_item(
                    "ctx-fullscreen",
                    if is_fullscreen {
                        "icons/minimize.svg"
                    } else {
                        "icons/maximize.svg"
                    },
                    full_label,
                    "F11",
                    false,
                    Box::new(cx.listener(|this, _, w, cx| {
                        this.close_context_menu(cx);
                        this.mark_active();
                        w.toggle_fullscreen();
                        cx.notify();
                    })),
                ))
                .child(divider())
                .child(menu_item(
                    "ctx-info",
                    "icons/info.svg",
                    locale.pick("图片信息", "圖片資訊", "Image Info", "画像情報"),
                    "I",
                    false,
                    Box::new(cx.listener(|this, _, _, cx| {
                        this.close_context_menu(cx);
                        this.show_info = !this.show_info;
                        if this.show_info {
                            this.ensure_metadata_details_loaded();
                        }
                        cx.notify();
                    })),
                ))
                .child(menu_item(
                    "ctx-edit",
                    "icons/crop.svg",
                    locale.pick("编辑…", "編輯…", "Edit…", "編集…"),
                    k_edit,
                    false,
                    Box::new(cx.listener(|this, _, _, cx| {
                        this.close_context_menu(cx);
                        this.open_editor_dialog(cx);
                    })),
                ))
                .child(menu_item(
                    "ctx-external-open",
                    "icons/play.svg",
                    locale.pick("打开方式…", "開啟方式…", "Open With…", "別のアプリで開く…"),
                    k_ext,
                    false,
                    Box::new(cx.listener(|this, _, w, cx| {
                        this.close_context_menu(cx);
                        this.open_with_system_chooser(w, cx);
                    })),
                ))
                .child(menu_item(
                    "ctx-export",
                    "icons/convert.svg",
                    locale.pick("转换格式…", "轉換格式…", "Convert / Export…", "形式変換…"),
                    k_export,
                    false,
                    Box::new(cx.listener(|this, _, _, cx| {
                        this.close_context_menu(cx);
                        this.open_export_dialog(false, cx);
                    })),
                ))
                .child(menu_item(
                    "ctx-print",
                    "icons/printer.svg",
                    locale.pick("打印…", "列印…", "Print…", "印刷…"),
                    k_print,
                    false,
                    Box::new(cx.listener(|this, _, w, cx| {
                        this.close_context_menu(cx);
                        this.print_current(w, cx);
                    })),
                ))
                .child(divider())
                .child(menu_item(
                    "ctx-reveal",
                    "icons/folder.svg",
                    reveal_label,
                    "",
                    false,
                    Box::new(cx.listener(|this, _, _, cx| {
                        this.close_context_menu(cx);
                        this.reveal_current_in_file_manager(cx);
                    })),
                ))
                .child(menu_item(
                    "ctx-rename",
                    "icons/file-image.svg",
                    locale.pick("重命名…", "重新命名…", "Rename…", "名前を変更…"),
                    "F2",
                    false,
                    Box::new(cx.listener(|this, _, w, cx| {
                        this.close_context_menu(cx);
                        this.open_rename_dialog(w, cx);
                    })),
                ))
                .child(menu_item(
                    "ctx-trash",
                    "icons/trash-2.svg",
                    locale.pick(
                        "移入回收站",
                        "移至資源回收筒",
                        "Move to Trash",
                        "ゴミ箱へ移動",
                    ),
                    k_trash,
                    true,
                    Box::new(cx.listener(|this, _, _, cx| {
                        this.close_context_menu(cx);
                        this.trash_current(cx);
                    })),
                ))
                .child(divider())
                .child(menu_item(
                    "ctx-settings",
                    "icons/settings.svg",
                    locale.pick("设置…", "設定…", "Settings…", "設定…"),
                    k_settings,
                    false,
                    Box::new(cx.listener(|this, _, _, cx| {
                        this.close_context_menu(cx);
                        this.open_assoc_dialog(cx);
                    })),
                ));
        } else {
            panel = panel
                .child(menu_item(
                    "ctx-open",
                    "icons/file-image.svg",
                    locale.pick("打开图片…", "開啟圖片…", "Open Image…", "画像を開く…"),
                    k_open,
                    false,
                    Box::new(cx.listener(|this, _, w, cx| {
                        this.close_context_menu(cx);
                        this.open_file_dialog(w, cx);
                    })),
                ))
                .child(menu_item(
                    "ctx-open-dir",
                    "icons/folder.svg",
                    locale.pick(
                        "打开文件夹…",
                        "開啟資料夾…",
                        "Open Folder…",
                        "フォルダを開く…",
                    ),
                    k_open_dir,
                    false,
                    Box::new(cx.listener(|this, _, w, cx| {
                        this.close_context_menu(cx);
                        this.open_folder_dialog(w, cx);
                    })),
                ))
                .child(divider())
                .child(menu_item(
                    "ctx-settings",
                    "icons/settings.svg",
                    locale.pick("设置…", "設定…", "Settings…", "設定…"),
                    k_settings,
                    false,
                    Box::new(cx.listener(|this, _, _, cx| {
                        this.close_context_menu(cx);
                        this.open_assoc_dialog(cx);
                    })),
                ));
        }

        div()
            .id("context-menu-backdrop")
            .absolute()
            .inset_0()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    cx.stop_propagation();
                    this.close_context_menu(cx);
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    this.open_context_menu(event.position, cx);
                }),
            )
            .child(panel)
    }
}

/// 调用操作系统原生「打开方式」程序列表（Windows `OpenAs_RunDLL`，零 `unsafe`）。
#[cfg(not(target_os = "macos"))]
fn open_with_os_dialog(file: &Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;

        let raw_path = file.to_string_lossy();
        let clean_path = raw_path.strip_prefix(r"\\?\").unwrap_or(&raw_path);
        Command::new("rundll32.exe")
            .arg("shell32.dll,OpenAs_RunDLL")
            .raw_arg(clean_path)
            .spawn()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        Command::new("xdg-open")
            .arg(file)
            .spawn()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}

/// 在系统文件管理器中定位并选中指定文件（零 `unsafe`、无 shell 拼接）。
fn reveal_in_file_manager(path: &Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let mut arg = std::ffi::OsString::from("/select,");
        arg.push(path.as_os_str());
        Command::new("explorer.exe")
            .arg(arg)
            .spawn()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg("-R")
            .arg(path)
            .spawn()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let target = path.parent().unwrap_or(path);
        Command::new("xdg-open")
            .arg(target)
            .spawn()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}
