use iced::widget::container;
use iced::widget::scrollable::{AutoScroll, Rail, Scroller, Status, Style};
use iced::{Background, Border, Color, Shadow, Theme, Vector};

const ACCENT: Color = Color {
    r: 0.7,
    g: 0.7,
    b: 0.7,
    a: 1.0,
};

/// 面板用的浅色（灰白），用来做很淡的轨道底色。
const SURFACE: Color = Color {
    r: 0.8,
    g: 0.8,
    b: 0.8,
    a: 1.0,
};

fn with_alpha(color: Color, alpha: f32) -> Color {
    Color { a: alpha, ..color }
}

fn rail(scroller_alpha: f32) -> Rail {
    Rail {
        // 轨道几乎透明，避免在照片背景上出现一条突兀的灰条
        background: Some(Background::Color(with_alpha(SURFACE, 0.05))),
        border: Border {
            radius: 4.0.into(),
            ..Border::default()
        },
        scroller: Scroller {
            // 滑块用主色，平时半透明，悬停 / 拖动时逐渐变实
            background: Background::Color(with_alpha(ACCENT, scroller_alpha)),
            border: Border {
                radius: 3.0.into(),
                ..Border::default()
            },
        },
    }
}

fn auto_scroll() -> AutoScroll {
    AutoScroll {
        background: Background::Color(Color {
            r: 0.08,
            g: 0.08,
            b: 0.1,
            a: 0.9,
        }),
        border: Border {
            color: with_alpha(ACCENT, 0.35),
            width: 1.0,
            radius: 999.0.into(),
        },
        shadow: Shadow {
            color: Color::BLACK.scale_alpha(0.5),
            offset: Vector::ZERO,
            blur_radius: 4.0,
        },
        icon: Color {
            r: 0.95,
            g: 0.85,
            b: 0.9,
            a: 1.0,
        },
    }
}

/// 根据状态返回（纵向滑块透明度, 横向滑块透明度）。
fn scroller_alphas(status: Status) -> (f32, f32) {
    match status {
        Status::Active { .. } => (0.45, 0.45),
        Status::Hovered {
            is_horizontal_scrollbar_hovered,
            is_vertical_scrollbar_hovered,
            ..
        } => (
            if is_vertical_scrollbar_hovered {
                0.75
            } else {
                0.6
            },
            if is_horizontal_scrollbar_hovered {
                0.75
            } else {
                0.6
            },
        ),
        Status::Dragged {
            is_horizontal_scrollbar_dragged,
            is_vertical_scrollbar_dragged,
            ..
        } => (
            if is_vertical_scrollbar_dragged {
                0.9
            } else {
                0.7
            },
            if is_horizontal_scrollbar_dragged {
                0.9
            } else {
                0.7
            },
        ),
    }
}

/// 文章列表等半透明面板里的滚动条：
/// 轨道很淡，滑块是主题粉紫色，悬停 / 拖动时加深。
pub fn article_scrollbar(_theme: &Theme, status: Status) -> Style {
    let (vertical_alpha, horizontal_alpha) = scroller_alphas(status);

    Style {
        container: container::Style::default(),
        vertical_rail: rail(vertical_alpha),
        horizontal_rail: rail(horizontal_alpha),
        gap: None,
        auto_scroll: auto_scroll(),
    }
}
