use iced::widget::space::{horizontal, vertical};
use iced::widget::{column, container, image, row, stack, text};
use iced::*;

use crate::ui::fonts::TITLE;

#[derive(Clone)]
pub struct AppBackground {
    image: image::Handle,
}

impl Default for AppBackground {
    fn default() -> Self {
        Self {
            image: image::Handle::from_bytes(
                include_bytes!("../../../assets/profile_picture.jpeg").to_vec(),
            ),
        }
    }
}

impl AppBackground {
    pub fn view<Message: 'static>(&self) -> Element<'static, Message> {
        let mut gradient = gradient::Linear::new(Radians(0.0))
            .add_stop(
                0.0,
                Color {
                    r: 0.2,
                    g: 0.2,
                    b: 0.2,
                    a: 1.0,
                },
            )
            .add_stop(
                1.0,
                Color {
                    r: 0.1,
                    g: 0.1,
                    b: 0.1,
                    a: 1.0,
                },
            );

        gradient.angle = Radians(45.0);

        let text = column![
            vertical().height(Fill),
            row![
                horizontal().width(20.0),
                text("人生路漫漫,每个人都有属于自己的浪漫。")
                    .font(TITLE)
                    .color(Color {
                        r: 1.0,
                        g: 0.4,
                        b: 0.6,
                        a: 1.0,
                    })
                    .size(50.0),
                horizontal().width(Fill),
            ],
            vertical().height(20.0),
            row![
                horizontal().width(Fill),
                text("多么想让这独属于自己的浪漫永恒定格。")
                    .font(TITLE)
                    .color(Color {
                        r: 1.0,
                        g: 0.4,
                        b: 0.6,
                        a: 1.0,
                    })
                    .size(50.0),
                horizontal().width(20.0),
            ],
            vertical().height(Fill)
        ];

        let image = image(self.image.clone())
            .width(Fill)
            .height(Fill)
            .content_fit(ContentFit::Cover);

        let image_bg = row![
            horizontal().width(420.0),
            stack!(
                image,
                container(text)
                    .style(|_theme| container::Style {
                        background: Some(Background::Color(Color {
                            r: 0.1,
                            g: 0.1,
                            b: 0.1,
                            a: 0.5
                        })),
                        ..Default::default()
                    })
                    .width(Fill)
                    .height(Fill)
            ),
            horizontal().width(10.0)
        ]
        .width(Fill)
        .height(300.0);

        let bg_t = container(horizontal())
            .width(Fill)
            .height(80.0)
            .style(move |_| container::Style {
                background: Some(gradient.into()),
                ..Default::default()
            });

        let bg_b = container(horizontal())
            .width(Fill)
            .height(Fill)
            .style(move |_| container::Style {
                background: Some(gradient.into()),
                ..Default::default()
            });

        column![bg_t, image_bg, bg_b]
            .width(Fill)
            .height(Fill)
            .into()
    }
}
