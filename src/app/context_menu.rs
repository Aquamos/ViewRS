//! 画布右键上下文菜单（0ms 瞬出、4 语言适配、自动钳制在窗口可见区域内）。

use std::path::Path;
use std::process::Command;

use gpui::{
    ClickEvent, Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, Pixels, Point, StatefulInteractiveElement, Styled, Window, div, px, rgb, svg,
};

use super::ViewRsApp;
use super::theme::ThemePalette;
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
        let est_h = if has_image { 474.0_f32 } else { 118.0_f32 };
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
        let (k_open, k_open_dir, k_copy, k_edit, k_export, k_print, k_trash, k_settings) =
            ("⌘O", "⇧⌘O", "⌘C", "⌘E", "⌘S", "⌘P", "⌫", "⌘,");
        #[cfg(not(target_os = "macos"))]
        let (k_open, k_open_dir, k_copy, k_edit, k_export, k_print, k_trash, k_settings) = (
            "Ctrl+O",
            "Ctrl+Shift+O",
            "Ctrl+C",
            "Ctrl+E",
            "Ctrl+S",
            "Ctrl+P",
            "Del",
            "Ctrl+,",
        );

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

            panel = panel
                .child(menu_item(
                    "ctx-copy",
                    "icons/copy.svg",
                    locale.pick("复制图片", "複製圖片", "Copy Image", "画像をコピー"),
                    k_copy,
                    false,
                    Box::new(cx.listener(|this, _, _, cx| {
                        this.close_context_menu(cx);
                        this.copy_current_to_clipboard(cx);
                    })),
                ))
                .child(divider())
                .child(menu_item(
                    "ctx-rot-cw",
                    "icons/rotate-cw.svg",
                    locale.pick(
                        "顺时针旋转 90°",
                        "順時針旋轉 90°",
                        "Rotate Right 90°",
                        "右に90°回転",
                    ),
                    "R",
                    false,
                    Box::new(cx.listener(|this, _, w, cx| {
                        this.close_context_menu(cx);
                        this.rotate_current(Rotation::Cw90, w, cx);
                    })),
                ))
                .child(menu_item(
                    "ctx-rot-ccw",
                    "icons/rotate-ccw.svg",
                    locale.pick(
                        "逆时针旋转 90°",
                        "逆時針旋轉 90°",
                        "Rotate Left 90°",
                        "左に90°回転",
                    ),
                    "Shift+R",
                    false,
                    Box::new(cx.listener(|this, _, w, cx| {
                        this.close_context_menu(cx);
                        this.rotate_current(Rotation::Ccw90, w, cx);
                    })),
                ))
                .child(divider())
                .child(menu_item(
                    "ctx-fit",
                    "icons/actual-size.svg",
                    locale.pick(
                        "适应窗口",
                        "適應視窗",
                        "Fit to Window",
                        "ウィンドウに合わせる",
                    ),
                    "1",
                    false,
                    Box::new(cx.listener(|this, _, w, cx| {
                        this.close_context_menu(cx);
                        this.set_fit_window(w, cx);
                    })),
                ))
                .child(menu_item(
                    "ctx-actual",
                    "icons/actual-size.svg",
                    locale.pick(
                        "实际尺寸 1:1",
                        "實際尺寸 1:1",
                        "Actual Size 1:1",
                        "等倍 1:1",
                    ),
                    "2",
                    false,
                    Box::new(cx.listener(|this, _, w, cx| {
                        this.close_context_menu(cx);
                        this.set_actual_size(w, cx);
                    })),
                ))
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
