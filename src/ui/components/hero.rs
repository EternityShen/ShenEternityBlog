use iced::widget::{column, container, image, row, space, stack, text};
use iced::*;

use crate::ui::fonts::TITLE;
use crate::ui::responsive::Viewport;

const QUOTE_COLOR: Color = Color {
    r: 1.0,
    g: 0.4,
    b: 0.6,
    a: 1.0,
};

/// 首屏横幅：图片 + 居中的两句引言。
///
/// 宽度交给父容器（Fill），高度、字号、留白都按 [`Viewport`] 的断点取值，
/// 因此在手机上不会出现桌面尺寸的 50px 大字把版面撑破。
#[derive(Clone)]
pub struct Hero {
    image: image::Handle,
}

impl Default for Hero {
    fn default() -> Self {
        Self {
            image: image::Handle::from_bytes(
                include_bytes!("../../../assets/profile_picture.jpeg").to_vec(),
            ),
        }
    }
}

impl Hero {
    pub fn view<Message: 'static>(&self, viewport: Viewport) -> Element<'static, Message> {
        // 手机竖屏时按窗口高度取 28%，避免在小屏手机上横幅占掉太多空间；
        // 桌面 / 平板仍按断点取固定值，横屏时进一步压到 150。
        let height = if viewport.is_compact() {
            (viewport.height() * 0.28).clamp(150.0, 220.0)
        } else {
            viewport.pick_short(viewport.pick(300.0, 280.0, 220.0), 150.0)
        };
        // 引言字号 50 → 32 → 22；横屏时 18
        let font_size = viewport.pick_short(viewport.pick(50.0, 32.0, 22.0), 18.0);
        // 引言左右留白
        let padding = viewport.pick_short(viewport.pick(20.0, 16.0, 14.0), 12.0);
        // 两句引言之间的间距
        let spacing = viewport.pick_short(viewport.pick(20.0, 12.0, 8.0), 6.0);

        let quote = column![
            row![
                space::horizontal().width(padding),
                text("人生路漫漫,每个人都有属于自己的浪漫。")
                    .font(TITLE)
                    .color(QUOTE_COLOR)
                    .size(font_size),
                space::horizontal().width(Fill),
            ]
            .width(Fill),
            space::vertical().height(spacing),
            row![
                space::horizontal().width(Fill),
                text("多么想让这独属于自己的浪漫永恒定格。")
                    .font(TITLE)
                    .color(QUOTE_COLOR)
                    .size(font_size),
                space::horizontal().width(padding),
            ]
            .width(Fill),
        ]
        .width(Fill);

        let image = image(self.image.clone())
            .width(Fill)
            .height(Fill)
            .border_radius(11.0)
            .content_fit(ContentFit::Cover);

        let overlay = container(
            column![
                space::vertical().height(Fill),
                quote,
                space::vertical().height(Fill),
            ]
            .width(Fill),
        )
        .width(Fill)
        .height(Fill)
        .style(|_| container::Style {
            background: Some(Background::Color(Color {
                r: 0.1,
                g: 0.1,
                b: 0.1,
                a: 0.5,
            })),
            border: Border {
                color: Color {
                    r: 0.8,
                    g: 0.8,
                    b: 0.8,
                    a: 0.1,
                },
                width: 0.0,
                radius: 10.0.into(),
            },
            ..Default::default()
        });

        stack!(image, overlay).width(Fill).height(height).into()
    }
}
