//! 设置中心「外观与显示」及「浏览与播放」标签页。

use gpui::{
    Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, Window, div, px, rgb, svg,
};

use super::ViewRsApp;
use super::theme::{ThemeMode, ThemePalette};
use super::widgets::{settings_cell_divider, settings_switch_pill};
use crate::settings::{
    FILMSTRIP_COUNT_OPTIONS, NAV_BUTTONS_HIDE_OPTIONS, NAV_BUTTONS_OFF, SLIDESHOW_INTERVAL_OPTIONS,
    TOOLBAR_HIDE_OFF, TOOLBAR_HIDE_OPTIONS, ToolbarPosition, TransitionMode, WHEEL_ZOOM_OPTIONS,
    WheelAction,
};

impl ViewRsApp {
    pub(super) fn render_settings_appearance_tab(
        &self,
        mut content: Stateful<Div>,
        palette: ThemePalette,
        primary_fg: u32,
        is_dark: bool,
        theme_icon: &'static str,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let switch_pill =
            |id: &'static str,
             on: bool,
             on_toggle: fn(&mut ViewRsApp, &mut Window, &mut Context<ViewRsApp>)| {
                settings_switch_pill(id, on, palette, primary_fg, on_toggle, cx)
            };
        let cell_divider = || settings_cell_divider(palette);

        // Toolbar hide chips (unified for windowed & fullscreen)
        let mut toolbar_hide_chips = div().flex().items_center().gap_1p5();
        for (i, &secs) in TOOLBAR_HIDE_OPTIONS.iter().enumerate() {
            let selected = self.settings.toolbar_hide_secs == secs;
            let label = if secs == TOOLBAR_HIDE_OFF {
                "隐藏".to_owned()
            } else if secs == 0 {
                "常驻".to_owned()
            } else {
                format!("{secs}秒")
            };
            toolbar_hide_chips = toolbar_hide_chips.child(
                div()
                    .id(("settings-toolbarhide", i))
                    .h(px(26.0))
                    .px_2p5()
                    .rounded_md()
                    .cursor_pointer()
                    .bg(rgb(if selected {
                        palette.active_bg
                    } else {
                        palette.canvas_bg
                    }))
                    .border_1()
                    .border_color(rgb(if selected {
                        palette.accent
                    } else {
                        palette.border_color
                    }))
                    .hover(move |s| s.bg(rgb(palette.hover_bg)))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .font_weight(if selected {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::NORMAL
                    })
                    .text_color(rgb(if selected {
                        palette.accent
                    } else {
                        palette.text_primary
                    }))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.settings.toolbar_hide_secs = secs;
                        if secs == TOOLBAR_HIDE_OFF {
                            this.chrome_visible = false;
                            this.peeking_top_bar = false;
                            this.show_toast(
                                "工具栏已隐藏 · 移至顶部边缘呼出，按 Esc 恢复",
                                true,
                                cx,
                            );
                        } else {
                            this.peeking_top_bar = false;
                            this.chrome_visible = true;
                            if secs > 0 {
                                this.wake_chrome(cx);
                            }
                        }
                        this.persist_settings();
                        cx.notify();
                    }))
                    .child(label),
            );
        }

        // Nav buttons hide chips
        let mut nav_chips = div().flex().items_center().gap_1p5();
        for (i, &secs) in NAV_BUTTONS_HIDE_OPTIONS.iter().enumerate() {
            let selected = self.settings.nav_buttons_hide_secs == secs;
            let label = if secs == NAV_BUTTONS_OFF {
                "隐藏".to_owned()
            } else if secs == 0 {
                "常驻".to_owned()
            } else {
                format!("{secs}秒")
            };
            nav_chips = nav_chips.child(
                div()
                    .id(("settings-navhide", i))
                    .h(px(26.0))
                    .px_2p5()
                    .rounded_md()
                    .cursor_pointer()
                    .bg(rgb(if selected {
                        palette.active_bg
                    } else {
                        palette.canvas_bg
                    }))
                    .border_1()
                    .border_color(rgb(if selected {
                        palette.accent
                    } else {
                        palette.border_color
                    }))
                    .hover(move |s| s.bg(rgb(palette.hover_bg)))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .font_weight(if selected {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::NORMAL
                    })
                    .text_color(rgb(if selected {
                        palette.accent
                    } else {
                        palette.text_primary
                    }))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.settings.nav_buttons_hide_secs = secs;
                        this.nav_buttons_visible = secs == 0;
                        this.persist_settings();
                        cx.notify();
                    }))
                    .child(label),
            );
        }

        content = content.child(
            div()
                .flex()
                .flex_col()
                .gap_1p5()
                .child(
                    div()
                        .px_1()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(palette.text_muted))
                        .child("外观"),
                )
                .child(
                    div()
                        .rounded_xl()
                        .bg(rgb(palette.surface_bg))
                        .border_1()
                        .border_color(rgb(palette.border_color))
                        .overflow_hidden()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .h(px(48.0))
                                .px_4()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_2p5()
                                        .child(
                                            svg()
                                                .path(theme_icon)
                                                .size(px(15.0))
                                                .text_color(rgb(palette.text_muted)),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(rgb(palette.text_primary))
                                                .child("主题"),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(rgb(palette.text_muted))
                                                .child("L"),
                                        ),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .p(px(2.0))
                                        .rounded_lg()
                                        .bg(rgb(palette.canvas_bg))
                                        .border_1()
                                        .border_color(rgb(palette.border_color))
                                        .child(
                                            div()
                                                .id("settings-theme-dark")
                                                .h(px(24.0))
                                                .px_3()
                                                .rounded_md()
                                                .cursor_pointer()
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .bg(rgb(if is_dark {
                                                    palette.active_bg
                                                } else {
                                                    palette.canvas_bg
                                                }))
                                                .text_xs()
                                                .font_weight(if is_dark {
                                                    FontWeight::MEDIUM
                                                } else {
                                                    FontWeight::NORMAL
                                                })
                                                .text_color(rgb(if is_dark {
                                                    palette.accent
                                                } else {
                                                    palette.text_muted
                                                }))
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.theme = ThemeMode::Dark;
                                                    this.persist_settings();
                                                    cx.notify();
                                                }))
                                                .child("深色"),
                                        )
                                        .child(
                                            div()
                                                .id("settings-theme-light")
                                                .h(px(24.0))
                                                .px_3()
                                                .rounded_md()
                                                .cursor_pointer()
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .bg(rgb(if !is_dark {
                                                    palette.active_bg
                                                } else {
                                                    palette.canvas_bg
                                                }))
                                                .text_xs()
                                                .font_weight(if !is_dark {
                                                    FontWeight::MEDIUM
                                                } else {
                                                    FontWeight::NORMAL
                                                })
                                                .text_color(rgb(if !is_dark {
                                                    palette.accent
                                                } else {
                                                    palette.text_muted
                                                }))
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.theme = ThemeMode::Light;
                                                    this.persist_settings();
                                                    cx.notify();
                                                }))
                                                .child("浅色"),
                                        ),
                                ),
                        )
                        .child(cell_divider())
                        .child(
                            div()
                                .h(px(48.0))
                                .px_4()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_2p5()
                                        .child(
                                            svg()
                                                .path("icons/grid-2x2.svg")
                                                .size(px(15.0))
                                                .text_color(rgb(palette.text_muted)),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(rgb(palette.text_primary))
                                                .child("透明底纹"),
                                        ),
                                )
                                .child(switch_pill(
                                    "settings-checker-toggle",
                                    self.show_checkerboard,
                                    |this, _, cx| {
                                        this.show_checkerboard = !this.show_checkerboard;
                                        this.persist_settings();
                                        cx.notify();
                                    },
                                )),
                        )
                        .child(cell_divider())
                        .child(
                            div()
                                .h(px(48.0))
                                .px_4()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_2p5()
                                        .child(
                                            svg()
                                                .path("icons/images.svg")
                                                .size(px(15.0))
                                                .text_color(rgb(palette.text_muted)),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(rgb(palette.text_primary))
                                                .child("缩略图"),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(rgb(palette.text_muted))
                                                .child("G"),
                                        ),
                                )
                                .child(switch_pill(
                                    "settings-filmstrip-toggle",
                                    self.show_filmstrip,
                                    |this, w, cx| {
                                        this.show_filmstrip = !this.show_filmstrip;
                                        this.persist_settings();
                                        if this.show_filmstrip && this.files.len() >= 2 {
                                            this.thumb_loader
                                                .schedule(&this.files, this.current_index);
                                            this.start_thumb_watcher(w, cx);
                                        }
                                        cx.notify();
                                    },
                                )),
                        )
                        .child(cell_divider())
                        .child(
                            div()
                                .h(px(48.0))
                                .px_4()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_2p5()
                                        .child(
                                            svg()
                                                .path("icons/images.svg")
                                                .size(px(15.0))
                                                .text_color(rgb(palette.text_muted)),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(rgb(palette.text_primary))
                                                .child("缩略图数量"),
                                        ),
                                )
                                .child({
                                    let mut count_chips = div().flex().items_center().gap_1p5();
                                    for (i, &count) in FILMSTRIP_COUNT_OPTIONS.iter().enumerate() {
                                        let selected = self.settings.filmstrip_count == count;
                                        count_chips = count_chips.child(
                                            div()
                                                .id(("settings-filmstrip-count", i))
                                                .h(px(26.0))
                                                .px_2p5()
                                                .rounded_md()
                                                .border_1()
                                                .border_color(rgb(if selected {
                                                    palette.accent
                                                } else {
                                                    palette.border_color
                                                }))
                                                .bg(rgb(if selected {
                                                    palette.active_bg
                                                } else {
                                                    palette.canvas_bg
                                                }))
                                                .text_xs()
                                                .text_color(rgb(if selected {
                                                    palette.accent
                                                } else {
                                                    palette.text_primary
                                                }))
                                                .cursor_pointer()
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .hover(move |s| {
                                                    if selected {
                                                        s
                                                    } else {
                                                        s.bg(rgb(palette.hover_bg))
                                                    }
                                                })
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.settings.filmstrip_count = count;
                                                    this.persist_settings();
                                                    cx.notify();
                                                }))
                                                .child(format!("{count}张")),
                                        );
                                    }
                                    count_chips
                                }),
                        )
                        .child(cell_divider())
                        .child(
                            div()
                                .h(px(48.0))
                                .px_4()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_2p5()
                                        .child(
                                            svg()
                                                .path("icons/settings.svg")
                                                .size(px(15.0))
                                                .text_color(rgb(palette.text_muted)),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(rgb(palette.text_primary))
                                                .child("工具栏位置"),
                                        ),
                                )
                                .child({
                                    let mut pos_chips = div().flex().items_center().gap_1p5();
                                    for (i, &pos) in ToolbarPosition::ALL.iter().enumerate() {
                                        let selected = self.settings.toolbar_position == pos;
                                        pos_chips = pos_chips.child(
                                            div()
                                                .id(("settings-toolbar-pos", i))
                                                .h(px(26.0))
                                                .px_3()
                                                .rounded_md()
                                                .cursor_pointer()
                                                .bg(rgb(if selected {
                                                    palette.active_bg
                                                } else {
                                                    palette.canvas_bg
                                                }))
                                                .border_1()
                                                .border_color(rgb(if selected {
                                                    palette.accent
                                                } else {
                                                    palette.border_color
                                                }))
                                                .hover(move |s| s.bg(rgb(palette.hover_bg)))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .text_xs()
                                                .font_weight(if selected {
                                                    FontWeight::MEDIUM
                                                } else {
                                                    FontWeight::NORMAL
                                                })
                                                .text_color(rgb(if selected {
                                                    palette.accent
                                                } else {
                                                    palette.text_primary
                                                }))
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.settings.toolbar_position = pos;
                                                    this.persist_settings();
                                                    cx.notify();
                                                }))
                                                .child(pos.label()),
                                        );
                                    }
                                    pos_chips
                                }),
                        )
                        .child(cell_divider())
                        .child(
                            div()
                                .h(px(48.0))
                                .px_4()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_2p5()
                                        .child(
                                            svg()
                                                .path("icons/maximize.svg")
                                                .size(px(15.0))
                                                .text_color(rgb(palette.text_muted)),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(rgb(palette.text_primary))
                                                .child("工具栏显示"),
                                        ),
                                )
                                .child(toolbar_hide_chips),
                        )
                        .child(cell_divider())
                        .child(
                            div()
                                .h(px(48.0))
                                .px_4()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_2p5()
                                        .child(
                                            svg()
                                                .path("icons/chevron-right.svg")
                                                .size(px(15.0))
                                                .text_color(rgb(palette.text_muted)),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(rgb(palette.text_primary))
                                                .child("翻页按钮"),
                                        ),
                                )
                                .child(nav_chips),
                        ),
                ),
        );
        content
    }

    pub(super) fn render_settings_browsing_tab(
        &self,
        mut content: Stateful<Div>,
        palette: ThemePalette,
        primary_fg: u32,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let switch_pill =
            |id: &'static str,
             on: bool,
             on_toggle: fn(&mut ViewRsApp, &mut Window, &mut Context<ViewRsApp>)| {
                settings_switch_pill(id, on, palette, primary_fg, on_toggle, cx)
            };
        let cell_divider = || settings_cell_divider(palette);

        // Slideshow interval chips
        let mut slide_chips = div().flex().items_center().gap_1p5();
        for (i, &secs) in SLIDESHOW_INTERVAL_OPTIONS.iter().enumerate() {
            let selected = self.settings.slideshow_interval_secs == secs;
            slide_chips = slide_chips.child(
                div()
                    .id(("settings-slide-sec", i))
                    .h(px(26.0))
                    .px_2p5()
                    .rounded_md()
                    .cursor_pointer()
                    .bg(rgb(if selected {
                        palette.active_bg
                    } else {
                        palette.canvas_bg
                    }))
                    .border_1()
                    .border_color(rgb(if selected {
                        palette.accent
                    } else {
                        palette.border_color
                    }))
                    .hover(move |s| s.bg(rgb(palette.hover_bg)))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .font_weight(if selected {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::NORMAL
                    })
                    .text_color(rgb(if selected {
                        palette.accent
                    } else {
                        palette.text_primary
                    }))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.settings.slideshow_interval_secs = secs;
                        this.persist_settings();
                        cx.notify();
                    }))
                    .child(format!("{secs}秒")),
            );
        }

        // Wheel zoom step chips
        let mut zoom_chips = div().flex().items_center().gap_1p5();
        for (i, &pct) in WHEEL_ZOOM_OPTIONS.iter().enumerate() {
            let selected = self.settings.wheel_zoom_percent == pct;
            zoom_chips = zoom_chips.child(
                div()
                    .id(("settings-zoom-step", i))
                    .h(px(26.0))
                    .px_2p5()
                    .rounded_md()
                    .cursor_pointer()
                    .bg(rgb(if selected {
                        palette.active_bg
                    } else {
                        palette.canvas_bg
                    }))
                    .border_1()
                    .border_color(rgb(if selected {
                        palette.accent
                    } else {
                        palette.border_color
                    }))
                    .hover(move |s| s.bg(rgb(palette.hover_bg)))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .font_weight(if selected {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::NORMAL
                    })
                    .text_color(rgb(if selected {
                        palette.accent
                    } else {
                        palette.text_primary
                    }))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.settings.wheel_zoom_percent = pct;
                        this.persist_settings();
                        cx.notify();
                    }))
                    .child(format!("{pct}%")),
            );
        }

        // Transition mode chips
        let mut trans_chips = div().flex().items_center().gap_1p5();
        for (i, &mode) in TransitionMode::ALL.iter().enumerate() {
            let selected = self.settings.transition_mode == mode;
            trans_chips = trans_chips.child(
                div()
                    .id(("settings-trans-mode", i))
                    .h(px(26.0))
                    .px_2p5()
                    .rounded_md()
                    .cursor_pointer()
                    .bg(rgb(if selected {
                        palette.active_bg
                    } else {
                        palette.canvas_bg
                    }))
                    .border_1()
                    .border_color(rgb(if selected {
                        palette.accent
                    } else {
                        palette.border_color
                    }))
                    .hover(move |s| s.bg(rgb(palette.hover_bg)))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .font_weight(if selected {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::NORMAL
                    })
                    .text_color(rgb(if selected {
                        palette.accent
                    } else {
                        palette.text_primary
                    }))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.settings.transition_mode = mode;
                        this.persist_settings();
                        cx.notify();
                    }))
                    .child(mode.label()),
            );
        }

        content = content
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1p5()
                    .child(
                        div()
                            .px_1()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(palette.text_muted))
                            .child("幻灯片"),
                    )
                    .child(
                        div()
                            .rounded_xl()
                            .bg(rgb(palette.surface_bg))
                            .border_1()
                            .border_color(rgb(palette.border_color))
                            .overflow_hidden()
                            .child(
                                div()
                                    .h(px(48.0))
                                    .px_4()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2p5()
                                            .child(
                                                svg()
                                                    .path("icons/play.svg")
                                                    .size(px(15.0))
                                                    .text_color(rgb(palette.text_muted)),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(rgb(palette.text_primary))
                                                    .child("切换间隔"),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(rgb(palette.text_muted))
                                                    .child("F5"),
                                            ),
                                    )
                                    .child(slide_chips),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1p5()
                    .child(
                        div()
                            .px_1()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(palette.text_muted))
                            .child("浏览与缩放"),
                    )
                    .child(
                        div()
                            .rounded_xl()
                            .bg(rgb(palette.surface_bg))
                            .border_1()
                            .border_color(rgb(palette.border_color))
                            .overflow_hidden()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .h(px(48.0))
                                    .px_4()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2p5()
                                            .child(
                                                svg()
                                                    .path("icons/convert.svg")
                                                    .size(px(15.0))
                                                    .text_color(rgb(palette.text_muted)),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(rgb(palette.text_primary))
                                                    .child("循环浏览"),
                                            ),
                                    )
                                    .child(switch_pill(
                                        "settings-loop-nav-toggle",
                                        self.settings.loop_navigation,
                                        |this, _, cx| {
                                            this.settings.loop_navigation =
                                                !this.settings.loop_navigation;
                                            this.persist_settings();
                                            cx.notify();
                                        },
                                    )),
                            )
                            .child(cell_divider())
                            .child(
                                div()
                                    .h(px(48.0))
                                    .px_4()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2p5()
                                            .child(
                                                svg()
                                                    .path("icons/chevron-right.svg")
                                                    .size(px(15.0))
                                                    .text_color(rgb(palette.text_muted)),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(rgb(palette.text_primary))
                                                    .child("鼠标滚轮"),
                                            ),
                                    )
                                    .child({
                                        let mut wheel_chips = div().flex().items_center().gap_1p5();
                                        for (i, &act) in WheelAction::ALL.iter().enumerate() {
                                            let selected = self.settings.wheel_action == act;
                                            wheel_chips = wheel_chips.child(
                                                div()
                                                    .id(("settings-wheel-act", i))
                                                    .h(px(26.0))
                                                    .px_2p5()
                                                    .whitespace_nowrap()
                                                    .rounded_md()
                                                    .cursor_pointer()
                                                    .bg(rgb(if selected {
                                                        palette.active_bg
                                                    } else {
                                                        palette.canvas_bg
                                                    }))
                                                    .border_1()
                                                    .border_color(rgb(if selected {
                                                        palette.accent
                                                    } else {
                                                        palette.border_color
                                                    }))
                                                    .hover(move |s| s.bg(rgb(palette.hover_bg)))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .text_xs()
                                                    .font_weight(if selected {
                                                        FontWeight::MEDIUM
                                                    } else {
                                                        FontWeight::NORMAL
                                                    })
                                                    .text_color(rgb(if selected {
                                                        palette.accent
                                                    } else {
                                                        palette.text_primary
                                                    }))
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        this.settings.wheel_action = act;
                                                        this.persist_settings();
                                                        cx.notify();
                                                    }))
                                                    .child(act.label()),
                                            );
                                        }
                                        wheel_chips
                                    }),
                            )
                            .child(cell_divider())
                            .child(
                                div()
                                    .h(px(48.0))
                                    .px_4()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2p5()
                                            .child(
                                                svg()
                                                    .path("icons/plus.svg")
                                                    .size(px(15.0))
                                                    .text_color(rgb(palette.text_muted)),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(rgb(palette.text_primary))
                                                    .child("缩放幅度"),
                                            ),
                                    )
                                    .child(zoom_chips),
                            )
                            .child(cell_divider())
                            .child(
                                div()
                                    .h(px(48.0))
                                    .px_4()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2p5()
                                            .child(
                                                svg()
                                                    .path("icons/images.svg")
                                                    .size(px(15.0))
                                                    .text_color(rgb(palette.text_muted)),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(rgb(palette.text_primary))
                                                    .child("切换动画"),
                                            ),
                                    )
                                    .child(trans_chips),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1p5()
                    .child(
                        div()
                            .px_1()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(palette.text_muted))
                            .child("动图"),
                    )
                    .child(
                        div()
                            .rounded_xl()
                            .bg(rgb(palette.surface_bg))
                            .border_1()
                            .border_color(rgb(palette.border_color))
                            .overflow_hidden()
                            .child(
                                div()
                                    .h(px(48.0))
                                    .px_4()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2p5()
                                            .child(
                                                svg()
                                                    .path("icons/play.svg")
                                                    .size(px(15.0))
                                                    .text_color(rgb(palette.text_muted)),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(rgb(palette.text_primary))
                                                    .child("自动播放"),
                                            ),
                                    )
                                    .child(switch_pill(
                                        "settings-anim-auto-toggle",
                                        self.settings.anim_auto_play,
                                        |this, _, cx| {
                                            this.settings.anim_auto_play =
                                                !this.settings.anim_auto_play;
                                            this.persist_settings();
                                            cx.notify();
                                        },
                                    )),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1p5()
                    .child(
                        div()
                            .px_1()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(palette.text_muted))
                            .child("编辑"),
                    )
                    .child(
                        div()
                            .rounded_xl()
                            .bg(rgb(palette.surface_bg))
                            .border_1()
                            .border_color(rgb(palette.border_color))
                            .overflow_hidden()
                            .child(
                                div()
                                    .h(px(48.0))
                                    .px_4()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2p5()
                                            .child(
                                                svg()
                                                    .path("icons/crop.svg")
                                                    .size(px(15.0))
                                                    .text_color(rgb(palette.text_muted)),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(rgb(palette.text_primary))
                                                    .child("直接覆盖原图"),
                                            ),
                                    )
                                    .child(switch_pill(
                                        "settings-editor-overwrite-toggle",
                                        self.settings.editor_overwrite_original,
                                        |this, _, cx| {
                                            this.settings.editor_overwrite_original =
                                                !this.settings.editor_overwrite_original;
                                            this.persist_settings();
                                            cx.notify();
                                        },
                                    )),
                            ),
                    ),
            );
        content
    }
}
