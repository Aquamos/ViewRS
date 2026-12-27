//! 单张与批量转换导出弹窗与执行调度。

use std::borrow::Cow;
use std::path::PathBuf;
use std::sync::Arc;

use arboard::{Clipboard, ImageData};
use gpui::{
    Context, FontWeight, InteractiveElement, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, img, px, rgb, svg,
};

use super::ViewRsApp;
use super::theme::{ThemeMode, ThemePalette};
use super::widgets::option_chip;
use crate::decoder::DecodedImage;
use crate::editor::{self, ExportFormat, ExportSettings, ResizePreset};

impl ViewRsApp {
    pub(super) fn open_export_dialog(&mut self, from_editor: bool, cx: &mut Context<Self>) {
        self.mark_active();
        let Some(image) = self.current_image.as_ref() else {
            self.show_toast("当前没有可转换的图片", true, cx);
            return;
        };
        self.export_from_editor = from_editor;
        if from_editor {
            self.show_editor_dialog = false;
        } else {
            let default_fmt = if image.format_label.eq_ignore_ascii_case("PNG") {
                ExportFormat::Jpeg
            } else {
                ExportFormat::Png
            };
            self.export_settings = ExportSettings {
                format: default_fmt,
                ..ExportSettings::default()
            };
        }
        self.export_selected.clear();
        self.export_selected.insert(self.current_index);
        self.export_preview_cursor = 0;
        self.export_show_picker = false;
        self.export_submitting = false;
        self.export_preview_image = Some(Arc::clone(image));
        self.show_export_dialog = true;
        cx.notify();
    }

    pub(super) fn close_export_dialog(&mut self, cx: &mut Context<Self>) {
        if self.export_submitting {
            return;
        }
        self.show_export_dialog = false;
        self.export_from_editor = false;
        self.export_show_picker = false;
        let old_preview = self.export_preview_image.take();
        self.drop_preview_texture_if_unique(old_preview, cx);
        self.flush_evicted_textures(cx);
        cx.notify();
    }

    fn selected_export_indices(&self) -> Vec<usize> {
        if self.files.is_empty() {
            return Vec::new();
        }
        let mut list: Vec<usize> = self
            .export_selected
            .iter()
            .copied()
            .filter(|&i| i < self.files.len())
            .collect();
        if list.is_empty() {
            list.push(self.current_index.min(self.files.len() - 1));
        }
        list
    }

    fn step_export_preview(&mut self, delta: isize, cx: &mut Context<Self>) {
        let selected = self.selected_export_indices();
        if selected.len() <= 1 {
            return;
        }
        let len = selected.len() as isize;
        self.export_preview_cursor =
            (self.export_preview_cursor as isize + delta).rem_euclid(len) as usize;
        self.refresh_export_preview_image(cx);
        cx.notify();
    }

