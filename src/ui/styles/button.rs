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
