use iced::widget::button::{Status, Style};
use iced::{Background, Border, Color, Shadow, Theme};

pub fn link_button(_theme: &Theme, status: Status) -> Style {
    match status {
        Status::Active => Style {
            background: Some(Background::Color(Color {
                r: 0.8,
                g: 0.8,
                b: 0.8,
                a: 0.05,
            })),
            text_color: Color {
                r: 1.0,
                g: 1.0,
                b: 1.0,
                a: 1.0,
            },
            border: Border {
                radius: 25.0.into(),
                width: 5.0,
                color: Color {
                    r: 0.8,
                    g: 0.8,
                    b: 0.8,
                    a: 0.08,
                },
            },
            shadow: Shadow::default(),
            snap: false,
        },

        Status::Hovered => Style {
            background: Some(Background::Color(Color {
                r: 0.8,
                g: 0.8,
                b: 0.8,
                a: 0.1,
            })),
            text_color: Color {
                r: 1.0,
                g: 1.0,
                b: 1.0,
                a: 1.0,
            },
            border: Border {
                radius: 25.0.into(),
                width: 5.0,
                color: Color {
                    r: 0.8,
                    g: 0.8,
                    b: 0.8,
                    a: 0.08,
                },
            },
            shadow: Shadow::default(),
            snap: false,
        },

        Status::Pressed => Style {
            background: Some(Background::Color(Color {
                r: 0.8,
                g: 0.8,
                b: 0.8,
                a: 0.15,
            })),
            text_color: Color {
                r: 1.0,
                g: 1.0,
                b: 1.0,
                a: 1.0,
            },
            border: Border {
                radius: 25.0.into(),
                width: 5.0,
                color: Color {
                    r: 0.8,
                    g: 0.8,
                    b: 0.8,
                    a: 0.1,
                },
            },
            shadow: Shadow::default(),
            snap: false,
        },

        Status::Disabled => Style {
            background: Some(Background::Color(Color {
                r: 0.8,
                g: 0.4,
                b: 0.5,
                a: 0.5,
            })),
            text_color: Color {
                r: 1.0,
                g: 1.0,
                b: 1.0,
                a: 1.0,
            },
            border: Border {
                radius: 25.0.into(),
                width: 5.0,
                color: Color {
                    r: 0.8,
                    g: 0.4,
                    b: 0.5,
                    a: 0.5,
                },
            },
            shadow: Shadow::default(),
            snap: false,
        },
    }
}

const ACCENT: Color = Color {
    r: 0.8,
    g: 0.4,
    b: 0.6,
    a: 1.0,
};

const LIGHT: Color = Color {
    r: 1.0,
    g: 1.0,
    b: 1.0,
    a: 1.0,
};

fn with_alpha(color: Color, alpha: f32) -> Color {
    Color { a: alpha, ..color }
}

fn subtle_button(background: Color, border: Color, text_color: Color) -> Style {
    Style {
        background: Some(Background::Color(background)),
        text_color,
        border: Border {
            color: border,
            width: 1.0,
            radius: 6.0.into(),
        },
        shadow: Shadow::default(),
        snap: false,
    }
}

/// 文章卡片右下角的「查看」按钮：主题粉紫描边，悬停 / 按下时加深。
pub fn article_button(_theme: &Theme, status: Status) -> Style {
    match status {
        Status::Active => subtle_button(
            with_alpha(ACCENT, 0.12),
            with_alpha(ACCENT, 0.32),
            with_alpha(LIGHT, 0.92),
        ),
        Status::Hovered => subtle_button(with_alpha(ACCENT, 0.22), with_alpha(ACCENT, 0.55), LIGHT),
        Status::Pressed => subtle_button(with_alpha(ACCENT, 0.32), with_alpha(ACCENT, 0.75), LIGHT),
        Status::Disabled => subtle_button(
            with_alpha(LIGHT, 0.04),
            with_alpha(LIGHT, 0.08),
            with_alpha(LIGHT, 0.35),
        ),
    }
}

/// 详情页左上角的「返回」按钮：更轻的幽灵按钮，不抢正文的视觉。
pub fn back_button(_theme: &Theme, status: Status) -> Style {
    match status {
        Status::Active => subtle_button(
            with_alpha(LIGHT, 0.04),
            with_alpha(LIGHT, 0.12),
            with_alpha(LIGHT, 0.82),
        ),
        Status::Hovered => subtle_button(with_alpha(LIGHT, 0.08), with_alpha(LIGHT, 0.2), LIGHT),
        Status::Pressed => subtle_button(with_alpha(LIGHT, 0.12), with_alpha(LIGHT, 0.28), LIGHT),
        Status::Disabled => subtle_button(
            with_alpha(LIGHT, 0.02),
            with_alpha(LIGHT, 0.06),
            with_alpha(LIGHT, 0.3),
        ),
    }
}