    fn refresh_export_preview_image(&mut self, cx: &mut Context<Self>) {
        let selected = self.selected_export_indices();
        if selected.is_empty() {
            return;
        }
        let cursor = self.export_preview_cursor.min(selected.len() - 1);
        self.export_preview_cursor = cursor;
        let idx = selected[cursor];
        if idx == self.current_index {
            self.export_preview_image = self.current_image.clone();
            return;
        }
        let Some(path) = self.files.get(idx).cloned() else {
            return;
        };
        if let Some(cached) = self.cache.get_rotated(&path, 0) {
            self.export_preview_image = Some(cached);
            return;
        }
        let cache = self.cache.clone();
        let task = cx
            .background_executor()
            .spawn(async move { cache.get_or_decode(&path) });
        cx.spawn(async move |this, cx| {
            let Ok(decoded) = task.await else {
                return;
            };
            let _ = this.update(cx, |app, cx| {
                let sel = app.selected_export_indices();
                if sel.get(app.export_preview_cursor).copied() == Some(idx) {
                    app.export_preview_image = Some(decoded);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn pick_export_output_dir(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let task = cx.background_executor().spawn(async move {
            rfd::FileDialog::new()
                .set_title("选择导出目录")
                .pick_folder()
        });
        cx.spawn_in(window, async move |this, cx| {
            let Some(dir) = task.await else {
                return;
            };
            let _ = this.update(cx, |app, cx| {
                app.export_settings.output_dir = Some(dir);
                cx.notify();
            });
        })
        .detach();
    }

    fn copy_export_preview_to_clipboard(&mut self, cx: &mut Context<Self>) {
        let base_rgba = if self.export_from_editor {
            self.editor_base_rgba
                .as_ref()
                .map(|b| editor::apply_edits(b, &self.editor_edits, true))
        } else if self
            .export_preview_image
            .as_ref()
            .is_some_and(|i| !i.is_proxy)
        {
            self.export_preview_image
                .as_ref()
                .map(|img| img.to_rgba_image())
        } else {
            self.load_current_full_image()
                .map(|img| img.to_rgba_image())
        };
        let Some(rgba) = base_rgba else {
            return;
        };
        let (tw, th) = self
            .export_settings
            .resize
            .target_dimensions(rgba.width(), rgba.height());
        let final_rgba = if (tw, th) != (rgba.width(), rgba.height()) {
            image::imageops::resize(&rgba, tw, th, image::imageops::FilterType::Lanczos3)
        } else {
            rgba
        };
        let img_data = ImageData {
            width: final_rgba.width() as usize,
            height: final_rgba.height() as usize,
            bytes: Cow::Borrowed(final_rgba.as_raw()),
        };
        match Clipboard::new().and_then(|mut cb| cb.set_image(img_data)) {
            Ok(()) => {
                self.show_export_dialog = false;
                self.export_from_editor = false;
                self.export_show_picker = false;
                self.export_preview_image = None;
                self.show_toast("已复制图片到剪贴板", false, cx);
                cx.notify();
            }
            Err(err) => {
                self.show_toast(format!("剪贴板暂不可用：{err}"), true, cx);
            }
        }
    }

    fn submit_export_job(&mut self, force_source_dir: bool, cx: &mut Context<Self>) {
        if self.export_submitting {
            return;
        }
        let mut settings = self.export_settings.clone();
        if force_source_dir {
            settings.output_dir = None;
        }
        let from_editor = self.export_from_editor;
        let targets: Vec<(PathBuf, Option<image::RgbaImage>)> = if from_editor {
            let Some(path) = self.files.get(self.current_index).cloned() else {
                return;
            };
            let Some(base) = self.editor_base_rgba.as_ref() else {
                return;
            };
            let edited = editor::apply_edits(base, &self.editor_edits, true);
            vec![(path, Some(edited))]
        } else {
            let selected = self.selected_export_indices();
            selected
                .into_iter()
                .filter_map(|idx| {
                    let path = self.files.get(idx)?.clone();
                    let pre = if idx == self.current_index && !self.rotation_turns.is_multiple_of(4)
                    {
                        self.load_current_full_image()
                            .map(|img| img.to_rgba_image())
                    } else {
                        None
                    };
                    Some((path, pre))
                })
                .collect()
        };

        if targets.is_empty() {
            return;
        }
        self.export_submitting = true;
        cx.notify();

        let task = cx
            .background_executor()
            .spawn(async move { editor::batch_export(&targets, &settings, from_editor) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |app, cx| {
                app.export_submitting = false;
                match result {
                    Ok((count, last_path)) => {
                        let name = last_path
                            .file_name()
                            .and_then(|s| s.to_str())
                            .unwrap_or("文件");
                        let msg = if force_source_dir {
                            if count == 1 {
                                format!("已保存到当前目录：{name}")
                            } else {
                                format!("已保存 {count} 张图片到当前目录")
                            }
                        } else if count == 1 {
                            format!("已转换：{name}")
                        } else {
                            format!("已批量转换 {count} 张图片")
                        };
                        app.show_export_dialog = false;
                        app.export_from_editor = false;
                        app.export_show_picker = false;
                        app.export_preview_image = None;
                        app.show_toast(msg, false, cx);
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

    #[allow(clippy::too_many_lines)]
    pub(super) fn render_export_dialog(
        &self,
        image: &Arc<DecodedImage>,
        palette: ThemePalette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let settings = &self.export_settings;
        let from_editor = self.export_from_editor;
        let selected_indices = self.selected_export_indices();
        let selected_count = if from_editor {
            1
        } else {
            selected_indices.len()
        };
        let total_files = self.files.len();
        let is_only_current = selected_count == 1
            && selected_indices.first() == Some(&self.current_index)
            && !self.export_show_picker;
        let is_all_selected =
            total_files > 0 && selected_count == total_files && !self.export_show_picker;
        let active_preview_idx = selected_indices
            .get(
                self.export_preview_cursor
                    .min(selected_count.saturating_sub(1)),
            )
            .copied()
            .unwrap_or(self.current_index);
        let preview_img = self.export_preview_image.as_ref().unwrap_or(image);
        let preview_file_name = self
            .files
            .get(active_preview_idx)
            .and_then(|p| p.file_name())
            .and_then(|s| s.to_str())
            .unwrap_or("图片")
            .to_owned();
        let title = if from_editor {
            format!("转换格式 · {preview_file_name}")
        } else if selected_count > 1 {
            format!("批量转换 ({selected_count} / {total_files})")
        } else {
            format!("转换格式 · {preview_file_name}")
        };
        let primary_fg = match self.theme {
            ThemeMode::Dark => 0x131314,
            ThemeMode::Light => 0xffffff,
        };
        let overlay_bg = match self.theme {
            ThemeMode::Dark => gpui::rgba(0x000000b0),
            ThemeMode::Light => gpui::rgba(0x00000055),
        };
        let stage_bg = match self.theme {
            ThemeMode::Dark => 0x18191b,
            ThemeMode::Light => 0xf0f2f5,
        };

        let (src_w, src_h) = if from_editor && let Some(ref base) = self.editor_base_rgba {
            let (_, _, cw, ch) = self
                .editor_edits
                .crop
                .to_pixel_rect(base.width(), base.height());
            (cw, ch)
        } else {
            (preview_img.orig_width, preview_img.orig_height)
        };
        let (out_w, out_h) = settings.resize.target_dimensions(src_w, src_h);
        let fmt_desc = if settings.format.supports_quality() {
            format!("{} ({}%)", settings.format.label(), settings.jpeg_quality)
        } else {
            settings.format.label().to_owned()
        };
        let caption = format!("{out_w} × {out_h} px · {fmt_desc}");

        let mut left = div()
            .id("export-left-panel")
            .w(px(300.0))
            .flex_shrink_0()
            .overflow_y_scroll()
            .border_r_1()
            .border_color(rgb(palette.border_color))
            .px_5()
            .py_4()
            .flex()
            .flex_col()
            .gap_3();

        if !from_editor && total_files >= 2 {
            let mut scope_section = div().flex().flex_col().gap_1().child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(div().text_color(rgb(palette.text_muted)).child("范围"))
                    .child(
                        div()
                            .text_color(rgb(palette.text_muted))
                            .child(format!("已选 {selected_count} / {total_files}")),
                    ),
            );
            scope_section = scope_section.child(
                div()
                    .flex()
                    .gap_2()
                    .child(option_chip(
                        "exp-scope-cur",
                        "当前",
                        is_only_current,
                        palette,
                        cx.listener(|this, _, _, cx| {
                            this.export_selected.clear();
                            this.export_selected.insert(this.current_index);
                            this.export_preview_cursor = 0;
                            this.export_show_picker = false;
                            this.refresh_export_preview_image(cx);
                            cx.notify();
                        }),
                    ))
                    .child(option_chip(
                        "exp-scope-all",
                        "全部",
                        is_all_selected,
                        palette,
                        cx.listener(|this, _, _, cx| {
                            this.export_selected = (0..this.files.len()).collect();
                            this.export_preview_cursor = 0;
                            this.export_show_picker = false;
                            this.refresh_export_preview_image(cx);
                            cx.notify();
                        }),
                    ))
                    .child(option_chip(
                        "exp-scope-custom",
                        "自选",
                        self.export_show_picker,
                        palette,
                        cx.listener(|this, _, _, cx| {
                            this.export_show_picker = !this.export_show_picker;
                            cx.notify();
                        }),
                    )),
            );
            if self.export_show_picker {
                let mut list = div()
                    .id("export-file-picker")
                    .max_h(px(108.0))
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .p_2()
                    .rounded_lg()
                    .bg(rgb(palette.canvas_bg))
                    .border_1()
                    .border_color(rgb(palette.border_color));
                for (idx, path) in self.files.iter().enumerate() {
                    let name = path
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("未命名")
                        .to_owned();
                    let checked = self.export_selected.contains(&idx);
                    list = list.child(
                        div()
                            .id(("exp-pick", idx))
                            .px_2()
                            .py_1()
                            .rounded_md()
                            .flex()
                            .items_center()
                            .gap_2()
                            .cursor_pointer()
                            .bg(rgb(if checked {
                                palette.active_bg
                            } else {
                                palette.canvas_bg
                            }))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if this.export_selected.contains(&idx) {
                                    if this.export_selected.len() > 1 {
                                        this.export_selected.remove(&idx);
                                    }
                                } else {
                                    this.export_selected.insert(idx);
                                }
                                this.refresh_export_preview_image(cx);
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .w(px(14.0))
                                    .text_color(rgb(if checked {
                                        palette.accent
                                    } else {
                                        palette.text_muted
                                    }))
                                    .child(if checked { "✓" } else { "○" }),
                            )
                            .child(div().truncate().child(name)),
                    );
                }
                scope_section = scope_section.child(list);
            }
            left = left.child(scope_section);
        }

        let mut fmt_row_1 = div().flex().gap_2();
        for &fmt in &ExportFormat::ALL[..4] {
            let active = settings.format == fmt;
            fmt_row_1 = fmt_row_1.child(option_chip(
                ("exp-fmt", fmt as usize),
                fmt.label(),
                active,
                palette,
                cx.listener(move |this, _, _, cx| {
                    this.export_settings.format = fmt;
                    cx.notify();
                }),
            ));
        }
        let mut fmt_row_2 = div().flex().gap_2();
        for &fmt in &ExportFormat::ALL[4..] {
            let active = settings.format == fmt;
            fmt_row_2 = fmt_row_2.child(option_chip(
                ("exp-fmt", fmt as usize),
                fmt.label(),
                active,
                palette,
                cx.listener(move |this, _, _, cx| {
                    this.export_settings.format = fmt;
                    cx.notify();
                }),
            ));
        }
        left = left.child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(div().text_color(rgb(palette.text_muted)).child("格式"))
                .child(fmt_row_1)
                .child(fmt_row_2),
        );

        if settings.format.supports_quality() {
            let mut q_row = div().flex().gap_1();
            for q in [75u8, 85, 90, 95, 100] {
                let active = settings.jpeg_quality == q;
                let lbl = match q {
                    75 => "75",
                    85 => "85",
                    90 => "90",
                    95 => "95",
                    _ => "100",
                };
                q_row = q_row.child(option_chip(
                    ("exp-q", usize::from(q)),
                    lbl,
                    active,
                    palette,
                    cx.listener(move |this, _, _, cx| {
                        this.export_settings.jpeg_quality = q;
                        cx.notify();
                    }),
                ));
            }
            left = left.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(div().text_color(rgb(palette.text_muted)).child("JPEG 质量"))
                    .child(q_row),
            );
        }

        let mut size_row_1 = div().flex().gap_2();
        for (i, &preset) in ResizePreset::ALL[..4].iter().enumerate() {
            let active = settings.resize == preset;
            size_row_1 = size_row_1.child(option_chip(
                ("exp-sz-a", i),
                preset.label(),
                active,
                palette,
                cx.listener(move |this, _, _, cx| {
                    this.export_settings.resize = preset;
                    cx.notify();
                }),
            ));
        }
        let mut size_row_2 = div().flex().gap_2();
        for (i, &preset) in ResizePreset::ALL[4..].iter().enumerate() {
            let active = settings.resize == preset;
            size_row_2 = size_row_2.child(option_chip(
                ("exp-sz-b", i),
                preset.label(),
                active,
                palette,
                cx.listener(move |this, _, _, cx| {
                    this.export_settings.resize = preset;
                    cx.notify();
                }),
            ));
        }
        left = left.child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(div().text_color(rgb(palette.text_muted)).child("尺寸"))
                .child(size_row_1)
                .child(size_row_2),
        );

        let dir_label = settings
            .output_dir
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|s| s.to_str())
            .map_or_else(|| "源文件目录".to_owned(), str::to_owned);
        left = left.child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(div().text_color(rgb(palette.text_muted)).child("保存到"))
                        .child(
                            div()
                                .text_color(rgb(palette.text_muted))
                                .truncate()
                                .child(dir_label),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(option_chip(
                            "exp-dir-src",
                            "原目录",
                            settings.output_dir.is_none(),
                            palette,
                            cx.listener(|this, _, _, cx| {
                                this.export_settings.output_dir = None;
                                cx.notify();
                            }),
                        ))
                        .child(option_chip(
                            "exp-dir-pick",
                            "选择目录…",
                            settings.output_dir.is_some(),
                            palette,
                            cx.listener(|this, _, w, cx| {
                                this.pick_export_output_dir(w, cx);
                            }),
                        )),
                ),
        );

        let mut right = div()
            .flex_1()
            .p_5()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_3();
        if !from_editor && selected_count > 1 {
            let cursor = self.export_preview_cursor.min(selected_count - 1);
            right = right.child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .id("exp-prev-btn")
                            .px_2()
                            .py_1()
                            .rounded_md()
                            .border_1()
                            .border_color(rgb(palette.border_color))
                            .cursor_pointer()
                            .on_click(
                                cx.listener(|this, _, _, cx| this.step_export_preview(-1, cx)),
                            )
                            .child("‹"),
                    )
                    .child(
                        div()
                            .text_color(rgb(palette.text_primary))
                            .truncate()
                            .max_w(px(300.0))
                            .child(format!(
                                "{} / {} · {preview_file_name}",
                                cursor + 1,
                                selected_count
                            )),
                    )
                    .child(
                        div()
                            .id("exp-next-btn")
                            .px_2()
                            .py_1()
                            .rounded_md()
                            .border_1()
                            .border_color(rgb(palette.border_color))
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| this.step_export_preview(1, cx)))
                            .child("›"),
                    ),
            );
        }
        let preview_render = if from_editor && let Some(ref p) = self.editor_preview {
            Arc::clone(p)
        } else {
            Arc::clone(&preview_img.render_image)
        };
        right = right
            .child(
                div()
                    .w(px(420.0))
                    .h(px(300.0))
                    .rounded_xl()
                    .bg(rgb(stage_bg))
                    .border_1()
                    .border_color(rgb(palette.border_color))
                    .p_4()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(img(preview_render).max_w_full().max_h_full()),
            )
            .child(div().text_color(rgb(palette.text_muted)).child(caption));

        let submit_label = if self.export_submitting {
            "转换中…"
        } else {
            "转换"
        };

        let card = div()
            .id("export-dialog-card")
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .w(px(860.0))
            .max_w(px(940.0))
            .rounded_xl()
            .bg(rgb(palette.surface_bg))
            .border_1()
            .border_color(rgb(palette.border_color))
            .flex()
            .flex_col()
            .text_xs()
            .text_color(rgb(palette.text_primary))
            .child(
                div()
                    .h(px(52.0))
                    .px_5()
                    .border_b_1()
                    .border_color(rgb(palette.border_color))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .truncate()
                            .child(title),
                    )
                    .child(
                        div()
                            .id("export-close-btn")
                            .w(px(28.0))
                            .h(px(28.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_md()
                            .cursor_pointer()
                            .hover(move |style| style.bg(rgb(palette.hover_bg)))
                            .on_click(cx.listener(|this, _, _, cx| this.close_export_dialog(cx)))
                            .child(
                                svg()
                                    .path("icons/x.svg")
                                    .size(px(14.0))
                                    .text_color(rgb(palette.text_muted)),
                            ),
                    ),
            )
            .child(div().flex().min_h(px(420.0)).child(left).child(right))
            .child(
                div()
                    .h(px(58.0))
                    .px_5()
                    .border_t_1()
                    .border_color(rgb(palette.border_color))
                    .flex()
                    .items_center()
                    .justify_end()
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(
                                div()
                                    .id("export-cancel-btn")
                                    .h(px(34.0))
                                    .px_4()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded_lg()
                                    .border_1()
                                    .border_color(rgb(palette.border_color))
                                    .cursor_pointer()
                                    .hover(move |style| style.bg(rgb(palette.hover_bg)))
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.close_export_dialog(cx)),
                                    )
                                    .child("取消"),
                            )
                            .child(
                                div()
                                    .id("export-copy-btn")
                                    .h(px(34.0))
                                    .px_4()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded_lg()
                                    .border_1()
                                    .border_color(rgb(palette.border_color))
                                    .cursor_pointer()
                                    .hover(move |style| style.bg(rgb(palette.hover_bg)))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.copy_export_preview_to_clipboard(cx)
                                    }))
                                    .child("复制"),
                            )
                            .child(
                                div()
                                    .id("export-save-here-btn")
                                    .h(px(34.0))
                                    .px_4()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded_lg()
                                    .border_1()
                                    .border_color(rgb(palette.border_color))
                                    .cursor_pointer()
                                    .hover(move |style| style.bg(rgb(palette.hover_bg)))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.submit_export_job(true, cx)
                                    }))
                                    .child(if self.export_submitting {
                                        "保存中…"
                                    } else {
                                        "保存"
                                    }),
                            )
                            .child(
                                div()
                                    .id("export-submit-btn")
                                    .h(px(34.0))
                                    .px_5()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded_lg()
                                    .bg(rgb(palette.accent))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(primary_fg))
                                    .cursor_pointer()
                                    .hover(move |style| style.opacity(0.9))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.submit_export_job(false, cx)
                                    }))
                                    .child(if selected_count > 1 && !self.export_submitting {
                                        format!("{submit_label} ({selected_count} 张)")
                                    } else {
                                        submit_label.to_owned()
                                    }),
                            ),
                    ),
            );

        div()
            .id("export-dialog-backdrop")
            .absolute()
            .inset_0()
            .bg(overlay_bg)
            .flex()
            .items_center()
            .justify_center()
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.close_export_dialog(cx)),
            )
            .child(card)
    }
}
