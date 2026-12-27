//! ViewRS 快捷键与鼠标手势集中定义表（单一事实来源，防文案与行为漂移）。
//!
//! 同时预置简体中文与英文标签，后续接入全应用 `i18n` 时无需改动表结构。

/// 单个键帽或分隔符定义。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum KeyToken {
    /// 删除键（macOS `⌫`，Windows/Linux `Del`）。
    Delete,
    /// 组合键文本（如 `"{SEC}+O"`、`"{SEC}+{SHIFT}+O"`）。
    Combo(&'static str),
    /// 固定按键或手势文本（如 `"←"`、`"F5"`、`"双击画布"`）。
    Literal(&'static str),
    /// 同操作备选按键之间的 `/` 分隔符。
    Slash,
}

impl KeyToken {
    /// 解析为当前平台的展示文本；`Slash` 返回 `None` 交由渲染层显示弱化分隔符。
    #[must_use]
    pub(super) fn resolve(self) -> Option<String> {
        let sec = if cfg!(target_os = "macos") {
            "⌘"
        } else {
            "Ctrl"
        };
        let shift = if cfg!(target_os = "macos") {
            "⇧"
        } else {
            "Shift"
        };
        let alt = if cfg!(target_os = "macos") {
            "⌥"
        } else {
            "Alt"
        };
        let del = if cfg!(target_os = "macos") {
            "⌫"
        } else {
            "Del"
        };

        match self {
            Self::Delete => Some(del.to_owned()),
            Self::Combo(tpl) => Some(
                tpl.replace("{SEC}", sec)
                    .replace("{SHIFT}", shift)
                    .replace("{ALT}", alt)
                    .replace("{DEL}", del),
            ),
            Self::Literal(s) => Some((*s).to_owned()),
            Self::Slash => None,
        }
    }
}

/// 单条快捷键或鼠标手势条目。
#[derive(Clone, Copy, Debug)]
pub(super) struct ShortcutEntry {
    pub(super) label_zh: &'static str,
    #[allow(dead_code)]
    pub(super) label_en: &'static str,
    pub(super) tokens: &'static [KeyToken],
}

/// 快捷键分组。
#[derive(Clone, Copy, Debug)]
pub(super) struct ShortcutGroup {
    pub(super) title_zh: &'static str,
    #[allow(dead_code)]
    pub(super) title_en: &'static str,
    pub(super) entries: &'static [ShortcutEntry],
}

/// 键帽推荐等宽字体（对齐各平台原生等宽族）。
pub(super) const KEYCAP_MONO_FONT: &str = if cfg!(target_os = "macos") {
    "SF Mono"
} else if cfg!(target_os = "windows") {
    "Consolas"
} else {
    "monospace"
};

use KeyToken::{Combo, Delete, Literal, Slash};

/// 全应用快捷键与鼠标操作静态总表（与 `src/actions.rs` 保持同步）。
pub(super) const SHORTCUT_GROUPS: &[ShortcutGroup] = &[
    ShortcutGroup {
        title_zh: "浏览导航",
        title_en: "Navigation",
        entries: &[
            ShortcutEntry {
                label_zh: "上一张",
                label_en: "Previous Image",
                tokens: &[Literal("←"), Slash, Literal("A"), Slash, Literal("PgUp")],
            },
            ShortcutEntry {
                label_zh: "下一张",
                label_en: "Next Image",
                tokens: &[Literal("→"), Slash, Literal("D"), Slash, Literal("PgDn")],
            },
            ShortcutEntry {
                label_zh: "第一张 / 最后一张",
                label_en: "First / Last Image",
                tokens: &[Literal("Home"), Slash, Literal("End")],
            },
            ShortcutEntry {
                label_zh: "幻灯片",
                label_en: "Slideshow",
                tokens: &[Literal("F5")],
            },
            ShortcutEntry {
                label_zh: "播放 / 暂停动图",
                label_en: "Play / Pause Animation",
                tokens: &[Literal("Space")],
            },
        ],
    },
    ShortcutGroup {
        title_zh: "缩放与旋转",
        title_en: "Zoom & Rotate",
        entries: &[
            ShortcutEntry {
                label_zh: "适应窗口",
                label_en: "Fit to Window",
                tokens: &[Literal("1"), Slash, Combo("{SEC}+1")],
            },
            ShortcutEntry {
                label_zh: "1:1 实际尺寸",
                label_en: "Actual Size (1:1)",
                tokens: &[Literal("2"), Slash, Combo("{SEC}+2")],
            },
            ShortcutEntry {
                label_zh: "无边框贴图",
                label_en: "Frameless Fit",
                tokens: &[Literal("3"), Slash, Combo("{SEC}+3")],
            },
            ShortcutEntry {
                label_zh: "放大 / 缩小",
                label_en: "Zoom In / Out",
                tokens: &[Literal("+"), Slash, Literal("-")],
            },
            ShortcutEntry {
                label_zh: "顺时针 / 逆时针旋转",
                label_en: "Rotate CW / CCW",
                tokens: &[Literal("R"), Slash, Combo("{SHIFT}+R")],
            },
            ShortcutEntry {
                label_zh: "全屏",
                label_en: "Fullscreen",
                tokens: &[Literal("F"), Slash, Literal("F11")],
            },
        ],
    },
    ShortcutGroup {
        title_zh: "文件与信息",
        title_en: "File & Info",
        entries: &[
            ShortcutEntry {
                label_zh: "打开图片",
                label_en: "Open Image",
                tokens: &[Combo("{SEC}+O")],
            },
            ShortcutEntry {
                label_zh: "打开文件夹",
                label_en: "Open Folder",
                tokens: &[Combo("{SEC}+{SHIFT}+O")],
            },
            ShortcutEntry {
                label_zh: "复制图片",
                label_en: "Copy Image",
                tokens: &[Combo("{SEC}+C")],
            },
            ShortcutEntry {
                label_zh: "编辑",
                label_en: "Edit & Crop",
                tokens: &[Combo("{SEC}+E")],
            },
            ShortcutEntry {
                label_zh: "转换格式",
                label_en: "Convert & Export",
                tokens: &[Combo("{SEC}+S")],
            },
            ShortcutEntry {
                label_zh: "打印",
                label_en: "Print",
                tokens: &[Combo("{SEC}+P")],
            },
            ShortcutEntry {
                label_zh: "重命名",
                label_en: "Rename",
                tokens: &[Literal("F2")],
            },
            ShortcutEntry {
                label_zh: "删除",
                label_en: "Move to Trash",
                tokens: &[Delete],
            },
            ShortcutEntry {
                label_zh: "信息",
                label_en: "Image Info",
                tokens: &[Literal("I"), Slash, Combo("{ALT}+Enter")],
            },
            ShortcutEntry {
                label_zh: "缩略图",
                label_en: "Filmstrip",
                tokens: &[Literal("G")],
            },
            ShortcutEntry {
                label_zh: "透明底纹",
                label_en: "Checkerboard",
                tokens: &[Literal("T")],
            },
            ShortcutEntry {
                label_zh: "深 / 浅主题",
                label_en: "Toggle Theme",
                tokens: &[Literal("L")],
            },
            ShortcutEntry {
                label_zh: "窗口置顶",
                label_en: "Always on Top",
                tokens: &[Combo("{SEC}+T")],
            },
            ShortcutEntry {
                label_zh: "设置",
                label_en: "Settings",
                tokens: &[Combo("{SEC}+,")],
            },
            ShortcutEntry {
                label_zh: "关闭 / 退出",
                label_en: "Close / Exit",
                tokens: &[Literal("Esc")],
            },
        ],
    },
    ShortcutGroup {
        title_zh: "鼠标操作",
        title_en: "Mouse & Trackpad",
        entries: &[
            ShortcutEntry {
                label_zh: "切换适应 / 1:1",
                label_en: "Toggle Fit / 1:1",
                tokens: &[Literal("双击画布")],
            },
            ShortcutEntry {
                label_zh: "缩放 / 切图（可配置）",
                label_en: "Zoom / Navigate",
                tokens: &[Literal("滚轮"), Slash, Combo("{SEC}+滚轮")],
            },
            ShortcutEntry {
                label_zh: "平移图片",
                label_en: "Pan Image",
                tokens: &[Literal("左键拖拽")],
            },
            ShortcutEntry {
                label_zh: "平滑缩放",
                label_en: "Pinch to Zoom",
                tokens: &[Literal("触控板双指捏合")],
            },
            ShortcutEntry {
                label_zh: "快速重命名",
                label_en: "Quick Rename",
                tokens: &[Literal("双击顶栏文件名")],
            },
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcut_groups_are_complete_and_resolve_cleanly() {
        assert_eq!(SHORTCUT_GROUPS.len(), 4);
        for group in SHORTCUT_GROUPS {
            assert!(!group.title_zh.is_empty());
            assert!(!group.title_en.is_empty());
            assert!(!group.entries.is_empty());
            for entry in group.entries {
                assert!(!entry.label_zh.is_empty());
                assert!(!entry.label_en.is_empty());
                assert!(entry.tokens.iter().any(|t| t.resolve().is_some()));
                for token in entry.tokens {
                    if let Some(text) = token.resolve() {
                        assert!(!text.contains("{SEC}"));
                        assert!(!text.contains("{SHIFT}"));
                        assert!(!text.contains("{ALT}"));
                        assert!(!text.contains("{DEL}"));
                    }
                }
            }
        }
    }
}
